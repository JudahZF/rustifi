#![cfg(feature = "protect")]

use rustifi::protect::models::bridge::BridgePatch;
use rustifi::protect::models::fob::{
    FobAwayState, FobButton, FobButtonLabels, FobKeypadSettings, FobPatch,
};
use rustifi::protect::models::link_station::{LinkStationPatch, ThreadNetworkStatus, ThreadRole};
use rustifi::protect::models::ulp_user::UlpUserStatus;
use rustifi::protect::models::{ModelKey, ProtectDeviceState, TimestampMillis};
use rustifi::protect::ProtectClient;
use rustifi::Error;
use serde_json::{json, Value};
use wiremock::matchers::{body_json, header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const BASE: &str = "/proxy/protect/integration/v1";

fn client_for(server: &MockServer) -> ProtectClient {
    ProtectClient::new(server.uri(), "test-api-key").unwrap()
}

async fn serve_get(endpoint: &str, body: Value) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(format!("{BASE}/{endpoint}")))
        .and(header("X-API-Key", "test-api-key"))
        .respond_with(ResponseTemplate::new(200).set_body_json(body))
        .expect(1)
        .mount(&server)
        .await;
    server
}

/// Expects a PATCH with exactly `request` as its body.
async fn serve_patch(endpoint: &str, request: Value, response: Value) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("PATCH"))
        .and(path(format!("{BASE}/{endpoint}")))
        .and(header("X-API-Key", "test-api-key"))
        .and(body_json(request))
        .respond_with(ResponseTemplate::new(200).set_body_json(response))
        .expect(1)
        .mount(&server)
        .await;
    server
}

fn bridge_json() -> Value {
    json!({
        "id": "bridge1",
        "modelKey": "bridge",
        "state": "CONNECTED",
        "name": "Garage Bridge",
        "type": "UFP-UAP-B",
        "guid": "6b8fdd7c-7e4c-4156-bb39-be05ca855491",
        "mac": "24A43C3DFEB9",
        "platform": "mt7621",
        "clients": ["AABBCCDDEEFF", "112233445566"],
        "maxClients": 7
    })
}

fn fob_json() -> Value {
    json!({
        "id": "fob1",
        "modelKey": "fob",
        "state": "CONNECTED",
        "name": "Hall Keypad",
        "type": "UP-Keypad",
        "guid": "6b8fdd7c-7e4c-4156-bb39-be05ca855491",
        "mac": "D021F98B6AED",
        "awayState": "NO_RECENT_HEARTBEAT",
        "buttonLabels": "securityActions",
        "featureFlags": {
            "buttons": ["function", "alarmHubButton", "arm", "disarm", "night", "panic",
                        "left", "right", "input1", "input2", "main", "hologram"],
            "hasKeypad": true
        },
        "armControlSettings": {
            "enabled": true,
            "armProfileId": "profile1",
            "nightProfileId": null
        },
        "keypadSettings": {
            "beepEnabled": true,
            "beepVolume": 100,
            "armIndicatorEnabled": true,
            "armIndicatorInterval": 60,
            "armIndicatorBrightness": 80,
            "nightIndicatorEnabled": false,
            "nightIndicatorInterval": 1,
            "nightIndicatorBrightness": 5
        },
        "wirelessConnectionState": {
            "signalState": { "signalQuality": 85, "signalStrength": -45.5 },
            "batteryStatus": { "percentage": 95, "isLow": false },
            "bridge": "bridge1"
        }
    })
}

fn link_station_json() -> Value {
    json!({
        "id": "ls1",
        "modelKey": "linkstation",
        "state": "CONNECTING",
        "name": "Attic Gateway",
        "type": "UP-LinkStation",
        "guid": "6b8fdd7c-7e4c-4156-bb39-be05ca855491",
        "mac": "24A43C3DFEB9",
        "isAlarmHub": false,
        "ledSettings": { "isEnabled": true },
        "lastEvent": 1_445_408_038_748_i64,
        "threadState": {
            "network": {
                "status": "ready",
                "role": "leader",
                "networkName": "unifi-thread",
                "channel": 26,
                "panId": "a1B2",
                "extendedPanId": "0011223344556677",
                "joinedDeviceCount": 3,
                "errorReason": null,
                "lastUpdatedAt": 1_766_800_000_000_i64
            }
        }
    })
}

fn user_json() -> Value {
    json!({
        "id": "user1",
        "name": "John Doe",
        "firstName": "John",
        "lastName": "Doe",
        "email": "john.doe@example.com",
        "ucoreUserId": "a1b2c3d4-e5f6-7890-abcd-ef1234567890",
        "modelKey": "user"
    })
}

