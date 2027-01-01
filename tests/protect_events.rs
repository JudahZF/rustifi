#![cfg(feature = "protect")]

use rustifi::protect::models::event::{
    EventAlarmType, EventInputState, EventMetadata, EventMountType, EventSensorType, EventStatus,
    ModelUpdate, SmokeTestSource,
};
use rustifi::protect::models::{
    DeviceUpdate, ModelKey, ProtectEvent, ProtectEventType, SmartDetectType, WsAction, WsMessage,
};
use serde_json::json;

#[test]
fn test_smart_detect_add_frame() {
    let json_data = json!({
        "type": "add",
        "item": {
            "id": "68386a43006bf603e4002b3d",
            "modelKey": "event",
            "type": "smartDetectZone",
            "start": 1_748_517_571_853_i64,
            "device": "61ddb03ba0a70603e4004fab",
            "smartDetectTypes": ["person"]
        }
    });

    let msg: WsMessage<ProtectEvent> = serde_json::from_value(json_data).unwrap();
    assert_eq!(msg.action, WsAction::Add);
    assert_eq!(msg.item.model_key, ModelKey::Event);
    assert_eq!(msg.item.event_type, ProtectEventType::SmartDetectZone);
    assert_eq!(msg.item.start, 1_748_517_571_853);
    assert_eq!(msg.item.end, None);
    assert_eq!(msg.item.device, "61ddb03ba0a70603e4004fab");
    assert_eq!(msg.item.smart_detect_types, vec![SmartDetectType::Person]);
}

#[test]
fn test_smart_detect_update_frame_with_end() {
    let json_data = json!({
        "type": "update",
        "item": {
            "id": "68386a43006bf603e4002b3d",
            "modelKey": "event",
            "type": "smartDetectZone",
            "start": 1_748_517_571_853_i64,
            "end": 1_748_517_581_453_i64,
            "device": "61ddb03ba0a70603e4004fab",
            "smartDetectTypes": ["face", "person"]
        }
    });

    let msg: WsMessage<ProtectEvent> = serde_json::from_value(json_data).unwrap();
    assert_eq!(msg.action, WsAction::Update);
    assert_eq!(msg.item.end, Some(1_748_517_581_453));
    assert_eq!(
        msg.item.smart_detect_types,
        vec![SmartDetectType::Face, SmartDetectType::Person]
    );
}

#[test]
fn test_motion_event_frame() {
    let json_data = json!({
        "type": "add",
        "item": {
            "id": "68386a43006bf603e4002b3e",
            "modelKey": "event",
            "type": "motion",
            "start": 1_748_517_571_853_i64,
            "device": "61ddb03ba0a70603e4004fab"
        }
    });

    let msg: WsMessage<ProtectEvent> = serde_json::from_value(json_data).unwrap();
    assert_eq!(msg.item.event_type, ProtectEventType::Motion);
    assert_eq!(msg.item.smart_detect_types, []);
}

#[test]
fn test_doorbell_ring_frame() {
    let json_data = json!({
        "type": "add",
        "item": {
            "id": "68386a43006bf603e4002b3f",
            "modelKey": "event",
            "type": "ring",
            "start": 1_748_517_571_853_i64,
            "device": "61ddb03ba0a70603e4004fab"
        }
    });

    let msg: WsMessage<ProtectEvent> = serde_json::from_value(json_data).unwrap();
    assert_eq!(msg.item.event_type, ProtectEventType::Doorbell);
}

#[test]
fn test_unknown_event_and_detect_types_tolerated() {
    let json_data = json!({
        "type": "add",
        "item": {
            "id": "abc",
            "modelKey": "event",
            "type": "someFutureEventType",
            "start": 1i64,
            "device": "dev1",
            "smartDetectTypes": ["hoverboard", "person"]
        }
    });

    let msg: WsMessage<ProtectEvent> = serde_json::from_value(json_data).unwrap();
    assert_eq!(msg.item.event_type, ProtectEventType::Unknown);
    assert_eq!(
        msg.item.smart_detect_types,
        vec![SmartDetectType::Unknown, SmartDetectType::Person]
    );
}

#[test]
fn test_unknown_ws_action_tolerated() {
    let json_data = json!({
        "type": "somethingElse",
        "item": {
            "id": "abc",
            "modelKey": "event",
            "type": "motion",
            "start": 1i64,
            "device": "dev1"
        }
    });

    let msg: WsMessage<ProtectEvent> = serde_json::from_value(json_data).unwrap();
    assert_eq!(msg.action, WsAction::Unknown);
}

