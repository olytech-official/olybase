use axum::extract::ws::Utf8Bytes;
use dashmap::DashMap;
use std::hash::Hash;
use std::sync::Arc;
use tokio::sync::broadcast;
use tokio::sync::broadcast::error::{RecvError, TryRecvError};
use tokio::sync::broadcast::Sender;

const CHANNEL_CAPACITY: usize = 128;

#[derive(Clone)]
pub struct GatewayService<T>
where
    T: Eq + Hash + Clone,
{
    users: DashMap<T, Sender<Utf8Bytes>>,
}

impl<T: Eq + Hash + Clone> GatewayService<T> {
    pub fn new() -> Self {
        Self {
            users: DashMap::new(),
        }
    }

    pub fn subscribe(self: &Arc<Self>, user_id: &T) -> Subscription<T> {
        let rx = self
            .users
            .entry(user_id.clone())
            .or_insert_with(|| broadcast::channel(CHANNEL_CAPACITY).0)
            .subscribe();
        Subscription {
            gateway: Arc::clone(self),
            user_id: user_id.clone(),
            rx: Some(rx),
        }
    }

    pub async fn broadcast_to_user(&self, user_id: &T, payload: impl Into<Utf8Bytes>) {
        if let Some(tx) = self.users.get(user_id) {
            let _ = tx.send(payload.into());
        }
    }
}

pub struct Subscription<T: Eq + Hash + Clone> {
    gateway: Arc<GatewayService<T>>,
    user_id: T,
    rx: Option<broadcast::Receiver<Utf8Bytes>>,
}

impl<T: Eq + Hash + Clone> Subscription<T> {
    pub async fn recv(&mut self) -> Result<Utf8Bytes, RecvError> {
        self.rx.as_mut().expect("present until drop").recv().await
    }

    pub fn try_recv(&mut self) -> Result<Utf8Bytes, TryRecvError> {
        self.rx.as_mut().expect("present until drop").try_recv()
    }
}

impl<T: Eq + Hash + Clone> Drop for Subscription<T> {
    fn drop(&mut self) {
        drop(self.rx.take());

        self.gateway
            .users
            .remove_if(&self.user_id, |_, tx| tx.receiver_count() == 0);
    }
}