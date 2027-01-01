//! Live event subscriptions over the Protect Integration API WebSocket.
//!
//! The streams end (`poll_next` returns `None`) when the console closes the
//! connection or a transport error occurs. The API offers no replay cursor, so
//! events occurring while disconnected are lost; reconnect by calling the
//! subscribe method again:
//!
//! ```no_run
//! # use futures::StreamExt;
//! # async fn run(client: rustifi::protect::ProtectClient) -> rustifi::Result<()> {
//! loop {
//!     let mut stream = client.subscribe_events().await?;
//!     while let Some(msg) = stream.next().await {
//!         match msg {
//!             Ok(event) => println!("{:?}", event),
//!             Err(e) => eprintln!("stream error: {}", e),
//!         }
//!     }
//!     tokio::time::sleep(std::time::Duration::from_secs(5)).await;
//! }
//! # }
//! ```

use crate::error::{Error, Result};
use crate::protect::client::{ProtectClient, PROTECT_BASE_PATH};
use crate::protect::models::event::ModelUpdate;
use crate::protect::models::{DeviceUpdate, ModelKey, ProtectEvent, WsMessage};
use futures::stream::Stream;
use std::marker::PhantomData;
use std::pin::Pin;
use std::task::{Context, Poll};
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{
    connect_async_tls_with_config, Connector, MaybeTlsStream, WebSocketStream,
};

type WsStream = WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>;

/// Stream of Protect events from `/subscribe/events`.
pub type ProtectEventStream = TypedWsStream<ProtectEvent>;

/// Stream of partial device updates from `/subscribe/devices`.
pub type DeviceUpdateStream = TypedWsStream<DeviceUpdate>;

/// Stream of changes to selected models from `/subscribe/updates`.
pub type ModelUpdateStream = TypedWsStream<ModelUpdate>;

/// A WebSocket connection yielding typed `{"type": ..., "item": ...}` frames.
///
/// - Text frames are deserialized to `WsMessage<T>`; failures yield
///   [`Error::Parse`] without ending the stream.
/// - Ping/pong/binary frames are skipped (tungstenite answers pings itself).
/// - A close frame or transport error yields [`Error::WebSocket`] and then the
///   stream ends.
pub struct TypedWsStream<T> {
    inner: WsStream,
    // Set after a close frame or transport error; the stream then ends
    // instead of surfacing follow-up frames from the closing handshake.
    terminated: bool,
    // fn() -> T keeps the stream Unpin/Send regardless of T, which is only
    // ever produced by deserialization, never stored.
    _marker: PhantomData<fn() -> T>,
}

impl<T> std::fmt::Debug for TypedWsStream<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TypedWsStream").finish_non_exhaustive()
    }
}

impl<T> Stream for TypedWsStream<T>
where
    T: for<'a> serde::Deserialize<'a>,
{
    type Item = Result<WsMessage<T>>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        if self.terminated {
            return Poll::Ready(None);
        }
        loop {
            match Pin::new(&mut self.inner).poll_next(cx) {
                Poll::Pending => return Poll::Pending,
                Poll::Ready(None) => {
                    self.terminated = true;
                    return Poll::Ready(None);
                }
                Poll::Ready(Some(Ok(Message::Text(text)))) => {
                    let parsed = serde_json::from_str::<WsMessage<T>>(text.as_str())
                        .map_err(|e| crate::transport::parse_error(&e, "WebSocket frame"));
                    return Poll::Ready(Some(parsed));
                }
                Poll::Ready(Some(Ok(Message::Close(frame)))) => {
                    self.terminated = true;
                    let reason = frame.map_or_else(
                        || "connection closed".to_string(),
                        |f| format!("connection closed: {} {}", f.code, f.reason),
                    );
                    return Poll::Ready(Some(Err(Error::WebSocket(reason))));
                }
                // Ping/pong/binary/raw frames carry no events; keep polling.
                Poll::Ready(Some(Ok(_))) => {}
                Poll::Ready(Some(Err(e))) => {
                    self.terminated = true;
                    return Poll::Ready(Some(Err(Error::WebSocket(e.to_string()))));
                }
            }
        }
    }
}

