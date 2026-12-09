use std::hash::Hash;
use std::sync::Arc;
use tokio::task::JoinHandle;
use std::time::Duration;
use axum::{
    extract::ws::{WebSocket},
};
use axum::extract::ws::{CloseFrame, Message};
use futures_util::{SinkExt, StreamExt};
use tokio::time::{interval_at, Instant, timeout, MissedTickBehavior};
use olybase_core::user::UserData;
use crate::gateway_service::GatewayService;
use crate::ws_router::WsRouter;
use tokio::sync::broadcast::error::RecvError;
use crate::HandlerError;

/// Time between pings.
const PING_EVERY: Duration = Duration::from_secs(30);
/// Drop the connection if nothing arrives from the client for this long.
/// Checked on each ping, so in practice after 75 to 105 seconds.
const IDLE_LIMIT: Duration = Duration::from_secs(75);

const SEND_LIMIT: Duration = Duration::from_secs(10);

/// Longest a single handler may run before the client gets a timeout error.
const HANDLER_LIMIT: Duration = Duration::from_secs(30);

pub const CLOSE_RESYNC: u16 = 4000;

pub async fn handle_socket<T, ID>(
    socket: WebSocket,
    gateway: Arc<GatewayService<ID>>,
    ws_router: WsRouter<T, ID>,
    user: UserData<T, ID>,
) where
    T: Send + Sync + Clone + 'static,
    ID: Eq + Hash + Clone + Send + Sync + 'static,
{
    let (mut sender, mut receiver) = socket.split();
    let mut events = gateway.subscribe(&user.id);
    let mut ping = interval_at(Instant::now() + PING_EVERY, PING_EVERY);
    ping.set_missed_tick_behavior(MissedTickBehavior::Delay);
    let mut last_heard = Instant::now();

    let mut handling: Option<JoinHandle<Option<String>>> = None;

    loop {
        let frame = tokio::select! {
            _ = ping.tick() => {
                if handling.is_none() && last_heard.elapsed() > IDLE_LIMIT {
                    break;
                }
                Message::Ping(Default::default())
            }

            reply = async { handling.as_mut().expect("guarded").await }, if handling.is_some() => {
                handling = None;
                last_heard = Instant::now();
                match reply {
                    Ok(Some(text)) => Message::Text(text.into()),
                    Ok(None) => continue,
                    Err(_) => Message::Text(HandlerError::Internal.to_ws_frame().into()),
                }
            }

            // incoming from user, one message at a time
            msg = receiver.next(), if handling.is_none() => {
                last_heard = Instant::now();
                match msg {
                    Some(Ok(Message::Text(text))) => {
                        let (router, gateway, user) = (ws_router.clone(), gateway.clone(), user.clone());
                        handling = Some(tokio::spawn(async move {
                            timeout(HANDLER_LIMIT, router.handle_message(user, &text, gateway))
                                .await
                                .unwrap_or_else(|_| Some(HandlerError::Timeout.to_ws_frame()))
                        }));
                        continue;
                    }
                    Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break,
                    Some(Ok(_)) => continue,
                }
            }

            // outgoing gateway
            event = events.recv() => match event {
                Ok(text) => Message::Text(text),
                Err(RecvError::Lagged(_)) => Message::Close(Some(CloseFrame {
                    code: CLOSE_RESYNC,
                    reason: "resync".into(),
                })),
                Err(RecvError::Closed) => break,
            },
        };

        let closing = matches!(frame, Message::Close(_));
        let sent = timeout(SEND_LIMIT, sender.send(frame)).await;
        if closing || !matches!(sent, Ok(Ok(()))) {
            break;
        }
    }

    if let Some(task) = handling.take() {
        task.abort();
    }

    let _ = timeout(SEND_LIMIT, sender.close()).await;
}