use std::{
  net::{IpAddr, SocketAddr},
  sync::Arc,
  thread::{sleep, spawn},
  time::Duration,
};

use axum::extract::ConnectInfo;
use dashmap::DashMap;
use governor::{clock::QuantaClock, middleware::StateInformationMiddleware, state::InMemoryState};
use http::Request;
use ipnet::IpNet;
use tower_governor::{
  GovernorError, GovernorLayer,
  governor::{GovernorConfig, GovernorConfigBuilder},
  key_extractor::KeyExtractor,
};

use crate::backend::config::DEFAULT_TRUSTED_PROXIES;

pub type RateLimiterLayer =
  GovernorLayer<TrustedProxyKeyExtractor, StateInformationMiddleware, axum::body::Body>;
pub type Governor = GovernorConfig<TrustedProxyKeyExtractor, StateInformationMiddleware>;
type Limiter = Arc<
  governor::RateLimiter<
    IpAddr,
    DashMap<IpAddr, InMemoryState>,
    QuantaClock,
    StateInformationMiddleware,
  >,
>;

/// The client address of a request: forwarding headers count only when the peer is a trusted
/// proxy, otherwise anyone could pick a fresh address per request and dodge the limit.
#[derive(Clone, Debug)]
pub struct TrustedProxyKeyExtractor {
  trusted: Arc<Vec<IpNet>>,
}

impl TrustedProxyKeyExtractor {
  /// Panics on an invalid CIDR, so a typo fails at startup instead of trusting nobody silently.
  pub fn new(trusted_proxies: &str) -> Self {
    let trusted = trusted_proxies
      .split(',')
      .map(str::trim)
      .filter(|c| !c.is_empty())
      .map(|c| {
        c.parse::<IpNet>()
          .or_else(|_| c.parse::<IpAddr>().map(IpNet::from))
          .unwrap_or_else(|_| panic!("Invalid trusted proxy CIDR: {c}"))
      })
      .collect();
    Self {
      trusted: Arc::new(trusted),
    }
  }

  fn is_trusted(&self, ip: &IpAddr) -> bool {
    self.trusted.iter().any(|net| net.contains(ip))
  }

  fn client_ip(&self, peer: Option<IpAddr>, headers: &http::HeaderMap) -> Option<IpAddr> {
    // shortcut: without a peer address (no `ConnectInfo`, e.g. in tests) the headers are all there
    // is; servers started with `run_app_connect_info` always have one
    if let Some(peer) = peer
      && !self.is_trusted(&peer)
    {
      return Some(peer);
    }
    // the right-most address not added by one of our proxies is the client
    let forwarded = headers
      .get("x-forwarded-for")
      .and_then(|h| h.to_str().ok())
      .and_then(|value| {
        value
          .rsplit(',')
          .filter_map(|ip| ip.trim().parse::<IpAddr>().ok())
          .find(|ip| !self.is_trusted(ip))
      });
    let real_ip = || {
      headers
        .get("x-real-ip")
        .and_then(|h| h.to_str().ok())
        .and_then(|ip| ip.trim().parse().ok())
    };
    forwarded.or_else(real_ip).or(peer)
  }
}

impl Default for TrustedProxyKeyExtractor {
  fn default() -> Self {
    Self::new(DEFAULT_TRUSTED_PROXIES)
  }
}

impl KeyExtractor for TrustedProxyKeyExtractor {
  type Key = IpAddr;

  fn extract<T>(&self, req: &Request<T>) -> Result<Self::Key, GovernorError> {
    let peer = req
      .extensions()
      .get::<ConnectInfo<SocketAddr>>()
      .map(|ConnectInfo(addr)| addr.ip());
    self
      .client_ip(peer, req.headers())
      .ok_or(GovernorError::UnableToExtractKey)
  }
}

#[derive(Default)]
pub struct RateLimiter {
  cleaner: Vec<Limiter>,
  key_extractor: TrustedProxyKeyExtractor,
}

impl RateLimiter {
  pub fn new(trusted_proxies: &str) -> Self {
    Self {
      cleaner: Vec::new(),
      key_extractor: TrustedProxyKeyExtractor::new(trusted_proxies),
    }
  }

  /// The strict limit of logins and other sensitive endpoints: a burst of 20 requests per client
  /// IP, then one request every 10 seconds.
  pub fn create_limiter(&mut self) -> RateLimiterLayer {
    self.create_limiter_with(Duration::from_secs(10), 20)
  }

