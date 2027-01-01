#![cfg(feature = "protect")]

use rustifi::api::endpoint::Endpoint;
use rustifi::protect::api::relays::ActivateRelayOutput;
use rustifi::protect::models::alarm_hub::{
    AlarmHubAlert, AlarmHubAuxiliaryPowerState, AlarmHubBatteryLevel, AlarmHubConnection,
    AlarmHubCoverStatus, AlarmHubEfuse, AlarmHubEfuseAlert, AlarmHubIdleSubState,
    AlarmHubInputContact, AlarmHubInputStatus, AlarmHubInputType, AlarmHubOutputContact,
    AlarmHubOutputLabel, AlarmHubOutputMode, AlarmHubOutputTrigger, AlarmHubPatch, AlarmHubPin,
    AlarmHubPowerLevel, AlarmHubStatus, AlarmHubSwitch, AlarmHubTamperStatus,
    AlarmHubTerminalState,
};
use rustifi::protect::models::relay::{
    Relay, RelayInputActionTrigger, RelayInputActionType, RelayInputState, RelayLedSettings,
    RelayOutputActivation, RelayOutputRebootState, RelayOutputState, RelayOutputType, RelayPatch,
};
use rustifi::protect::models::siren::{
    Siren, SirenConnectionType, SirenDuration, SirenLedSettings, SirenPatch,
};
use rustifi::protect::models::speaker::{Speaker, SpeakerMode, SpeakerPatch, SpeakerStatus};
use rustifi::protect::models::{ModelKey, ProtectDeviceState, TimestampMillis};
use rustifi::protect::ProtectClient;
use rustifi::Error;
use serde_json::{json, Value};
use wiremock::matchers::{body_json, header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const BASE: &str = "/proxy/protect/integration/v1";
const TOGGLE_HUB_OUTPUT: AlarmHubOutputTrigger = AlarmHubOutputTrigger {
    enable: None,
    delay: None,
    duration: None,
};

fn client_for(server: &MockServer) -> ProtectClient {
    ProtectClient::new(server.uri(), "test-api-key").unwrap()
}

/// Mount one expected request that answers 200 with `response`.
async fn mock_json(server: &MockServer, verb: &str, route: &str, response: Value) {
    Mock::given(method(verb))
        .and(path(format!("{BASE}/{route}")))
        .and(header("X-API-Key", "test-api-key"))
        .respond_with(ResponseTemplate::new(200).set_body_json(response))
        .expect(1)
        .mount(server)
        .await;
}

/// Mount one expected PATCH with exactly `body` that answers with `response`.
async fn mock_patch(server: &MockServer, route: &str, body: Value, response: Value) {
    Mock::given(method("PATCH"))
        .and(path(format!("{BASE}/{route}")))
        .and(body_json(body))
        .respond_with(ResponseTemplate::new(200).set_body_json(response))
        .expect(1)
        .mount(server)
        .await;
}

/// Mount one expected POST with exactly `body` that answers 204.
async fn mock_action(server: &MockServer, route: &str, body: Value) {
    Mock::given(method("POST"))
        .and(path(format!("{BASE}/{route}")))
        .and(body_json(body))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(server)
        .await;
}

/// Mount one expected POST that answers 204, and check it had no body.
async fn assert_bodyless_action(server: &MockServer, route: &str) {
    let requests = server.received_requests().await.unwrap();
    let request = requests
        .iter()
        .find(|r| r.url.path() == format!("{BASE}/{route}"))
        .unwrap();
    assert_eq!(request.method.as_str(), "POST");
    assert_eq!(request.body, b"");
}

async fn mock_bodyless_action(server: &MockServer, route: &str) {
    Mock::given(method("POST"))
        .and(path(format!("{BASE}/{route}")))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(server)
        .await;
}

fn wireless() -> Value {
    json!({
        "signalState": { "signalQuality": 85, "signalStrength": -45 },
        "batteryStatus": { "percentage": 95, "isLow": false },
        "bridge": "bridge1"
    })
}

fn siren_json() -> Value {
    json!({
        "id": "siren1", "modelKey": "siren", "state": "CONNECTED", "name": "Yard",
        "type": "UP Siren", "guid": "6b8fdd7c-7e4c-4156-bb39-be05ca855491",
        "mac": "24A43C3DFEB9", "volume": 80,
        "ledSettings": { "isEnabled": true },
        "sirenStatus": {
            "isActive": true, "activatedAt": 1_445_408_038_748_i64, "duration": 10000
        },
        "connectionType": "lora",
        "wirelessConnectionState": wireless()
    })
}

fn relay_json() -> Value {
    json!({
        "id": "relay1", "modelKey": "relay", "state": "CONNECTED", "name": null,
        "type": null, "guid": null, "mac": "24A43C3DFEB9",
        "ledSettings": { "isEnabled": false },
        "outputs": [
            {
                "id": 0, "name": "Garage Door", "type": "garageDoor", "delay": 0,
                "pulseDuration": 1000, "state": "offOtp", "rebootState": "restore"
            },
            {
                "id": 1, "name": null, "type": null, "delay": null,
                "pulseDuration": null, "state": null, "rebootState": "somethingNew"
            }
        ],
        "inputs": [
            {
                "id": 0, "name": "Door Sensor", "state": "off", "actionTrigger": "switchedOn",
                "actionType": "followInput", "actionOutputId": 1
            },
            {
                "id": 1, "name": null, "state": null, "actionTrigger": null,
                "actionType": "somethingNew", "actionOutputId": null
            }
        ],
        "wirelessConnectionState": wireless()
    })
}

fn speaker_json() -> Value {
    json!({
        "id": "speaker1", "modelKey": "speaker", "state": "DISCONNECTED", "name": "Lobby",
        "type": "UP Speaker", "guid": null, "mac": "24A43C3DFEB9",
        "volume": 0, "micVolume": 100, "isMicEnabled": true,
        "speakerState": { "status": "tts_playing", "mode": "talk" },
        "featureFlags": { "hasMic": true }
    })
}

fn alarm_hub_json() -> Value {
    json!({
        "id": "hub1", "modelKey": "linkstation", "state": "CONNECTED", "name": "Hub",
        "type": "Alarm Hub", "guid": null, "mac": "24A43C3DFEB9", "isAlarmHub": true,
        "ledSettings": { "isEnabled": true }, "lastEvent": null,
        "alarmHub": alarm_hub_status_json(),
        "threadState": { "network": null }
    })
}

fn alarm_hub_status_json() -> Value {
    json!({
        "armed": "on",
        "battery": {
            "charging": "off", "connection": "connected", "voltage": 12.6, "batteryStatus": "low"
        },
        "buckboost": "off",
        "connector": {
            "emergency": { "+": "connected", "-": "disconnected" },
            "12v": { "1": { "+": "connected", "-": "connected" } },
            "relay": { "1": { "com": "connected", "nc": "disconnected", "no": "connected" } },
            "tb": { "1": { "+": "disconnected", "-": "connected" } },
            "battery": "connected",
            "poeout": "disconnected"
        },
        "cover": { "distance": 12, "status": "close" },
        "deviceTamperStatus": "restored",
        "currentMeterChannelStatus": { "1": {
            "criticalAlarm": "alert", "criticalThreshold": 2.5, "value": 0.4,
            "warningAlarm": "normal", "warningThreshold": 2
        } },
        "currentMeterStatus": { "1": {
            "critical": "normal", "efuse": "warning", "enable": "on",
            "powerValid": "alert", "timingControl": "normal", "warning": "normal"
        } },
        "inputPower": { "bt": "low", "typ1": "high", "typ2": "low" },
        "poeout": { "connection": "connected", "powerSupply": "on" },
        "powerMeter": { "1": {
            "alarm": "normal", "current": 0.1, "efuse": "fault", "enable": "on",
            "power": 1.2, "powerThreshold": 20, "voltage": 12
        } },
        "output": { "1": {
            "enable": "on", "active": "off", "status": "wet",
            "delay": 0, "duration": 5000, "name": "Strobe"
        } },
        "input": {
            "1": {
                "enable": "on", "type": "nc", "eolr": 2, "resistor": 5.6, "status": "short",
                "trigger": 1, "name": "Window", "inputType": "GLASS_BREAK",
                "allowedArmingProfiles": ["profile1"], "triggerWhenDisarmed": "off",
                "triggerOnCurrentArmingProfile": "on",
                "lastTriggeredAt": 1_445_408_038_748_i64, "cameraId": "cam1", "powerReset": true
            },
            "2": {
                "enable": "off", "type": "no", "eolr": 0, "resistor": 0,
                "status": "somethingNew", "trigger": 0, "lastTriggeredAt": null, "cameraId": null
            }
        },
        "inputTerminalStatus": { "1": {
            "plusPinStatus": "not-connected", "minusPinStatus": "idle",
            "terminalStatus": "partially-connected", "idleSubState": "closed"
        } },
        "outputTerminalStatus": { "1": {
            "pins": { "no": "idle", "com": "triggered", "nc": "disabled" },
            "statusLabel": "active", "mode": "powered-12v", "efuseAlert": "over-current",
            "wiredPins": ["+", "-", "nc", "no", "com", "somethingNew"]
        } },
        "emergencyTerminalStatus": null,
        "auxiliaryPowerTerminalStatus": { "1": {
            "plusPinStatus": "idle", "minusPinStatus": "cut", "status": "partially-connected",
            "currentMa": 120.5, "loadPercent": 12
        } }
    })
}

#[tokio::test]
async fn test_get_sirens_and_siren() {
    let server = MockServer::start().await;
    mock_json(&server, "GET", "sirens", json!([siren_json()])).await;
    mock_json(&server, "GET", "sirens/siren1", siren_json()).await;

    let client = client_for(&server);
    let sirens = client.sirens().await.unwrap();
    let siren = client.siren("siren1").await.unwrap();
    assert_eq!(sirens, vec![siren.clone()]);

    assert_eq!(siren.state, ProtectDeviceState::Connected);
    assert_eq!(siren.model_key, ModelKey::Siren);
    assert_eq!(siren.name, "Yard");
    assert_eq!(siren.type_field.as_deref(), Some("UP Siren"));
    assert_eq!(siren.volume, Some(80));
    assert!(siren.led_settings.unwrap().is_enabled);
    assert_eq!(siren.connection_type, SirenConnectionType::Lora);
    let status = siren.siren_status.unwrap();
    assert!(status.is_active);
    assert_eq!(
        status.activated_at,
        Some(TimestampMillis(1_445_408_038_748))
    );
    assert_eq!(status.duration, Some(10_000));
    let wireless = siren.wireless_connection_state.unwrap();
    assert_eq!(wireless.bridge.as_deref(), Some("bridge1"));
}

#[test]
fn test_siren_nulls_and_unknown_connection_type() {
    let mut value = siren_json();
    value["name"] = Value::Null;
    value["connectionType"] = json!("somethingNew");
    value["sirenStatus"] = json!({ "isActive": false, "activatedAt": null, "duration": null });

    let siren: Siren = serde_json::from_value(value).unwrap();
    assert_eq!(siren.name, "");
    assert_eq!(siren.connection_type, SirenConnectionType::Unknown);
    let status = siren.siren_status.unwrap();
    assert_eq!(status.activated_at, None);
    assert_eq!(status.duration, None);
}

#[tokio::test]
async fn test_patch_siren() {
    let server = MockServer::start().await;
    mock_patch(
        &server,
        "sirens/siren1",
        json!({ "name": "Yard", "volume": 80, "ledSettings": { "isEnabled": false } }),
        siren_json(),
    )
    .await;

    let patch = SirenPatch {
        name: Some("Yard".to_string()),
        volume: Some(80),
        led_settings: Some(SirenLedSettings { is_enabled: false }),
    };
    let siren = client_for(&server)
        .patch_siren("siren1", patch)
        .await
        .unwrap();
    assert_eq!(siren.id, "siren1");
    assert_eq!(
        serde_json::to_value(SirenPatch::default()).unwrap(),
        json!({})
    );
}

#[tokio::test]
async fn test_siren_actions() {
    let server = MockServer::start().await;
    mock_action(&server, "sirens/a/play", json!({ "duration": 30 })).await;
    mock_action(&server, "sirens/b/play", json!({})).await;
    mock_action(&server, "sirens/a/test-sound", json!({ "volume": 50 })).await;
    mock_action(&server, "sirens/b/test-sound", json!({})).await;
    mock_bodyless_action(&server, "sirens/a/stop").await;

    let client = client_for(&server);
    client
        .play_siren("a", Some(SirenDuration::Secs30))
        .await
        .unwrap();
    client.play_siren("b", None).await.unwrap();
    client.test_siren_sound("a", Some(50)).await.unwrap();
    client.test_siren_sound("b", None).await.unwrap();
    client.stop_siren("a").await.unwrap();
    assert_bodyless_action(&server, "sirens/a/stop").await;
}

#[test]
fn test_siren_durations_match_spec() {
    let durations = [
        SirenDuration::Secs5,
        SirenDuration::Secs10,
        SirenDuration::Secs20,
        SirenDuration::Secs30,
    ];
    assert_eq!(
        serde_json::to_value(durations).unwrap(),
        json!([5, 10, 20, 30])
    );
}

#[tokio::test]
async fn test_get_relays_and_relay() {
    let server = MockServer::start().await;
    mock_json(&server, "GET", "relays", json!([relay_json()])).await;
    mock_json(&server, "GET", "relays/relay1", relay_json()).await;

    let client = client_for(&server);
    let relays = client.relays().await.unwrap();
    let relay: Relay = client.relay("relay1").await.unwrap();
    assert_eq!(relays, vec![relay.clone()]);

    assert_eq!(relay.model_key, ModelKey::Relay);
    assert_eq!(relay.name, "");
    assert_eq!(relay.led_settings.unwrap().is_enabled, Some(false));
    assert!(relay.wireless_connection_state.is_some());

    let output = &relay.outputs[0];
    assert_eq!(output.output_type, Some(RelayOutputType::GarageDoor));
    assert_eq!(output.delay, Some(0));
    assert_eq!(output.pulse_duration, Some(1000));
    assert_eq!(output.state, Some(RelayOutputState::OffOtp));
    assert_eq!(output.reboot_state, RelayOutputRebootState::Restore);
    let output = &relay.outputs[1];
    assert_eq!(output.output_type, None);
    assert_eq!(output.state, None);
    assert_eq!(output.reboot_state, RelayOutputRebootState::Unknown);

    let input = &relay.inputs[0];
    assert_eq!(input.state, Some(RelayInputState::Off));
    assert_eq!(
        input.action_trigger,
        Some(RelayInputActionTrigger::SwitchedOn)
    );
    assert_eq!(input.action_type, Some(RelayInputActionType::FollowInput));
    assert_eq!(input.action_output_id, Some(1));
    let input = &relay.inputs[1];
    assert_eq!(input.state, None);
    assert_eq!(input.action_type, Some(RelayInputActionType::Unknown));
}

#[tokio::test]
async fn test_patch_relay() {
    let server = MockServer::start().await;
    mock_patch(
        &server,
        "relays/relay1",
        json!({ "name": "Gate", "ledSettings": { "isEnabled": true } }),
        relay_json(),
    )
    .await;

    let patch = RelayPatch {
        name: Some("Gate".to_string()),
        led_settings: Some(RelayLedSettings {
            is_enabled: Some(true),
        }),
    };
    let relay = client_for(&server)
        .patch_relay("relay1", patch)
        .await
        .unwrap();
    assert_eq!(relay.id, "relay1");
}

#[tokio::test]
async fn test_activate_relay_output() {
    let server = MockServer::start().await;
    mock_action(
        &server,
        "relays/r/outputs/1/activate",
        json!({ "state": "on", "pulseDuration": 1500 }),
    )
    .await;
    mock_action(&server, "relays/r/outputs/0/activate", json!({})).await;

    let client = client_for(&server);
    let activation = RelayOutputActivation::On {
        pulse_duration: Some(1500),
    };
    client
        .activate_relay_output("r", 1, activation)
        .await
        .unwrap();
    client
        .activate_relay_output("r", 0, RelayOutputActivation::Toggle)
        .await
        .unwrap();
    let off = ActivateRelayOutput::new("r", 0, RelayOutputActivation::Off);
    assert_eq!(off.request_body().unwrap(), Some(json!({ "state": "off" })));
}

#[tokio::test]
async fn test_output_503_is_an_api_error() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(503))
        .expect(2)
        .mount(&server)
        .await;

    let client = client_for(&server);
    let relay = client
        .activate_relay_output("r", 0, RelayOutputActivation::Toggle)
        .await;
    assert!(matches!(relay, Err(Error::Api { status: 503, .. })));
    let hub = client
        .trigger_alarm_hub_output("h", 0, TOGGLE_HUB_OUTPUT)
        .await;
    assert!(matches!(hub, Err(Error::Api { status: 503, .. })));
}

