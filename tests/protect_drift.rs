#![cfg(feature = "protect")]

use rustifi::protect::models::{
    camera::OsdOverlayLocation, nvr::NvrArmStatus, sensor::SensorScheduleMode, CameraPatch,
    ChimePatch, LcdMessage, LedSettings, LightPatch, OsdSettings, RingSetting, RtspsStreams,
    SensorPatch, SensorSettings, TimestampMillis, ViewerPatch,
};
use rustifi::ProtectClient;
use serde_json::{json, Value};
use wiremock::matchers::{body_json, method, path};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

async fn mock_patch(resource: &str, body: Value, response: Value) -> (MockServer, ProtectClient) {
    let server = MockServer::start().await;
    Mock::given(method("PATCH"))
        .and(path(format!(
            "/proxy/protect/integration/v1/{resource}/a%2Fb"
        )))
        .and(|request: &Request| request.url.query().is_none())
        .and(body_json(body))
        .respond_with(ResponseTemplate::new(200).set_body_json(response))
        .expect(1)
        .mount(&server)
        .await;
    let client = ProtectClient::new(server.uri(), "test-key").unwrap();
    (server, client)
}

#[tokio::test]
async fn camera_overlay_leds_and_indefinite_image() {
    let (_server, client) = mock_patch(
        "cameras",
        json!({
            "osdSettings":{"overlayLocation":"bottomMiddle"},
            "ledSettings":{"welcomeLed":true,"floodLed":false},
            "lcdMessage":{"type":"IMAGE","text":"logo.png","resetAt":null}
        }),
        json!({
            "id":"a/b","modelKey":"camera","state":"CONNECTED","name":null,
            "type":"Doorbell","guid":"camera-guid","mac":"24A43C3DFEB9",
            "isMicEnabled":true,"micVolume":0,"activePatrolSlot":null,
            "osdSettings":{"overlayLocation":"bottomMiddle","isNameEnabled":true,
                "isLogoEnabled":false,"isDateEnabled":true,"isDebugEnabled":false},
            "ledSettings":{"isEnabled":true,"welcomeLed":true,"floodLed":false},
            "lcdMessage":{"type":"IMAGE","text":"logo.png","resetAt":null},
            "videoMode":"antiFlicker","hdrType":"auto","hasPackageCamera":true,
            "smartDetectSettings":{"audioTypes":["alrmCmonx"],"objectTypes":["licensePlate"]},
            "featureFlags":{"supportFullHdSnapshot":true,"hasHdr":true,"hasMic":true,
                "hasLedStatus":true,"hasSpeaker":true,"videoModes":["homekit","antiFlicker"],
                "smartDetectTypes":["licensePlate"],"smartDetectAudioTypes":["alrmCmonx"]}
        }),
    )
    .await;
    let patch = CameraPatch {
        osd_settings: Some(OsdSettings {
            overlay_location: Some(OsdOverlayLocation::BottomMiddle),
            ..Default::default()
        }),
        led_settings: Some(LedSettings {
            welcome_led: Some(true),
            flood_led: Some(false),
            ..Default::default()
        }),
        lcd_message: Some(LcdMessage {
            keep_until_changed: true,
            ..LcdMessage::image("logo.png")
        }),
        ..Default::default()
    };
    let camera = client.patch_camera("a/b", patch).await.unwrap();
    assert!(camera.name.is_empty());
    assert_eq!(camera.guid.as_deref(), Some("camera-guid"));
    assert_eq!(camera.has_package_camera, Some(true));
    assert!(camera.lcd_message.unwrap().keep_until_changed);
    assert_eq!(camera.led_settings.unwrap().flood_led, Some(false));
    assert_eq!(
        camera.osd_settings.unwrap().overlay_location,
        Some(OsdOverlayLocation::BottomMiddle)
    );
    assert_eq!(
        camera.feature_flags.unwrap().support_full_hd_snapshot,
        Some(true)
    );
}

#[test]
fn lcd_message_presets_and_timed_custom_text() {
    assert_eq!(
        json!(LcdMessage::do_not_disturb()),
        json!({"type":"DO_NOT_DISTURB"})
    );
    assert_eq!(
        json!(LcdMessage::leave_package_at_door()),
        json!({"type":"LEAVE_PACKAGE_AT_DOOR"})
    );
    let message = LcdMessage {
        reset_at: Some(123),
        ..LcdMessage::custom("Hello")
    };
    assert_eq!(
        json!(message),
        json!({"type":"CUSTOM_MESSAGE","text":"Hello","resetAt":123})
    );
}

#[test]
fn stream_debug_hides_credentials_and_paths() {
    let streams = RtspsStreams {
        high: Some("rtsps://admin:password@console:7441/private-stream".into()),
        low: Some("rtsps://console/secret".into()),
        ..Default::default()
    };
    let debug = format!("{streams:?}");
    for secret in ["password", "console", "private-stream", "secret"] {
        assert!(!debug.contains(secret));
    }
}

