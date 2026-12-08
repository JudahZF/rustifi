#![cfg(feature = "protect")]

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
    assert!(msg.item.smart_detect_types.is_empty());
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
    assert!(message.item.smart_detect_types.is_empty());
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
