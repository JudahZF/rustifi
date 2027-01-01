#![cfg(feature = "protect")]

use rustifi::protect::api::ptz::HOME_PRESET_SLOT;
use rustifi::protect::models::liveview::{Liveview, LiveviewCycleMode, LiveviewSlot};
use rustifi::protect::models::pos::{
    PosLineItem, PosLocation, PosTransaction, PosTransactionResult, PosTransactionType,
};
use rustifi::protect::models::RtspsQuality;
use rustifi::protect::ProtectClient;
use rustifi::Error;
use serde_json::{json, Value};
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

const BASE: &str = "/proxy/protect/integration/v1";

/// Start a server that answers exactly one `verb` request to `route`.
async fn serve(verb: &str, route: &str, response: ResponseTemplate) -> (MockServer, ProtectClient) {
    let server = MockServer::start().await;
    Mock::given(method(verb))
        .and(path(format!("{BASE}/{route}")))
        .and(header("X-API-Key", "test-api-key"))
        .respond_with(response)
        .expect(1)
        .mount(&server)
        .await;
    let client = ProtectClient::new(server.uri(), "test-api-key").unwrap();
    (server, client)
}

async fn only_request(server: &MockServer) -> Request {
    let mut requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 1);
    requests.remove(0)
}

fn ok(body: &Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(body)
}

fn no_content() -> ResponseTemplate {
    ResponseTemplate::new(204)
}

fn liveview_json() -> Value {
    json!({
        "id": "lv1",
        "modelKey": "liveview",
        "name": "Entrances",
        "isDefault": true,
        "isGlobal": false,
        "owner": "user1",
        "layout": 4,
        "slots": [
            { "cameras": ["cam1", "cam2"], "cycleMode": "motion", "cycleInterval": 10.0 },
            { "cameras": [], "cycleMode": "time", "cycleInterval": 2.5 }
        ]
    })
}

fn liveview() -> Liveview {
    Liveview::new(
        "lv1",
        "Entrances",
        "user1",
        4,
        vec![
            LiveviewSlot::new(
                vec!["cam1".into(), "cam2".into()],
                LiveviewCycleMode::Motion,
                10.0,
            ),
            LiveviewSlot::new(vec![], LiveviewCycleMode::Time, 2.5),
        ],
    )
    .is_default(true)
}

#[tokio::test]
async fn ptz_goto_home_and_numbered_presets() {
    for (slot, route) in [
        (HOME_PRESET_SLOT, "cameras/cam1/ptz/goto/-1"),
        (8, "cameras/cam1/ptz/goto/8"),
    ] {
        let (server, client) = serve("POST", route, no_content()).await;
        client.goto_ptz_preset("cam1", slot).await.unwrap();
        assert_eq!(only_request(&server).await.body, b"");
    }
}

#[tokio::test]
async fn ptz_patrol_start_and_stop() {
    let (server, client) = serve("POST", "cameras/cam1/ptz/patrol/start/3", no_content()).await;
    client.start_ptz_patrol("cam1", 3).await.unwrap();
    assert_eq!(only_request(&server).await.body, b"");

    let (server, client) = serve("POST", "cameras/cam1/ptz/patrol/stop", no_content()).await;
    client.stop_ptz_patrol("cam1").await.unwrap();
    assert_eq!(only_request(&server).await.body, b"");
}

#[tokio::test]
async fn camera_ids_are_encoded_in_every_path() {
    let server = MockServer::start().await;
    let client = ProtectClient::new(server.uri(), "test-api-key").unwrap();
    let transaction = PosTransaction::new(PosTransactionType::Sale, "tx", 1.0);

    // Nothing is mounted, so every call fails with 404; only the URLs matter.
    let id = "a/b";
    assert!(client.goto_ptz_preset(id, 0).await.is_err());
    assert!(client.start_ptz_patrol(id, 0).await.is_err());
    assert!(client.stop_ptz_patrol(id).await.is_err());
    assert!(client.create_talkback_session(id).await.is_err());
    assert!(client.disable_camera_mic_permanently(id).await.is_err());
    assert!(client.liveview(id).await.is_err());
    let mut liveview = liveview();
    liveview.id = id.into();
    assert!(client.patch_liveview(liveview).await.is_err());
    assert!(client
        .ingest_pos_transaction(id, transaction)
        .await
        .is_err());

    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 8);
    for request in requests {
        let path = request.url.path();
        assert!(path.contains("/a%2Fb"), "ID not encoded in {path}");
    }
}