#[tokio::test]
async fn light_force_override_is_distinct_from_current_state() {
    let (_server, client) = mock_patch(
        "lights",
        json!({"isLightForceEnabled":false}),
        json!({
            "id":"a/b","modelKey":"light","state":"CONNECTED","name":null,
            "type":"Floodlight","guid":null,"mac":"24A43C3DFEB9","camera":"cam",
            "lightModeSettings":{"mode":"motion","enableAt":"dark"},
            "lightDeviceSettings":{"ledLevel":4},"isDark":true,"isLightOn":true,
            "isLightForceEnabled":false,"lastMotion":1_445_408_038_748_i64,"isPirMotionDetected":true
        }),
    )
    .await;
    let patch = LightPatch {
        is_light_force_enabled: Some(false),
        ..Default::default()
    };
    let light = client.patch_light("a/b", patch).await.unwrap();
    assert!(light.name.is_empty());
    assert_eq!(light.camera_id.as_deref(), Some("cam"));
    assert_eq!(light.is_dark, Some(true));
    assert_eq!(light.is_light_on, Some(true));
    assert_eq!(light.is_light_force_enabled, Some(false));
    assert_eq!(light.last_motion, Some(TimestampMillis(1_445_408_038_748)));
}

#[test]
fn incomplete_lcd_messages_are_rejected() {
    assert!(serde_json::to_value(LcdMessage::default()).is_err());
    let no_text = LcdMessage {
        text: None,
        ..LcdMessage::custom("Hello")
    };
    assert!(serde_json::to_value(no_text).is_err());
}

#[tokio::test]
async fn chime_ringtone_is_selected_by_id() {
    let settings = json!([{"cameraId":"cam","ringtoneId":"tone","repeatTimes":2,"volume":70}]);
    let (_server, client) = mock_patch(
        "chimes",
        json!({"ringSettings":settings}),
        json!({
            "id":"a/b","modelKey":"chime","state":"CONNECTED","name":null,
            "type":"Chime","guid":null,"mac":"24A43C3DFEB9",
            "cameraIds":["cam"],"ringSettings":settings
        }),
    )
    .await;
    let patch = ChimePatch {
        ring_settings: Some(vec![RingSetting::new("cam", "tone", 2, 70)]),
        ..Default::default()
    };
    let chime = client.patch_chime("a/b", patch).await.unwrap();
    assert!(chime.name.is_empty());
    assert_eq!(chime.type_field.as_deref(), Some("Chime"));
    assert_eq!(
        chime.ring_settings.unwrap()[0].ringtone_id.as_deref(),
        Some("tone")
    );
}

#[tokio::test]
async fn viewer_can_clear_or_replace_a_liveview() {
    let (_server, client) = mock_patch(
        "viewers",
        json!({"liveview":null}),
        json!({
            "id":"a/b","modelKey":"viewer","state":"CONNECTED","name":null,
            "type":null,"guid":"viewer-guid","mac":"24A43C3DFEB9","liveview":null,"streamLimit":16
        }),
    )
    .await;
    let patch = ViewerPatch {
        clear_liveview: true,
        ..Default::default()
    };
    let viewer = client.patch_viewer("a/b", patch).await.unwrap();
    assert!(viewer.name.is_empty());
    assert_eq!(viewer.stream_limit, Some(16));
    assert_eq!(viewer.liveview, None);
    assert_eq!(json!(ViewerPatch::default()), json!({}));
    let assign = ViewerPatch {
        liveview: Some("view".into()),
        ..Default::default()
    };
    assert_eq!(json!(assign), json!({"liveview":"view"}));
}