fn ulp_user_json(status: &str) -> Value {
    json!({
        "id": "ulp1",
        "firstName": "John",
        "lastName": "Doe",
        "fullName": "John Doe",
        "email": "",
        "status": status,
        "modelKey": "ulpUser"
    })
}

#[tokio::test]
async fn test_bridges_list() {
    let nulls = json!({
        "id": "bridge2", "modelKey": "bridge", "state": "REBOOTING", "name": null,
        "type": null, "guid": null, "mac": "D021F98B6AED", "platform": null,
        "clients": [], "maxClients": 0
    });
    let server = serve_get("bridges", json!([bridge_json(), nulls])).await;

    let bridges = client_for(&server).bridges().await.unwrap();
    assert_eq!(bridges.len(), 2);

    let first = &bridges[0];
    assert_eq!(first.model_key, ModelKey::Bridge);
    assert_eq!(first.state, ProtectDeviceState::Connected);
    assert_eq!(first.name, "Garage Bridge");
    assert_eq!(first.device_type.as_deref(), Some("UFP-UAP-B"));
    assert_eq!(
        first.guid.as_deref(),
        Some("6b8fdd7c-7e4c-4156-bb39-be05ca855491")
    );
    assert_eq!(first.mac.as_ref().unwrap().as_str(), "24A43C3DFEB9");
    assert_eq!(first.platform.as_deref(), Some("mt7621"));
    assert_eq!(first.clients[1].as_str(), "112233445566");
    assert_eq!(first.max_clients, Some(7));

    let second = &bridges[1];
    assert_eq!(second.state, ProtectDeviceState::Unknown);
    assert_eq!(second.name, "");
    assert_eq!(second.device_type, None);
    assert_eq!(second.platform, None);
    assert!(second.clients.is_empty());
}

#[tokio::test]
async fn test_bridge_get_and_patch() {
    let server = serve_get("bridges/bridge1", bridge_json()).await;
    let bridge = client_for(&server).bridge("bridge1").await.unwrap();
    assert_eq!(bridge.id, "bridge1");

    let server = serve_patch("bridges/bridge1", json!({ "name": "New" }), bridge_json()).await;
    let patch = BridgePatch {
        name: Some("New".to_string()),
    };
    let bridge = client_for(&server)
        .patch_bridge("bridge1", patch)
        .await
        .unwrap();
    assert_eq!(bridge.id, "bridge1");
}

#[tokio::test]
async fn test_fob_parses_every_field() {
    let server = serve_get("fobs/fob1", fob_json()).await;

    let fob = client_for(&server).fob("fob1").await.unwrap();
    assert_eq!(fob.model_key, ModelKey::Fob);
    assert_eq!(fob.device_type.as_deref(), Some("UP-Keypad"));
    assert_eq!(fob.away_state, FobAwayState::NoRecentHeartbeat);
    assert_eq!(fob.button_labels, FobButtonLabels::SecurityActions);

    let flags = fob.feature_flags.unwrap();
    assert_eq!(flags.has_keypad, Some(true));
    assert_eq!(
        flags.buttons,
        vec![
            FobButton::Function,
            FobButton::AlarmHubButton,
            FobButton::Arm,
            FobButton::Disarm,
            FobButton::Night,
            FobButton::Panic,
            FobButton::Left,
            FobButton::Right,
            FobButton::Input1,
            FobButton::Input2,
            FobButton::Main,
            FobButton::Unknown,
        ]
    );

    let arm = fob.arm_control_settings.unwrap();
    assert_eq!(arm.enabled, Some(true));
    assert_eq!(arm.arm_profile_id.as_deref(), Some("profile1"));
    assert_eq!(arm.night_profile_id, None);

    assert_eq!(
        fob.keypad_settings.unwrap(),
        FobKeypadSettings {
            beep_enabled: Some(true),
            beep_volume: Some(100),
            arm_indicator_enabled: Some(true),
            arm_indicator_interval: Some(60),
            arm_indicator_brightness: Some(80),
            night_indicator_enabled: Some(false),
            night_indicator_interval: Some(1),
            night_indicator_brightness: Some(5),
        }
    );

    let wireless = fob.wireless_connection_state.unwrap();
    let signal = wireless.signal_state.unwrap();
    assert_eq!(signal.signal_quality, Some(85.0));
    assert_eq!(signal.signal_strength, Some(-45.5));
    let battery = wireless.battery_status.unwrap();
    assert_eq!(battery.percentage, Some(95.0));
    assert_eq!(battery.is_low, Some(false));
    assert_eq!(wireless.bridge.as_deref(), Some("bridge1"));
}