#[tokio::test]
async fn test_get_speakers_and_speaker() {
    let server = MockServer::start().await;
    mock_json(&server, "GET", "speakers", json!([speaker_json()])).await;
    mock_json(&server, "GET", "speakers/speaker1", speaker_json()).await;

    let client = client_for(&server);
    let speakers = client.speakers().await.unwrap();
    let speaker = client.speaker("speaker1").await.unwrap();
    assert_eq!(speakers, vec![speaker.clone()]);

    assert_eq!(speaker.state, ProtectDeviceState::Disconnected);
    assert_eq!(speaker.model_key, ModelKey::Speaker);
    assert_eq!(speaker.volume, Some(0));
    assert_eq!(speaker.mic_volume, Some(100));
    assert_eq!(speaker.is_mic_enabled, Some(true));
    let state = speaker.speaker_state.unwrap();
    assert_eq!(state.status, SpeakerStatus::TtsPlaying);
    assert_eq!(state.mode, SpeakerMode::Talk);
    assert_eq!(speaker.feature_flags.unwrap().has_mic, Some(true));
}

#[test]
fn test_speaker_unknown_state() {
    let mut value = speaker_json();
    value["speakerState"] = json!({ "status": "somethingNew", "mode": "somethingNew" });

    let speaker: Speaker = serde_json::from_value(value).unwrap();
    let state = speaker.speaker_state.unwrap();
    assert_eq!(state.status, SpeakerStatus::Unknown);
    assert_eq!(state.mode, SpeakerMode::Unknown);
}