#[tokio::test]
async fn talkback_session_parses_and_redacts_url() {
    let (server, client) = serve(
        "POST",
        "cameras/cam1/talkback-session",
        ok(&json!({
            "url": "rtp://192.168.1.123:7004",
            "codec": "opus",
            "samplingRate": 24000,
            "bitsPerSample": 16
        })),
    )
    .await;

    let session = client.create_talkback_session("cam1").await.unwrap();
    assert_eq!(only_request(&server).await.body, b"");
    assert_eq!(session.url, "rtp://192.168.1.123:7004");
    assert_eq!(session.codec, "opus");
    assert_eq!(session.sampling_rate, 24000);
    assert_eq!(session.bits_per_sample, 16);

    let debug = format!("{session:?}");
    assert!(!debug.contains("192.168.1.123"), "{debug}");
    assert!(debug.contains("opus"));
}

#[tokio::test]
async fn talkback_parse_error_does_not_leak_the_url() {
    let (_server, client) = serve(
        "POST",
        "cameras/cam1/talkback-session",
        ok(&json!({ "url": "rtp://192.168.1.123:7004" })),
    )
    .await;

    let err = client.create_talkback_session("cam1").await.unwrap_err();
    assert!(matches!(err, Error::Parse(_)), "{err:?}");
    let text = format!("{err} {err:?}");
    assert!(!text.contains("192.168.1.123"), "{text}");
}

#[tokio::test]
async fn talkback_session_conflict_is_an_api_error() {
    let (_server, client) = serve(
        "POST",
        "cameras/cam1/talkback-session",
        ResponseTemplate::new(409),
    )
    .await;

    let err = client.create_talkback_session("cam1").await.unwrap_err();
    assert!(matches!(err, Error::Api { status: 409, .. }), "{err:?}");
}

#[tokio::test]
async fn disable_mic_permanently_returns_the_camera() {
    let (server, client) = serve(
        "POST",
        "cameras/cam1/disable-mic-permanently",
        ok(&json!({
            "id": "cam1", "modelKey": "camera", "state": "CONNECTED",
            "name": "Front", "isMicEnabled": false
        })),
    )
    .await;

    let camera = client.disable_camera_mic_permanently("cam1").await.unwrap();
    assert_eq!(only_request(&server).await.body, b"");
    assert_eq!(camera.id, "cam1");
}

#[tokio::test]
async fn rtsps_streams_accept_null_qualities() {
    let (_server, client) = serve(
        "GET",
        "cameras/cam1/rtsps-stream",
        ok(&json!({
            "high": "rtsps://192.168.1.1:7441/abc?enableSrtp",
            "medium": null, "low": null, "package": null
        })),
    )
    .await;

    let streams = client.rtsps_streams("cam1").await.unwrap();
    assert_eq!(
        streams.high.as_deref(),
        Some("rtsps://192.168.1.1:7441/abc?enableSrtp")
    );
    assert_eq!(streams.package, None);
}

#[tokio::test]
async fn delete_rtsps_streams_repeats_the_query_parameter() {
    let (server, client) = serve("DELETE", "cameras/cam1/rtsps-stream", no_content()).await;

    client
        .delete_rtsps_streams("cam1", vec![RtspsQuality::High, RtspsQuality::Package])
        .await
        .unwrap();
    assert_eq!(
        only_request(&server).await.url.query(),
        Some("qualities=high&qualities=package")
    );
}

#[tokio::test]
async fn liveviews_list_tolerates_unknown_cycle_mode() {
    let mut other = liveview_json();
    other["id"] = json!("lv2");
    other["slots"][0]["cycleMode"] = json!("somethingNew");
    // The spec types this as a number, so whole and fractional values both work.
    other["slots"][0]["cycleInterval"] = json!(30);
    let (_server, client) = serve("GET", "liveviews", ok(&json!([liveview_json(), other]))).await;

    let liveviews = client.liveviews().await.unwrap();
    assert_eq!(liveviews.len(), 2);
    assert_eq!(liveviews[0].slots, liveview().slots);
    assert!(liveviews[0].is_default);
    assert_eq!(liveviews[0], liveview());
    assert_eq!(liveviews[1].id, "lv2");
    assert_eq!(
        liveviews[1].slots[0],
        LiveviewSlot::new(
            vec!["cam1".into(), "cam2".into()],
            LiveviewCycleMode::Unknown,
            30.0
        )
    );
}