#[tokio::test]
async fn test_fobs_list_with_nulls_and_unknown_enums() {
    let mut other = fob_json();
    other["name"] = Value::Null;
    other["awayState"] = json!("ON_HOLIDAY");
    other["buttonLabels"] = json!("emoji");
    other["wirelessConnectionState"] = json!({
        "signalState": { "signalQuality": null, "signalStrength": null },
        "batteryStatus": { "percentage": null, "isLow": true },
        "bridge": null
    });
    let server = serve_get("fobs", json!([fob_json(), other])).await;

    let fobs = client_for(&server).fobs().await.unwrap();
    assert_eq!(fobs.len(), 2);
    let other = &fobs[1];
    assert_eq!(other.name, "");
    assert_eq!(other.away_state, FobAwayState::Unknown);
    assert_eq!(other.button_labels, FobButtonLabels::Unknown);
    let wireless = other.wireless_connection_state.as_ref().unwrap();
    assert_eq!(wireless.bridge, None);
    assert_eq!(wireless.signal_state.as_ref().unwrap().signal_quality, None);
    assert_eq!(wireless.battery_status.as_ref().unwrap().percentage, None);
}

#[tokio::test]
async fn test_patch_fob_body() {
    let server = serve_patch("fobs/fob1", json!({ "name": "New" }), fob_json()).await;
    let patch = FobPatch {
        name: Some("New".to_string()),
    };
    let fob = client_for(&server).patch_fob("fob1", patch).await.unwrap();
    assert_eq!(fob.id, "fob1");

    // Unset fields are left out rather than sent as null.
    let server = serve_patch("fobs/fob1", json!({}), fob_json()).await;
    client_for(&server)
        .patch_fob("fob1", FobPatch::default())
        .await
        .unwrap();
}

#[tokio::test]
async fn test_link_station_parses_every_field() {
    let server = serve_get("link-stations/ls1", link_station_json()).await;

    let station = client_for(&server).link_station("ls1").await.unwrap();
    assert_eq!(station.model_key, ModelKey::LinkStation);
    assert_eq!(station.state, ProtectDeviceState::Connecting);
    assert_eq!(station.name, "Attic Gateway");
    assert_eq!(station.is_alarm_hub, Some(false));
    assert_eq!(station.led_settings.unwrap().is_enabled, Some(true));
    assert_eq!(station.last_event, Some(TimestampMillis(1_445_408_038_748)));
    assert!(station.alarm_hub.is_none());

    let network = station.thread_state.unwrap().network.unwrap();
    assert_eq!(network.status, ThreadNetworkStatus::Ready);
    assert_eq!(network.role, Some(ThreadRole::Leader));
    assert_eq!(network.network_name.as_deref(), Some("unifi-thread"));
    assert_eq!(network.channel, Some(26));
    assert_eq!(network.pan_id.as_deref(), Some("a1B2"));
    assert_eq!(network.extended_pan_id.as_deref(), Some("0011223344556677"));
    assert_eq!(network.joined_device_count, Some(3));
    assert_eq!(network.error_reason, None);
    assert_eq!(
        network.last_updated_at,
        Some(TimestampMillis(1_766_800_000_000))
    );
}

#[tokio::test]
async fn test_link_stations_list_with_nulls_and_unknown_enums() {
    let mut no_thread = link_station_json();
    no_thread["lastEvent"] = Value::Null;
    no_thread["threadState"] = json!({ "network": null });

    let mut unknown = link_station_json();
    unknown["threadState"]["network"]["status"] = json!("rebuilding");
    unknown["threadState"]["network"]["role"] = json!("overlord");

    let mut failed = link_station_json();
    failed["threadState"]["network"] = json!({
        "status": "error", "role": null, "networkName": null, "channel": null,
        "panId": null, "extendedPanId": null, "joinedDeviceCount": 0,
        "errorReason": "radio offline", "lastUpdatedAt": 1_766_800_000_000_i64
    });

    let server = serve_get("link-stations", json!([no_thread, unknown, failed])).await;
    let stations = client_for(&server).link_stations().await.unwrap();
    assert_eq!(stations.len(), 3);

    let network = |i: usize| stations[i].thread_state.as_ref().unwrap().network.as_ref();
    assert_eq!(stations[0].last_event, None);
    assert!(network(0).is_none());
    assert_eq!(network(1).unwrap().status, ThreadNetworkStatus::Unknown);
    assert_eq!(network(1).unwrap().role, Some(ThreadRole::Unknown));
    assert_eq!(network(2).unwrap().status, ThreadNetworkStatus::Error);
    assert_eq!(network(2).unwrap().role, None);
    assert_eq!(
        network(2).unwrap().error_reason.as_deref(),
        Some("radio offline")
    );
}

