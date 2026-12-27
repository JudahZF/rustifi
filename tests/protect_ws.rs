#![cfg(feature = "protect")]

use futures::{SinkExt, StreamExt};
use rustifi::protect::models::event::ModelUpdate;
use rustifi::protect::models::{ModelKey, ProtectEventType, WsAction};
use rustifi::protect::ProtectClient;
use rustifi::Error;
use tokio_tungstenite::tungstenite::handshake::server::{Request, Response};
use tokio_tungstenite::tungstenite::Message;

/// Spawn a WebSocket server on an ephemeral port that accepts one connection,
/// sends the given frames, and then closes.
async fn spawn_ws_server(frames: Vec<Message>) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();

    tokio::spawn(async move {
        let (stream, _) = listener.accept().await.unwrap();
        let mut ws = tokio_tungstenite::accept_async(stream).await.unwrap();
        for frame in frames {
            ws.send(frame).await.unwrap();
        }
        let _ = ws.close(None).await;
    });

    format!("http://{addr}")
}

fn event_frame(event_type: &str) -> Message {
    Message::Text(
        format!(
            r#"{{"type":"add","item":{{"id":"e1","modelKey":"event","type":"{event_type}","start":1748517571853,"device":"cam1","smartDetectTypes":[]}}}}"#
        )
        .into(),
    )
}

#[tokio::test]
async fn test_event_stream_decodes_text_frames() {
    let base_url =
        spawn_ws_server(vec![event_frame("motion"), event_frame("smartDetectZone")]).await;

    let client = ProtectClient::new(base_url, "test-key").unwrap();
    let mut stream = client.subscribe_events().await.unwrap();

    let first = stream.next().await.unwrap().unwrap();
    assert_eq!(first.action, WsAction::Add);
    assert_eq!(first.item.event_type, ProtectEventType::Motion);

    let second = stream.next().await.unwrap().unwrap();
    assert_eq!(second.item.event_type, ProtectEventType::SmartDetectZone);
}

#[tokio::test]
async fn test_event_stream_skips_pings_and_ends_on_close() {
    let base_url = spawn_ws_server(vec![
        Message::Ping(vec![1, 2, 3].into()),
        event_frame("doorbell"),
    ])
    .await;

    let client = ProtectClient::new(base_url, "test-key").unwrap();
    let mut stream = client.subscribe_events().await.unwrap();

    // The ping must be skipped, yielding the doorbell event first.
    let first = stream.next().await.unwrap().unwrap();
    assert_eq!(first.item.event_type, ProtectEventType::Doorbell);

    // Server close: a WebSocket error item, then the stream ends.
    match stream.next().await {
        Some(Err(Error::WebSocket(_))) | None => {}
        other => panic!("expected close or end of stream, got {:?}", other.is_some()),
    }
    assert!(stream.next().await.is_none());
}

#[tokio::test]
async fn test_event_stream_surfaces_parse_errors_and_continues() {
    let base_url = spawn_ws_server(vec![
        Message::Text("this is not json".to_string().into()),
        event_frame("motion"),
    ])
    .await;

    let client = ProtectClient::new(base_url, "test-key").unwrap();
    let mut stream = client.subscribe_events().await.unwrap();

    match stream.next().await {
        Some(Err(Error::Parse(_))) => {}
        other => panic!("expected parse error, got ok={:?}", other.is_some()),
    }

    // The stream must survive a malformed frame.
    let next = stream.next().await.unwrap().unwrap();
    assert_eq!(next.item.event_type, ProtectEventType::Motion);
}

#[tokio::test]
// The callback's error type is fixed by tungstenite.
#[allow(clippy::result_large_err)]
async fn test_subscribe_updates_requests_keys_and_types_messages() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base_url = format!("http://{}", listener.local_addr().unwrap());

    let server = tokio::spawn(async move {
        let (stream, _) = listener.accept().await.unwrap();
        let mut target = String::new();
        let mut key = None;
        let callback = |request: &Request, response: Response| {
            target = request.uri().to_string();
            key = request.headers().get("X-API-Key").cloned();
            Ok(response)
        };
        let mut ws = tokio_tungstenite::accept_hdr_async(stream, callback)
            .await
            .unwrap();
        for frame in [
            r#"{"type":"update","item":{"id":["l1","l2"],"modelKey":"linkstation","name":"Hub"}}"#,
            r#"{"type":"add","item":{"id":"e1","modelKey":"event","type":"lightMotion","start":1,"device":"d1"}}"#,
            r#"{"type":"remove","item":{"id":"p1","modelKey":"externalArmProfile"}}"#,
        ] {
            ws.send(Message::Text(frame.into())).await.unwrap();
        }
        let _ = ws.close(None).await;
        (target, key)
    });

    let client = ProtectClient::new(base_url, "test-key").unwrap();
    let mut stream = client
        .subscribe_updates(&[
            ModelKey::LinkStation,
            ModelKey::Event,
            ModelKey::ExternalArmProfile,
        ])
        .await
        .unwrap();

    let devices = stream.next().await.unwrap().unwrap();
    assert_eq!(devices.action, WsAction::Update);
    assert_eq!(devices.item.model_key(), ModelKey::LinkStation);
    match devices.item {
        ModelUpdate::Device(update) => {
            assert_eq!(update.device_ids().collect::<Vec<_>>(), ["l1", "l2"]);
            assert_eq!(update.fields["name"], "Hub");
        }
        other => panic!("expected a device update, got {other:?}"),
    }

    let event = stream.next().await.unwrap().unwrap();
    assert_eq!(event.action, WsAction::Add);
    match event.item {
        ModelUpdate::Event(event) => assert_eq!(event.event_type, ProtectEventType::LightMotion),
        other => panic!("expected an event, got {other:?}"),
    }

    let profile = stream.next().await.unwrap().unwrap();
    assert_eq!(profile.action, WsAction::Remove);
    match profile.item {
        ModelUpdate::ExternalArmProfile(update) => assert_eq!(update.id, "p1"),
        other => panic!("expected an arm profile, got {other:?}"),
    }

    let (target, key) = server.await.unwrap();
    assert_eq!(
        target,
        "/proxy/protect/integration/v1/subscribe/updates?modelKeys=linkStation,event,externalArmProfile"
    );
    assert_eq!(key.unwrap(), "test-key");
}

#[tokio::test]
async fn test_subscribe_updates_rejects_empty_and_unsupported_keys() {
    // Nothing listens here: the keys must be rejected before connecting.
    let client = ProtectClient::new("http://127.0.0.1:1", "test-key").unwrap();
    for keys in [&[][..], &[ModelKey::Camera, ModelKey::Liveview][..]] {
        match client.subscribe_updates(keys).await {
            Err(Error::InvalidState(_)) => {}
            other => panic!("expected an invalid state error, got {other:?}"),
        }
    }
}
