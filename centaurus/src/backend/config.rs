#[cfg(feature = "config_site")]
use axum::{Extension, extract::FromRequestParts};
use serde::{Deserialize, Serialize};
use tracing::level_filters::LevelFilter;

#[cfg(feature = "auth")]
use crate::backend::auth::settings::{AuthConfig, UserSettings};
#[cfg(feature = "mail")]
use crate::mail::MailSettings;
use crate::serde::{de_str, se_str};

#[derive(Deserialize, Serialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BaseConfig {
  //base
  pub port: u16,

  #[serde(deserialize_with = "de_str", serialize_with = "se_str")]
  pub log_level: LevelFilter,

  pub allowed_origins: String,

  /// Comma-separated CIDRs of reverse proxies whose `X-Forwarded-For` is trusted for rate
  /// limiting. Requests from anywhere else are limited by their own address.
  pub trusted_proxies: String,
}

/// Private and loopback ranges: in a cluster or compose setup the proxy is one of them.
pub const DEFAULT_TRUSTED_PROXIES: &str =
  "10.0.0.0/8,172.16.0.0/12,192.168.0.0/16,127.0.0.0/8,::1/128,fc00::/7";

impl Default for BaseConfig {
  fn default() -> Self {
    Self {
      port: 8000,
      log_level: LevelFilter::INFO,
      allowed_origins: "".to_string(),
      trusted_proxies: DEFAULT_TRUSTED_PROXIES.to_string(),
    }
  }
}

#[derive(Deserialize, Serialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct MetricsConfig {
  pub metrics_enabled: bool,
  pub metrics_port: Option<u16>,
  pub metrics_name: String,
  pub extra_labels: Vec<(String, String)>,
}

pub trait Config: Clone + Send + Sync + 'static {
  fn base(&self) -> &BaseConfig;
  #[cfg(feature = "metrics")]
  fn metrics(&self) -> &MetricsConfig;
  #[cfg(feature = "config_site")]
  fn site(&self) -> &SiteConfig;
  #[cfg(feature = "auth")]
  fn auth(&self) -> &AuthConfig;
  #[cfg(feature = "auth")]
  fn oidc(&self) -> Option<&UserSettings> {
    None
  }
  #[cfg(feature = "mail")]
  fn mail(&self) -> Option<&MailSettings> {
    None
  }
}

#[cfg(feature = "config_site")]
#[derive(Serialize, Deserialize, Debug, FromRequestParts, Clone)]
#[cfg_attr(feature = "openapi", derive(schemars::JsonSchema, aide::OperationIo))]
#[cfg_attr(feature = "db", derive(crate::Settings))]
#[cfg_attr(feature = "db", settings(id = 4))]
#[from_request(via(Extension))]
pub struct SiteConfig {
  pub site_url: url::Url,
}

#[cfg(feature = "config_site")]
impl Default for SiteConfig {
  fn default() -> Self {
    Self {
      site_url: url::Url::parse("http://localhost:8000").unwrap(),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_base_config_default() {
    let config = BaseConfig::default();
    assert_eq!(config.port, 8000);
    assert_eq!(config.log_level, LevelFilter::INFO);
  }

  #[cfg(feature = "config_site")]
  #[test]
  fn test_site_config_default() {
    let config = SiteConfig::default();
    assert_eq!(config.site_url.as_str(), "http://localhost:8000/");
  }
}