#[tokio::test]
async fn test_patch_speaker() {
    let server = MockServer::start().await;
    mock_patch(
        &server,
        "speakers/speaker1",
        json!({ "name": "Lobby", "volume": 0, "micVolume": 10, "isMicEnabled": false }),
        speaker_json(),
    )
    .await;

    let patch = SpeakerPatch {
        name: Some("Lobby".to_string()),
        volume: Some(0),
        mic_volume: Some(10),
        is_mic_enabled: Some(false),
    };
    let speaker = client_for(&server)
        .patch_speaker("speaker1", patch)
        .await
        .unwrap();
    assert_eq!(speaker.id, "speaker1");
}

#[tokio::test]
async fn test_speaker_actions() {
    let server = MockServer::start().await;
    mock_action(&server, "speakers/a/test-sound", json!({ "volume": 0 })).await;
    mock_action(&server, "speakers/b/test-sound", json!({})).await;
    mock_bodyless_action(&server, "speakers/a/stop-siren").await;

    let client = client_for(&server);
    client.test_speaker_sound("a", Some(0)).await.unwrap();
    client.test_speaker_sound("b", None).await.unwrap();
    client.stop_speaker_siren("a").await.unwrap();
    assert_bodyless_action(&server, "speakers/a/stop-siren").await;
}