#[tokio::test]
async fn test_link_station_with_alarm_hub_status() {
    let mut hub = link_station_json();
    hub["isAlarmHub"] = json!(true);
    hub["alarmHub"] = json!({
        "armed": "on", "buckboost": "off", "currentMeterChannelStatus": {},
        "currentMeterStatus": {}, "powerMeter": {}, "output": {}, "input": {}
    });
    let server = serve_get("link-stations/ls1", hub).await;

    let station = client_for(&server).link_station("ls1").await.unwrap();
    assert_eq!(station.is_alarm_hub, Some(true));
    assert!(station.alarm_hub.is_some());
}

#[tokio::test]
async fn test_patch_link_station_body() {
    let server = serve_patch(
        "link-stations/ls1",
        json!({ "name": "New" }),
        link_station_json(),
    )
    .await;
    let patch = LinkStationPatch {
        name: Some("New".to_string()),
    };
    let station = client_for(&server)
        .patch_link_station("ls1", patch)
        .await
        .unwrap();
    assert_eq!(station.id, "ls1");
}

#[tokio::test]
async fn test_users_list_and_get() {
    let local = json!({
        "id": "user2", "name": "Local Admin", "firstName": null, "lastName": null,
        "email": null, "ucoreUserId": null, "modelKey": "user"
    });
    let server = serve_get("users", json!([user_json(), local])).await;
    let users = client_for(&server).users().await.unwrap();
    assert_eq!(users.len(), 2);
    assert_eq!(users[1].name, "Local Admin");
    assert_eq!(users[1].first_name, None);
    assert_eq!(users[1].email, None);
    assert_eq!(users[1].ucore_user_id, None);

    let server = serve_get("users/user1", user_json()).await;
    let user = client_for(&server).user("user1").await.unwrap();
    assert_eq!(user.model_key, ModelKey::User);
    assert_eq!(user.name, "John Doe");
    assert_eq!(user.first_name.as_deref(), Some("John"));
    assert_eq!(user.last_name.as_deref(), Some("Doe"));
    assert_eq!(user.email.as_deref(), Some("john.doe@example.com"));
    assert_eq!(
        user.ucore_user_id.as_deref(),
        Some("a1b2c3d4-e5f6-7890-abcd-ef1234567890")
    );
}

#[tokio::test]
async fn test_ulp_users_list_and_get() {
    let server = serve_get(
        "ulp-users",
        json!([
            ulp_user_json("ACTIVE"),
            ulp_user_json("DEACTIVATED"),
            ulp_user_json("PENDING")
        ]),
    )
    .await;
    let users = client_for(&server).ulp_users().await.unwrap();
    let statuses: Vec<_> = users.iter().map(|u| u.status).collect();
    assert_eq!(
        statuses,
        vec![
            UlpUserStatus::Active,
            UlpUserStatus::Deactivated,
            UlpUserStatus::Unknown
        ]
    );

    let server = serve_get("ulp-users/ulp1", ulp_user_json("ACTIVE")).await;
    let user = client_for(&server).ulp_user("ulp1").await.unwrap();
    assert_eq!(user.first_name, "John");
    assert_eq!(user.last_name, "Doe");
    assert_eq!(user.model_key, ModelKey::UlpUser);
    assert_eq!(user.full_name, "John Doe");
    assert_eq!(user.email, "");
}

#[tokio::test]
async fn test_ids_are_encoded_and_errors_surface() {
    let server = MockServer::start().await;
    let client = client_for(&server);
    // Nothing is mounted, so every request gets a 404.
    let id = "../a/b?c";
    let results = [
        client.bridge(id).await.err(),
        client.patch_bridge(id, BridgePatch::default()).await.err(),
        client.fob(id).await.err(),
        client.patch_fob(id, FobPatch::default()).await.err(),
        client.link_station(id).await.err(),
        client
            .patch_link_station(id, LinkStationPatch::default())
            .await
            .err(),
        client.user(id).await.err(),
        client.ulp_user(id).await.err(),
    ];
    for error in results {
        assert!(matches!(error, Some(Error::Api { status: 404, .. })));
    }

    for request in server.received_requests().await.unwrap() {
        let suffix = request
            .url
            .path()
            .strip_prefix(&format!("{BASE}/"))
            .unwrap();
        assert_eq!(suffix.split('/').count(), 2, "unencoded ID in {suffix}");
        assert_eq!(request.url.query(), None);
    }
}
