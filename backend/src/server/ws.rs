use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    response::IntoResponse,
};
use futures::{SinkExt, StreamExt};
use tokio::select;
use tracing::{debug, warn};

use super::state::{AppState, WsMessage};

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
) -> impl IntoResponse {
    ws.on_upgrade(|socket| handle_socket(socket, state))
}

async fn handle_socket(socket: WebSocket, state: AppState) {
    let (mut sender, mut receiver) = socket.split();

    // Subscribe to broadcast
    let mut ws_rx = state.ws_tx.subscribe();

    // Heartbeat interval
    let mut heartbeat = tokio::time::interval(std::time::Duration::from_secs(30));

    let mut send_task = tokio::spawn(async move {
        loop {
            select! {
                Ok(msg) = ws_rx.recv() => {
                    let json = serde_json::to_string(&msg).unwrap_or_default();
                    if sender
                        .send(Message::Text(json.into()))
                        .await
                        .is_err()
                    {
                        break;
                    }
                }
                _ = heartbeat.tick() => {
                    let hb = WsMessage::Heartbeat {
                        timestamp: chrono::Utc::now().to_rfc3339(),
                    };
                    let json = serde_json::to_string(&hb).unwrap_or_default();
                    if sender
                        .send(Message::Text(json.into()))
                        .await
                        .is_err()
                    {
                        break;
                    }
                }
            }
        }
    });

    let mut recv_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = receiver.next().await {
            match msg {
                Message::Text(t) => {
                    debug!("WS recv: {t}");
                    // Handle subscribe/unsubscribe/ping messages
                    if t.contains("\"ping\"") {
                        let pong = WsMessage::Heartbeat {
                            timestamp: chrono::Utc::now().to_rfc3339(),
                        };
                        state.ws_tx.send(pong).ok();
                    }
                }
                Message::Close(_) => break,
                _ => {}
            }
        }
    });

    // Wait for either task
    tokio::select! {
        _ = &mut send_task => recv_task.abort(),
        _ = &mut recv_task => send_task.abort(),
    }
}