#[tokio::test]
async fn sensor_alarm_schedule_thresholds_and_wireless_state() {
    let (_server, client) = mock_patch(
        "sensors",
        json!({
            "scheduleMode":"when_armed","armProfileIds":null,"hasCustomSensitivityWhenArmed":true,
            "glassBreakSettings":{"isEnabled":true,"sensitivityWhenArmed":80.5},
            "temperatureSettings":{"lowThreshold":null,"highThreshold":26.5},
            "lightSettings":{"highThreshold":null}
        }),
        json!({
            "id":"a/b","modelKey":"sensor","state":"CONNECTED","name":null,
            "type":"Sensor","guid":null,"mac":"24A43C3DFEB9","mountType":"leak",
            "batteryStatus":{"percentage":null,"isLow":false},
            "featureFlags":{"temperature":{"channelCount":2},"waterLeak":{"channelCount":1}},
            "stats":{"temperature":{"value":null,"status":"unknown"}},
            "lightSettings":{"highThreshold":null},"humiditySettings":{},
            "temperatureSettings":{"margin":0.1,"lowThreshold":null,"highThreshold":26.5},
            "isOpened":null,"openStatusChangedAt":null,"isMotionDetected":true,
            "motionDetectedAt":123,"motionSettings":{"sensitivity":30},
            "glassBreakSettings":{"isEnabled":true,"sensitivityWhenArmed":80.5},
            "scheduleMode":"when_armed","armProfileIds":null,"hasCustomSensitivityWhenArmed":true,
            "alarmTriggeredAt":456,"alarmSettings":{"isEnabled":true},
            "leakDetectedAt":null,"externalLeakDetectedAt":789,
            "leakSettings":{"isInternalEnabled":false,"isExternalEnabled":true},
            "tamperingDetectedAt":987,"isMountedIncorrectly":false,
            "wirelessConnectionState":{"bridge":"bridge-id","signalState":{"signalQuality":85,"signalStrength":-45},
                "batteryStatus":{"percentage":84.5,"isLow":false}}
        }),
    ).await;
    let patch = SensorPatch {
        schedule_mode: Some(SensorScheduleMode::WhenArmed),
        arm_profile_ids: Some(None),
        has_custom_sensitivity_when_armed: Some(true),
        glass_break_settings: Some(SensorSettings {
            is_enabled: Some(true),
            sensitivity_when_armed: Some(80.5),
            ..Default::default()
        }),
        temperature_settings: Some(SensorSettings {
            margin: Some(0.1),
            clear_low_threshold: true,
            high_threshold: Some(26.5),
            ..Default::default()
        }),
        light_settings: Some(SensorSettings {
            clear_high_threshold: true,
            ..Default::default()
        }),
        ..Default::default()
    };
    let sensor = client.patch_sensor("a/b", patch).await.unwrap();
    assert!(sensor.name.is_empty());
    assert_eq!(
        sensor
            .feature_flags
            .unwrap()
            .temperature
            .unwrap()
            .channel_count,
        2
    );
    assert_eq!(sensor.schedule_mode, Some(SensorScheduleMode::WhenArmed));
    assert_eq!(sensor.temperature_settings.unwrap().margin, Some(0.1));
    assert_eq!(
        sensor.glass_break_settings.unwrap().sensitivity_when_armed,
        Some(80.5)
    );
    assert_eq!(sensor.external_leak_detected_at, Some(TimestampMillis(789)));
    assert_eq!(
        sensor.leak_settings.unwrap().is_external_enabled,
        Some(true)
    );
    assert_eq!(sensor.tampering_detected_at, Some(TimestampMillis(987)));
    let wireless = sensor.wireless_connection_state.unwrap();
    assert_eq!(wireless.bridge.as_deref(), Some("bridge-id"));
    assert_eq!(wireless.battery_status.unwrap().percentage, Some(84.5));
    assert_eq!(json!(SensorPatch::default()), json!({}));
    let selected = SensorPatch {
        arm_profile_ids: Some(Some(vec!["home".into()])),
        ..Default::default()
    };
    assert_eq!(json!(selected), json!({"armProfileIds":["home"]}));
}

#[tokio::test]
async fn nvr_doorbell_assets_and_future_arm_status() {
    let server = MockServer::start().await;
    let response = json!({
        "id":"nvr","modelKey":"nvr","name":null,"guid":null,"type":"UNVR-PRO","mac":"24A43C3DFEB9",
        "featureFlags":{"useExternalAlarmManager":false},
        "doorbellSettings":{"defaultMessageText":"WELCOME","defaultMessageResetTimeoutMs":60000,
            "customMessages":["Hi"],"customImages":[{"preview":"logo.png.gif","sprite":"logo.png"}]},
        "armMode":{"status":"future","armProfileId":"home","armedAt":123,"willBeArmedAt":null,
            "breachDetectedAt":456,"breachEventCount":2,"breachTriggerEventId":"trigger","breachEventId":"event"}
    });
    Mock::given(method("GET"))
        .and(path("/proxy/protect/integration/v1/nvrs"))
        .and(|request: &Request| request.url.query().is_none())
        .respond_with(ResponseTemplate::new(200).set_body_json(response))
        .expect(1)
        .mount(&server)
        .await;
    let client = ProtectClient::new(server.uri(), "test-key").unwrap();
    let nvr = client.nvr().await.unwrap();
    assert!(nvr.name.is_empty());
    assert_eq!(nvr.type_field.as_deref(), Some("UNVR-PRO"));
    assert!(!nvr.feature_flags.unwrap().use_external_alarm_manager);
    let doorbell = nvr.doorbell_settings.unwrap();
    assert_eq!(doorbell.default_message_reset_timeout_ms, Some(60_000));
    assert_eq!(doorbell.custom_images.unwrap()[0].sprite, "logo.png");
    let arm = nvr.arm_mode.unwrap();
    assert_eq!(arm.status, NvrArmStatus::Unknown);
    assert_eq!(arm.armed_at, Some(TimestampMillis(123)));
    assert_eq!(arm.breach_event_count, 2);
    assert_eq!(arm.breach_trigger_event_id.as_deref(), Some("trigger"));
}

#[test]
fn unknown_modes_are_readable_but_cannot_be_sent() {
    let schedule: SensorScheduleMode = serde_json::from_value(json!("scheduled")).unwrap();
    let location: OsdOverlayLocation = serde_json::from_value(json!("center")).unwrap();
    assert_eq!(schedule, SensorScheduleMode::Unknown);
    assert_eq!(location, OsdOverlayLocation::Unknown);
    assert!(serde_json::to_value(schedule).is_err());
    assert!(serde_json::to_value(location).is_err());
}