#[test]
fn test_device_update_frame() {
    let json_data = json!({
        "type": "update",
        "item": {
            "id": "61ddb03ba0a70603e4004fab",
            "modelKey": "camera",
            "state": "CONNECTED",
            "isMicEnabled": false
        }
    });

    let msg: WsMessage<DeviceUpdate> = serde_json::from_value(json_data).unwrap();
    assert_eq!(msg.action, WsAction::Update);
    assert_eq!(msg.item.id, "61ddb03ba0a70603e4004fab");
    assert_eq!(msg.item.model_key, ModelKey::Camera);
    assert_eq!(msg.item.fields.get("isMicEnabled"), Some(&json!(false)));
    assert_eq!(msg.item.fields.get("state"), Some(&json!("CONNECTED")));
}

#[test]
fn test_smart_detection_frame_with_null_classes() {
    let message: WsMessage<ProtectEvent> = serde_json::from_value(json!({
        "type": "update",
        "item": {
            "id": "event7", "modelKey": "event", "type": "smartDetectZone",
            "device": "camera", "start": 1_741_267_544_209_i64, "smartDetectTypes": null,
        },
    }))
    .unwrap();

    assert_eq!(message.item.event_type, ProtectEventType::SmartDetectZone);
    assert_eq!(message.item.smart_detect_types, []);
}

#[test]
fn test_bulk_device_update_preserves_all_ids() {
    let message: WsMessage<DeviceUpdate> = serde_json::from_value(json!({
        "type": "update",
        "item": {
            "id": ["cam1", "cam2"],
            "modelKey": "camera",
            "isMicEnabled": false,
        },
    }))
    .unwrap();

    assert_eq!(
        message.item.device_ids().collect::<Vec<_>>(),
        ["cam1", "cam2"]
    );
    assert_eq!(message.item.fields["isMicEnabled"], false);
}

#[test]
fn test_every_spec_event_type_is_known() {
    for name in [
        "ring",
        "sensorExtremeValues",
        "sensorWaterLeak",
        "sensorTamper",
        "sensorBatteryLow",
        "sensorAlarm",
        "sensorVape",
        "sensorOpened",
        "sensorClosed",
        "sensorSmokeTest",
        "sensorSmokeBatteryLow",
        "sensorSmokeNeedsCleaning",
        "sensorSmokeFault",
        "sensorCoFault",
        "sensorSmokeEndOfLife",
        "sensorMotion",
        "sensorButtonPressed",
        "lightMotion",
        "motion",
        "smartAudioDetect",
        "smartDetectZone",
        "smartDetectLine",
        "smartDetectLoiterZone",
        "relayInputChanged",
        "cameraDigitalInputChanged",
        "alarmHubMotion",
        "alarmHubEntryOpened",
        "alarmHubEntryClosed",
        "alarmHubSmoke",
        "alarmHubGlassBreak",
        "alarmHubButtonPress",
        "alarmHubTamper",
        "alarmHubDeviceTamper",
        "alarmHubRelaySwitched",
        "alarmHubBatteryLow",
        "alarmHubBatteryConnected",
        "nfcCardScanned",
        "fingerprintIdentified",
    ] {
        let event_type: ProtectEventType = serde_json::from_value(json!(name)).unwrap();
        assert_ne!(event_type, ProtectEventType::Unknown, "{name}");
    }
}

#[test]
fn test_every_spec_smart_detect_type_is_known() {
    for name in [
        "person",
        "vehicle",
        "package",
        "licensePlate",
        "face",
        "animal",
        "alrmSmoke",
        "alrmCmonx",
        "alrmSiren",
        "alrmBabyCry",
        "alrmSpeak",
        "alrmBark",
        "alrmBurglar",
        "alrmCarHorn",
        "alrmGlassBreak",
    ] {
        let detect_type: SmartDetectType = serde_json::from_value(json!(name)).unwrap();
        assert_ne!(detect_type, SmartDetectType::Unknown, "{name}");
    }
}

#[test]
fn test_model_keys_parse_from_objects_and_subscription_keys() {
    for name in [
        "nvr",
        "camera",
        "chime",
        "light",
        "viewer",
        "speaker",
        "bridge",
        "sensor",
        "siren",
        "fob",
        "relay",
        "aiProcessor",
        "aiPort",
        "linkStation",
        "event",
        "externalArmProfile",
    ] {
        let key: ModelKey = serde_json::from_value(json!(name)).unwrap();
        assert_eq!(key.subscription_key(), Some(name));
    }
    // Objects spell these three in lower case.
    for (name, expected) in [
        ("aiprocessor", ModelKey::AiProcessor),
        ("aiport", ModelKey::AiPort),
        ("linkstation", ModelKey::LinkStation),
    ] {
        let key: ModelKey = serde_json::from_value(json!(name)).unwrap();
        assert_eq!(key, expected);
    }
    assert_eq!(ModelKey::Unknown.subscription_key(), None);
}

