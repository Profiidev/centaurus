use std::{
  sync::Arc,
  thread::{sleep, spawn},
  time::{Duration, Instant},
};

use aide::OperationIo;
use axum::{Extension, extract::FromRequestParts};
use dashmap::DashMap;
use uuid::Uuid;

#[derive(FromRequestParts, Clone, OperationIo)]
#[from_request(via(Extension))]
pub struct ResetPasswordState {
  tokens: Arc<DashMap<String, (String, Instant)>>,
}

/// How long a reset link stays valid.
const TOKEN_LIFETIME: Duration = Duration::from_secs(3600);

impl ResetPasswordState {
  pub async fn generate_token(&self, email: String) -> String {
    let token = Uuid::new_v4().to_string();
    self.tokens.insert(token.clone(), (email, Instant::now()));
    token
  }

  /// The email of a valid token. The token is removed, so it can only be used once.
  pub async fn take_token(&self, token: &str) -> Option<String> {
    self
      .tokens
      .remove(token)
      .filter(|(_, (_, created))| created.elapsed() < TOKEN_LIFETIME)
      .map(|(_, (email, _))| email)
  }
}

impl Default for ResetPasswordState {
  fn default() -> Self {
    let map = Arc::new(DashMap::new());

    spawn({
      let map = map.clone();
      move || {
        loop {
          sleep(Duration::from_secs(600));
          let now = Instant::now();
          map.retain(|_, &mut (_, timestamp)| now.duration_since(timestamp) < TOKEN_LIFETIME);
        }
      }
    });

    ResetPasswordState { tokens: map }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[tokio::test]
  async fn test_token_is_single_use() {
    let state = ResetPasswordState {
      tokens: Arc::new(DashMap::new()),
    };

    let token = state.generate_token("user@example.com".into()).await;
    assert_eq!(
      state.take_token(&token).await,
      Some("user@example.com".to_string())
    );
    // a used token can not be replayed
    assert_eq!(state.take_token(&token).await, None);
    assert_eq!(state.take_token("missing").await, None);
  }

  #[tokio::test]
  async fn test_expired_token_is_rejected() {
    let state = ResetPasswordState {
      tokens: Arc::new(DashMap::new()),
    };
    let Some(old) = Instant::now().checked_sub(TOKEN_LIFETIME + Duration::from_secs(1)) else {
      return;
    };
    state
      .tokens
      .insert("old".into(), ("user@example.com".into(), old));
    assert_eq!(state.take_token("old").await, None);
  }
}