#[tokio::test]
async fn create_liveview_sends_every_required_field() {
    let (server, client) = serve("POST", "liveviews", ok(&liveview_json())).await;

    let created = client.create_liveview(liveview()).await.unwrap();
    assert_eq!(created.name, "Entrances");
    let body: Value = only_request(&server).await.body_json().unwrap();
    assert_eq!(body, liveview_json());
}

#[tokio::test]
async fn fetched_liveview_can_be_edited_and_patched() {
    let (_server, client) = serve("GET", "liveviews/lv1", ok(&liveview_json())).await;
    let mut edited = client.liveview("lv1").await.unwrap();
    edited.name = "Doors".into();

    let mut expected = liveview_json();
    expected["name"] = json!("Doors");
    let (server, client) = serve("PATCH", "liveviews/lv1", ok(&expected)).await;
    let patched = client.patch_liveview(edited).await.unwrap();
    assert_eq!(patched.name, "Doors");
    let body: Value = only_request(&server).await.body_json().unwrap();
    assert_eq!(body, expected);
}

#[tokio::test]
async fn unknown_cycle_mode_is_never_sent() {
    let server = MockServer::start().await;
    let client = ProtectClient::new(server.uri(), "test-api-key").unwrap();
    let mut liveview = liveview();
    liveview.slots[0].cycle_mode = LiveviewCycleMode::Unknown;

    let err = client.create_liveview(liveview).await.unwrap_err();
    assert!(matches!(err, Error::Serialization(_)), "{err:?}");
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn pos_transaction_with_all_fields() {
    let (server, client) = serve(
        "POST",
        "pos/cameras/cam1/transactions",
        ok(&json!({ "created": true, "eventId": "evt1", "futureField": 1 })),
    )
    .await;

    let transaction = PosTransaction::new(PosTransactionType::Sale, "tx-1", 12.5)
        .currency("USD")
        .line_items(vec![PosLineItem::new("Coffee", 2)])
        .location(PosLocation::new("reg-1").name("Front register"))
        .payment_types(vec!["card".into()])
        .timestamp(1_760_000_000_000);
    let result = client
        .ingest_pos_transaction("cam1", transaction)
        .await
        .unwrap();
    assert_eq!(
        result,
        PosTransactionResult {
            created: true,
            event_id: Some("evt1".into())
        }
    );

    let body: Value = only_request(&server).await.body_json().unwrap();
    assert_eq!(
        body,
        json!({
            "type": "sale",
            "externalId": "tx-1",
            "amount": 12.5,
            "currency": "USD",
            "lineItems": [{ "title": "Coffee", "quantity": 2 }],
            "location": { "id": "reg-1", "name": "Front register" },
            "paymentTypes": ["card"],
            "timestamp": 1_760_000_000_000_i64
        })
    );
}

#[tokio::test]
async fn pos_transaction_omits_unset_fields() {
    let (server, client) = serve(
        "POST",
        "pos/cameras/cam1/transactions",
        ok(&json!({ "created": false })),
    )
    .await;

    let transaction = PosTransaction::new(PosTransactionType::Refund, "tx-2", 0.0)
        .location(PosLocation::new("reg-1"));
    let result = client
        .ingest_pos_transaction("cam1", transaction)
        .await
        .unwrap();
    assert!(!result.created);
    assert_eq!(result.event_id, None);

    let body: Value = only_request(&server).await.body_json().unwrap();
    assert_eq!(
        body,
        json!({
            "type": "refund",
            "externalId": "tx-2",
            "amount": 0.0,
            "location": { "id": "reg-1" }
        })
    );
}

#[tokio::test]
async fn pos_transaction_in_progress_is_an_api_error() {
    let (_server, client) = serve(
        "POST",
        "pos/cameras/cam1/transactions",
        ResponseTemplate::new(409),
    )
    .await;

    let transaction = PosTransaction::new(PosTransactionType::Sale, "tx-3", 1.0);
    let err = client
        .ingest_pos_transaction("cam1", transaction)
        .await
        .unwrap_err();
    assert!(matches!(err, Error::Api { status: 409, .. }), "{err:?}");
}