#[tokio::test]
async fn test_get_alarm_hubs_and_alarm_hub() {
    let server = MockServer::start().await;
    mock_json(&server, "GET", "alarm-hubs", json!([alarm_hub_json()])).await;
    mock_json(&server, "GET", "alarm-hubs/hub1", alarm_hub_json()).await;

    let client = client_for(&server);
    let hubs = client.alarm_hubs().await.unwrap();
    let hub = client.alarm_hub("hub1").await.unwrap();
    assert_eq!(hubs, vec![hub.clone()]);
    assert_eq!(hub.model_key, ModelKey::LinkStation);
    assert_eq!(hub.id, "hub1");
    assert_eq!(hub.alarm_hub.unwrap().armed, AlarmHubSwitch::On);
}

#[test]
fn test_alarm_hub_status_power_and_wiring() {
    let status: AlarmHubStatus = serde_json::from_value(alarm_hub_status_json()).unwrap();

    assert_eq!(status.buckboost, AlarmHubSwitch::Off);
    let battery = status.battery.unwrap();
    assert_eq!(battery.voltage, Some(12.6));
    assert_eq!(battery.battery_status, Some(AlarmHubBatteryLevel::Low));

    let connector = status.connector.unwrap();
    let emergency = connector.emergency.unwrap();
    assert_eq!(emergency.plus, AlarmHubConnection::Connected);
    assert_eq!(emergency.minus, AlarmHubConnection::Disconnected);
    assert_eq!(
        connector.twelve_volt.unwrap()["1"].plus,
        AlarmHubConnection::Connected
    );
    assert_eq!(
        connector.relay.unwrap()["1"].nc,
        AlarmHubConnection::Disconnected
    );
    assert_eq!(
        connector.tb.unwrap()["1"].plus,
        AlarmHubConnection::Disconnected
    );
    assert_eq!(connector.battery, Some(AlarmHubConnection::Connected));
    assert_eq!(connector.poeout, Some(AlarmHubConnection::Disconnected));

    let cover = status.cover.unwrap();
    assert_eq!(cover.distance, Some(12));
    assert_eq!(cover.status, Some(AlarmHubCoverStatus::Close));
    assert_eq!(
        status.device_tamper_status,
        Some(AlarmHubTamperStatus::Restored)
    );

    let channel = status.current_meter_channel_status["1"];
    assert_eq!(channel.critical_alarm, AlarmHubAlert::Alert);
    assert!((channel.critical_threshold - 2.5).abs() < f64::EPSILON);
    let meter = status.current_meter_status["1"];
    assert_eq!(meter.efuse, AlarmHubEfuse::Warning);
    assert_eq!(meter.power_valid, AlarmHubAlert::Alert);
    assert_eq!(status.power_meter["1"].efuse, AlarmHubEfuse::Fault);
    assert_eq!(
        status.input_power.unwrap().typ1,
        Some(AlarmHubPowerLevel::High)
    );
    assert_eq!(
        status.poeout.unwrap().power_supply,
        Some(AlarmHubSwitch::On)
    );
}