async fn connect<T>(client: &ProtectClient, endpoint: &str) -> Result<TypedWsStream<T>> {
    let mut url = url::Url::parse(client.base_url())?;
    let ws_scheme = match url.scheme() {
        "https" | "wss" => "wss",
        _ => "ws",
    };
    url.set_scheme(ws_scheme).map_err(|()| {
        Error::WebSocket(format!("cannot derive ws url from {}", client.base_url()))
    })?;

    let ws_url = format!(
        "{}/{}/{}",
        url.as_str().trim_end_matches('/'),
        PROTECT_BASE_PATH,
        endpoint
    );

    let mut request = ws_url
        .into_client_request()
        .map_err(|e| Error::WebSocket(e.to_string()))?;
    request
        .headers_mut()
        .insert("X-API-Key", client.api_key().parse()?);

    // Always pass the client's rustls config so tungstenite never builds its
    // own from a process-wide crypto provider. Plain `ws://` ignores it.
    let connector = Connector::Rustls(client.tls_config());
    let (inner, _response) = connect_async_tls_with_config(request, None, false, Some(connector))
        .await
        .map_err(|e| match e {
            // A rejected upgrade (bad key, wrong path) is an API error, not a socket one.
            tokio_tungstenite::tungstenite::Error::Http(response) => Error::Api {
                status: response.status().as_u16(),
                body: String::from_utf8_lossy(response.body().as_deref().unwrap_or_default())
                    .into_owned(),
            },
            e => Error::WebSocket(e.to_string()),
        })?;

    Ok(TypedWsStream {
        inner,
        terminated: false,
        _marker: PhantomData,
    })
}

impl ProtectClient {
    /// Subscribe to live Protect events, such as motion, smart detections,
    /// doorbell rings, and sensor alarms.
    /// Endpoint: WSS /proxy/protect/integration/v1/subscribe/events
    ///
    /// See the [module docs](self) for the reconnect idiom.
    pub async fn subscribe_events(&self) -> Result<ProtectEventStream> {
        connect(self, "subscribe/events").await
    }

    /// Subscribe to live partial device-state updates.
    /// Endpoint: WSS /proxy/protect/integration/v1/subscribe/devices
    ///
    /// See the [module docs](self) for the reconnect idiom.
    pub async fn subscribe_device_updates(&self) -> Result<DeviceUpdateStream> {
        connect(self, "subscribe/devices").await
    }

    /// Subscribe to live changes of the selected models.
    /// Endpoint: WSS /proxy/protect/integration/v1/subscribe/updates
    ///
    /// Unlike the other subscriptions, one stream can carry both devices and
    /// events. See the [module docs](self) for the reconnect idiom.
    ///
    /// # Errors
    /// Returns [`Error::InvalidState`] without connecting if `model_keys` is
    /// empty or contains a model this subscription does not support (see
    /// [`ModelKey::subscription_key`]).
    ///
    /// # Example
    /// ```no_run
    /// # use futures::StreamExt;
    /// use rustifi::protect::models::ModelKey;
    ///
    /// # async fn run(client: rustifi::protect::ProtectClient) -> rustifi::Result<()> {
    /// let mut updates = client
    ///     .subscribe_updates(&[ModelKey::Camera, ModelKey::Event])
    ///     .await?;
    /// while let Some(message) = updates.next().await {
    ///     println!("{:?}", message?);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn subscribe_updates(&self, model_keys: &[ModelKey]) -> Result<ModelUpdateStream> {
        if model_keys.is_empty() {
            return Err(Error::InvalidState(
                "subscribe_updates needs at least one model key".to_owned(),
            ));
        }
        let keys = model_keys
            .iter()
            .map(|key| {
                key.subscription_key().ok_or_else(|| {
                    Error::InvalidState(format!("cannot subscribe to updates of {key:?}"))
                })
            })
            .collect::<Result<Vec<_>>>()?
            .join(",");
        connect(self, &format!("subscribe/updates?modelKeys={keys}")).await
    }
}
