use aide::axum::routing::{ApiMethodRouter, get_with, post_with};
use axum::Json;
use axum_extra::extract::CookieJar;
use serde::{Deserialize, Serialize};
use subtle::ConstantTimeEq;
use tracing::debug;
use uuid::Uuid;

use crate::backend::BackendRouter;
use crate::backend::auth::jwt_state::JwtState;
use crate::backend::auth::pw_state::PasswordState;
use crate::backend::middleware::rate_limiter::RateLimiter;
use crate::backend::request::response::TokenRes;
use crate::bail;
use crate::db::init::Connection;
use crate::db::tables::ConnectionExt;
use crate::error::Result;

/// Salt to hash against when the email is unknown; any valid base64 works.
const DUMMY_SALT: &str = "Y2VudGF1cnVzLWR1bW15";

pub fn router(rate_limiter: &mut RateLimiter) -> BackendRouter {
  BackendRouter::new()
    .api_route("/", authenticate_route())
    .layer(rate_limiter.create_limiter())
    .api_route("/", key_route())
}

pub fn authenticate_route() -> ApiMethodRouter<()> {
  post_with(authenticate, |op| op.id("authenticate"))
}

pub fn key_route() -> ApiMethodRouter<()> {
  get_with(key, |op| op.id("key"))
}

#[derive(Serialize)]
#[cfg_attr(feature = "openapi", derive(schemars::JsonSchema))]
struct KeyRes {
  key: String,
}

async fn key(state: PasswordState) -> Json<KeyRes> {
  Json(KeyRes { key: state.pub_key })
}

#[derive(Deserialize)]
#[cfg_attr(feature = "openapi", derive(schemars::JsonSchema))]
struct LoginReq {
  email: String,
  password: String,
}

#[derive(Serialize, Debug)]
#[cfg_attr(feature = "openapi", derive(schemars::JsonSchema))]
struct LoginResponse {
  user: Uuid,
}

async fn authenticate(
  state: PasswordState,
  jwt: JwtState,
  db: Connection,
  mut cookies: CookieJar,
  Json(req): Json<LoginReq>,
) -> Result<(CookieJar, TokenRes<LoginResponse>)> {
  let user = db.user().try_get_user_by_email(&req.email).await?;
  // unknown emails take the same time and answer as wrong passwords, so accounts can not be probed
  let salt = user.as_ref().map_or(DUMMY_SALT, |u| u.salt.as_str());
  let hash = state.pw_hash(salt, &req.password)?;
  let Some(user) = user.filter(|u| bool::from(hash.as_bytes().ct_eq(u.password.as_bytes()))) else {
    bail!(UNAUTHORIZED, "Invalid email or password");
  };

  let cookie = jwt.create_token(user.id)?;
  cookies = cookies.add(cookie);
  debug!("User logged in: {}", user.id);

  Ok((cookies, TokenRes(LoginResponse { user: user.id })))
}