  /// A limit of `burst` requests per client IP, refilled by one request every `period`. For
  /// public endpoints that machines call often, e.g. image pulls.
  pub fn create_limiter_with(&mut self, period: Duration, burst: u32) -> RateLimiterLayer {
    let conf = GovernorConfigBuilder::default()
      .key_extractor(self.key_extractor.clone())
      .period(period)
      .burst_size(burst)
      .use_headers()
      .finish()
      .unwrap();

    self.cleaner.push(conf.limiter().clone());

    GovernorLayer::new(conf)
  }

  pub fn init(self) {
    spawn(move || {
      loop {
        sleep(Duration::from_secs(600));
        tracing::debug!("Cleaning rate limiter state");
        for limiter in &self.cleaner {
          limiter.retain_recent();
        }
      }
    });
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn headers(pairs: &[(&'static str, &str)]) -> http::HeaderMap {
    let mut map = http::HeaderMap::new();
    for (k, v) in pairs {
      map.insert(*k, v.parse().unwrap());
    }
    map
  }

  fn ip(s: &str) -> IpAddr {
    s.parse().unwrap()
  }

  #[test]
  fn untrusted_peer_can_not_spoof_its_address() {
    let ex = TrustedProxyKeyExtractor::new("10.0.0.0/8");
    let h = headers(&[("x-forwarded-for", "1.2.3.4"), ("x-real-ip", "5.6.7.8")]);
    assert_eq!(
      ex.client_ip(Some(ip("203.0.113.9")), &h),
      Some(ip("203.0.113.9"))
    );
  }

  #[test]
  fn trusted_proxy_forwards_the_client() {
    let ex = TrustedProxyKeyExtractor::new("10.0.0.0/8");
    // the client prepends a fake entry, the proxy appends the real one
    let h = headers(&[("x-forwarded-for", "6.6.6.6, 198.51.100.7, 10.0.0.3")]);
    assert_eq!(
      ex.client_ip(Some(ip("10.0.0.2")), &h),
      Some(ip("198.51.100.7"))
    );
    let h = headers(&[("x-real-ip", "198.51.100.8")]);
    assert_eq!(
      ex.client_ip(Some(ip("10.0.0.2")), &h),
      Some(ip("198.51.100.8"))
    );
    // a proxy request without headers is keyed by the proxy
    assert_eq!(
      ex.client_ip(Some(ip("10.0.0.2")), &headers(&[])),
      Some(ip("10.0.0.2"))
    );
  }

  #[test]
  fn defaults_trust_private_ranges_only() {
    let ex = TrustedProxyKeyExtractor::default();
    assert!(ex.is_trusted(&ip("10.42.0.5")));
    assert!(ex.is_trusted(&ip("172.20.0.1")));
    assert!(ex.is_trusted(&ip("::1")));
    assert!(!ex.is_trusted(&ip("8.8.8.8")));
    assert!(!ex.is_trusted(&ip("172.32.0.1")));
  }

  #[test]
  fn single_addresses_and_empty_lists_parse() {
    assert!(TrustedProxyKeyExtractor::new("192.0.2.1").is_trusted(&ip("192.0.2.1")));
    let none = TrustedProxyKeyExtractor::new("");
    let h = headers(&[("x-forwarded-for", "1.2.3.4")]);
    assert_eq!(
      none.client_ip(Some(ip("10.0.0.2")), &h),
      Some(ip("10.0.0.2"))
    );
  }

  #[test]
  #[should_panic(expected = "Invalid trusted proxy CIDR")]
  fn invalid_cidr_panics() {
    TrustedProxyKeyExtractor::new("10.0.0.0/99");
  }

  #[tokio::test]
  async fn spoofed_forwarded_for_does_not_reset_the_limit() {
    use axum::{Router, routing::get};

    let mut limiter = RateLimiter::new("");
    let app = Router::new()
      .route("/", get(|| async { "ok" }))
      .layer(limiter.create_limiter());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
      axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
      )
      .await
      .unwrap();
    });

    let client = reqwest::Client::new();
    let mut limited = false;
    for i in 0..60 {
      let res = client
        .get(format!("http://{addr}/"))
        .header("x-forwarded-for", format!("203.0.113.{i}"))
        .send()
        .await
        .unwrap();
      if res.status() == http::StatusCode::TOO_MANY_REQUESTS {
        limited = true;
        break;
      }
    }
    assert!(
      limited,
      "a new X-Forwarded-For per request must not bypass the limit"
    );
  }

  #[test]
  fn limiters_get_their_own_quota() {
    let mut limiter = RateLimiter::default();
    let _strict = limiter.create_limiter();
    let _loose = limiter.create_limiter_with(Duration::from_millis(100), 200);
    assert_eq!(limiter.cleaner.len(), 2);
  }
}