#[test]
fn test_alarm_hub_status_channels_and_terminals() {
    let status: AlarmHubStatus = serde_json::from_value(alarm_hub_status_json()).unwrap();

    let output = &status.output["1"];
    assert_eq!(output.status, AlarmHubOutputContact::Wet);
    assert_eq!(output.duration, Some(5000));

    let input = &status.input["1"];
    assert_eq!(input.contact, AlarmHubInputContact::NormallyClosed);
    assert_eq!(input.eolr, 2);
    assert_eq!(input.status, AlarmHubInputStatus::Short);
    assert_eq!(input.input_type, Some(AlarmHubInputType::GlassBreak));
    assert_eq!(
        input.last_triggered_at,
        Some(TimestampMillis(1_445_408_038_748))
    );
    assert_eq!(input.camera_id.as_deref(), Some("cam1"));
    assert_eq!(input.power_reset, Some(true));
    let input = &status.input["2"];
    assert_eq!(input.contact, AlarmHubInputContact::NormallyOpen);
    assert_eq!(input.status, AlarmHubInputStatus::Unknown);
    assert_eq!(input.camera_id, None);

    let terminal = status.input_terminal_status.unwrap()["1"];
    assert_eq!(
        terminal.plus_pin_status,
        AlarmHubTerminalState::NotConnected
    );
    assert_eq!(
        terminal.terminal_status,
        AlarmHubTerminalState::PartiallyConnected
    );
    assert_eq!(terminal.idle_sub_state, Some(AlarmHubIdleSubState::Closed));

    let terminal = &status.output_terminal_status.unwrap()["1"];
    assert_eq!(terminal.pins.com, AlarmHubTerminalState::Triggered);
    assert_eq!(terminal.status_label, AlarmHubOutputLabel::Active);
    assert_eq!(terminal.mode, AlarmHubOutputMode::Powered12v);
    assert_eq!(terminal.efuse_alert, AlarmHubEfuseAlert::OverCurrent);
    assert_eq!(
        terminal.wired_pins,
        [
            AlarmHubPin::Plus,
            AlarmHubPin::Minus,
            AlarmHubPin::NormallyClosed,
            AlarmHubPin::NormallyOpen,
            AlarmHubPin::Common,
            AlarmHubPin::Unknown,
        ]
    );

    assert_eq!(status.emergency_terminal_status, None);
    let auxiliary = status.auxiliary_power_terminal_status.unwrap()["1"];
    assert_eq!(auxiliary.minus_pin_status, AlarmHubTerminalState::Cut);
    assert_eq!(
        auxiliary.status,
        AlarmHubAuxiliaryPowerState::PartiallyConnected
    );
    assert_eq!(auxiliary.current_ma, Some(120.5));
}