fn metadata(value: &serde_json::Value) -> EventMetadata {
    let event: ProtectEvent = serde_json::from_value(json!({
        "id": "e1", "modelKey": "event", "type": "sensorAlarm", "start": 1, "end": null,
        "device": "d1", "metadata": value,
    }))
    .unwrap();
    event.metadata.unwrap()
}

#[test]
fn test_sensor_event_metadata() {
    let extreme = metadata(&json!({
        "sensorType": { "text": "pm2p5" },
        "sensorValue": { "text": 22.5 },
        "status": { "text": "high" },
    }));
    assert_eq!(extreme.sensor_type, Some(EventSensorType::Pm2p5));
    assert_eq!(extreme.sensor_value, Some(22.5));
    assert_eq!(extreme.status, Some(EventStatus::High));

    let battery = metadata(&json!({ "sensorBatteryPercentage": { "number": 7 } }));
    assert_eq!(battery.sensor_battery_percentage, Some(7.0));

    let mount = metadata(&json!({ "sensorMountType": { "text": "garage" } }));
    assert_eq!(mount.sensor_mount_type, Some(EventMountType::Garage));

    let test = metadata(&json!({ "source": "remote" }));
    assert_eq!(test.source, Some(SmokeTestSource::Remote));
}

#[test]
fn test_input_alarm_hub_and_credential_metadata() {
    let input = metadata(&json!({
        "inputState": { "text": "circuitOpen" },
        "inputToken": { "text": "AlarmIn_0" },
        "inputChannel": { "text": "0" },
    }));
    assert_eq!(input.input_state, Some(EventInputState::CircuitOpen));
    assert_eq!(input.input_token.as_deref(), Some("AlarmIn_0"));
    assert_eq!(input.input_channel.as_deref(), Some("0"));

    let hub = metadata(&json!({
        "pin": { "text": "0" },
        "status": { "text": "alarm" },
        "button": { "text": "panic" },
        "alarmType": { "text": "CO" },
        "deviceId": { "text": "hub1" },
        "deviceName": { "text": "Front Door Sensor" },
        "userName": "Sam",
    }));
    assert_eq!(hub.pin.as_deref(), Some("0"));
    assert_eq!(hub.status, Some(EventStatus::Other("alarm".to_owned())));
    assert_eq!(hub.button, Some(rustifi::protect::models::FobButton::Panic));
    assert_eq!(hub.alarm_type, Some(EventAlarmType::Co));
    assert_eq!(hub.device_id.as_deref(), Some("hub1"));
    assert_eq!(hub.device_name.as_deref(), Some("Front Door Sensor"));
    assert_eq!(hub.user_name.as_deref(), Some("Sam"));

    let nfc = metadata(&json!({ "nfc": { "ulpId": "user1" } }));
    assert_eq!(nfc.nfc.unwrap().ulp_id.as_deref(), Some("user1"));
    let unrecognized = metadata(&json!({ "fingerprint": { "ulpId": null } }));
    assert_eq!(unrecognized.fingerprint.unwrap().ulp_id, None);
}

#[test]
fn test_unexpected_metadata_does_not_hide_the_event() {
    let metadata = metadata(&json!({
        "alarmType": { "text": "meteor" },
        "sensorValue": { "text": "not a number" },
        "pin": { "future": true },
        "button": null,
        "nfc": 42,
        "fingerprint": { "ulpId": 42 },
        "newField": [1],
    }));
    assert_eq!(metadata.alarm_type, Some(EventAlarmType::Unknown));
    assert_eq!(metadata.sensor_value, None);
    assert_eq!(metadata.pin, None);
    assert_eq!(metadata.button, None);
    assert_eq!(metadata.nfc, None);
    assert_eq!(metadata.fingerprint, None);

    let event: ProtectEvent = serde_json::from_value(json!({
        "id": "e1", "modelKey": "event", "type": "sensorAlarm", "start": 1, "end": null,
        "device": "d1", "metadata": "not an object",
    }))
    .unwrap();
    assert_eq!(event.metadata, None);
}

#[test]
fn test_model_update_with_unknown_model_is_a_device_update() {
    let message: WsMessage<ModelUpdate> = serde_json::from_value(json!({
        "type": "add",
        "item": { "id": "x1", "modelKey": "teleporter", "name": "Pad" },
    }))
    .unwrap();
    assert_eq!(message.item.model_key(), ModelKey::Unknown);
    match message.item {
        ModelUpdate::Device(update) => {
            assert_eq!(update.id, "x1");
            assert_eq!(update.fields["name"], "Pad");
        }
        other => panic!("expected a device update, got {other:?}"),
    }
}
