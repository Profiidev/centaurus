use axum::{
  extract::{
    WebSocketUpgrade,
    ws::{Message, WebSocket},
  },
  response::{IntoResponse, Response},
  routing::get,
};
use futures_util::StreamExt;
use http::StatusCode;
use tokio::sync::mpsc::Receiver;
use uuid::Uuid;

use crate::backend::{
  BackendRouter,
  auth::jwt_auth::JwtAuth,
  endpoints::websocket::state::{UpdateMessage, UpdateState},
};

pub fn router<T: UpdateMessage>() -> BackendRouter {
  BackendRouter::new().route("/updater", get(update::<T>))
}

async fn update<T: UpdateMessage>(
  auth: JwtAuth,
  ws: WebSocketUpgrade,
  state: UpdateState<T>,
) -> Response {
  let Some((uuid, recv)) = state.create_session(auth.user_id).await else {
    return (
      StatusCode::TOO_MANY_REQUESTS,
      "too many open update sockets",
    )
      .into_response();
  };

  // a failed handshake must not keep counting against the session limit
  let cleanup = state.clone();
  let user = auth.user_id;
  ws.on_failed_upgrade(move |_| {
    tokio::spawn(async move { cleanup.remove_session(&user, &uuid).await });
  })
  .on_upgrade(move |socket| handle_socket(socket, auth.user_id, uuid, recv, state))
}

async fn handle_socket<T: UpdateMessage>(
  mut socket: WebSocket,
  user: Uuid,
  uuid: Uuid,
  mut recv: Receiver<T>,
  state: UpdateState<T>,
) {
  loop {
    tokio::select! {
      update = recv.recv() => {
        match update {
          Some(message) => {
            let message = serde_json::to_string(&message).unwrap();
            let message = Message::Text(message.into());

            let _ = socket.send(message).await;
          }
          None => {
            state.remove_session(&user, &uuid).await;
            break;
          }
        }
      }

      ws_msg = socket.next() => {
        if let Some(Ok(Message::Close(_)) | Err(_)) | None = ws_msg {
          state.remove_session(&user, &uuid).await;
          break;
        }
      }
    }
  }
}