#[tokio::test]
async fn test_patch_alarm_hub_encodes_id() {
    let server = MockServer::start().await;
    mock_patch(
        &server,
        "alarm-hubs/hub%2F1",
        json!({ "name": "Hub" }),
        alarm_hub_json(),
    )
    .await;

    let patch = AlarmHubPatch {
        name: Some("Hub".to_string()),
    };
    let hub = client_for(&server)
        .patch_alarm_hub("hub/1", patch)
        .await
        .unwrap();
    assert_eq!(hub.id, "hub1");
}

#[tokio::test]
async fn test_trigger_alarm_hub_output() {
    let server = MockServer::start().await;
    mock_action(
        &server,
        "alarm-hubs/h/outputs/1/trigger",
        json!({ "enable": true, "delay": 0, "duration": 5000 }),
    )
    .await;
    mock_action(&server, "alarm-hubs/h/outputs/0/trigger", json!({})).await;

    let client = client_for(&server);
    let trigger = AlarmHubOutputTrigger {
        enable: Some(true),
        delay: Some(0),
        duration: Some(5000),
    };
    client
        .trigger_alarm_hub_output("h", 1, trigger)
        .await
        .unwrap();
    client
        .trigger_alarm_hub_output("h", 0, TOGGLE_HUB_OUTPUT)
        .await
        .unwrap();
}
