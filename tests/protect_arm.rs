#![cfg(feature = "protect")]

use rustifi::protect::models::arm_profile::{
    ArmActivationDelay, ArmProfilePatch, ArmProfileRequest, ArmSchedule,
};
use rustifi::protect::models::external_arm_profile::{
    ExternalArmDay, ExternalArmInterval, ExternalArmPin, ExternalArmProfilePatch,
    ExternalArmProfileRequest, ExternalArmSchedule, ExternalArmState, ExternalArmTime,
};
use rustifi::protect::models::TimestampMillis;
use rustifi::protect::ProtectClient;
use rustifi::Error;
use serde_json::{json, Value};
use wiremock::matchers::{body_json, header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const BASE: &str = "/proxy/protect/integration/v1";

fn client_for(server: &MockServer) -> ProtectClient {
    ProtectClient::new(server.uri(), "test-api-key").unwrap()
}

/// Expect one request; with `body` set, the JSON body must match exactly,
/// otherwise the request must have no body.
async fn mount(
    server: &MockServer,
    verb: &str,
    route: &str,
    body: Option<Value>,
    response: ResponseTemplate,
) {
    let mock = Mock::given(method(verb))
        .and(path(format!("{BASE}/{route}")))
        .and(header("X-API-Key", "test-api-key"));
    let mock = match body {
        Some(body) => mock.and(body_json(body)),
        None => mock.and(|request: &wiremock::Request| request.body.is_empty()),
    };
    mock.respond_with(response).expect(1).mount(server).await;
}

fn ok(body: Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(body)
}

fn local_profile() -> Value {
    json!({
        "id": "66d025b301ebc903e80003ea",
        "name": "Night",
        "automations": ["672094f900e26303e800062a"],
        "creator": "user1",
        "schedules": [{ "start": "0 22 * * *", "end": "0 6 * * *" }],
        "recordEverything": true,
        "activationDelay": 60000,
        "createdAt": 1_724_917_171_000_i64,
        "updatedAt": 1_724_917_172_000_i64
    })
}

fn external_profile(state: &str) -> Value {
    json!({
        "id": "ext-1",
        "title": "Away",
        "alarm_ids": ["alarm1"],
        "created_at": "2026-01-01T00:00:00Z",
        "state": state
    })
}

#[tokio::test]
async fn list_arm_profiles_parses_all_fields() {
    let server = MockServer::start().await;
    let mut other = local_profile();
    other["creator"] = Value::Null;
    other["activationDelay"] = json!(120_000);
    mount(
        &server,
        "GET",
        "arm-profiles",
        None,
        ok(json!([local_profile(), other])),
    )
    .await;

    let profiles = client_for(&server).arm_profiles().await.unwrap();
    assert_eq!(profiles.len(), 2);
    let first = &profiles[0];
    assert_eq!(first.id, "66d025b301ebc903e80003ea");
    assert_eq!(first.name, "Night");
    assert_eq!(first.automations, ["672094f900e26303e800062a"]);
    assert_eq!(first.creator.as_deref(), Some("user1"));
    assert_eq!(
        first.schedules,
        [ArmSchedule::new("0 22 * * *", "0 6 * * *")]
    );
    assert!(first.record_everything);
    assert_eq!(first.activation_delay, ArmActivationDelay::OneMinute);
    assert_eq!(first.created_at, Some(TimestampMillis(1_724_917_171_000)));
    assert_eq!(first.updated_at, Some(TimestampMillis(1_724_917_172_000)));

    assert_eq!(profiles[1].creator, None);
    assert_eq!(profiles[1].activation_delay, ArmActivationDelay::Unknown);
}

#[tokio::test]
async fn create_arm_profile_sends_every_required_field() {
    let server = MockServer::start().await;
    mount(
        &server,
        "POST",
        "arm-profiles",
        Some(json!({
            "name": "Night",
            "automations": [],
            "schedules": [{ "start": "0 22 * * *", "end": "0 6 * * *" }],
            "recordEverything": false,
            "activationDelay": 0
        })),
        ResponseTemplate::new(201).set_body_json(local_profile()),
    )
    .await;

    let request = ArmProfileRequest::new(
        "Night",
        vec![],
        vec![ArmSchedule::new("0 22 * * *", "0 6 * * *")],
        false,
        ArmActivationDelay::None,
    );
    let profile = client_for(&server)
        .create_arm_profile(request)
        .await
        .unwrap();
    assert_eq!(profile.name, "Night");
}

#[tokio::test]
async fn patch_arm_profile_sends_only_set_fields() {
    let server = MockServer::start().await;
    mount(
        &server,
        "PATCH",
        "arm-profiles/p%2F1",
        Some(json!({ "activationDelay": 600_000, "schedules": [] })),
        ok(local_profile()),
    )
    .await;

    let patch = ArmProfilePatch {
        activation_delay: Some(ArmActivationDelay::TenMinutes),
        schedules: Some(vec![]),
        ..Default::default()
    };
    client_for(&server)
        .patch_arm_profile("p/1", patch)
        .await
        .unwrap();
}

#[test]
fn activation_delay_round_trips_and_unknown_is_not_sent() {
    for (delay, millis) in [
        (ArmActivationDelay::None, 0),
        (ArmActivationDelay::OneMinute, 60_000),
        (ArmActivationDelay::FiveMinutes, 300_000),
        (ArmActivationDelay::TenMinutes, 600_000),
    ] {
        assert_eq!(serde_json::to_value(delay).unwrap(), json!(millis));
        assert_eq!(
            serde_json::from_value::<ArmActivationDelay>(json!(millis)).unwrap(),
            delay
        );
    }
    assert!(serde_json::to_value(ArmActivationDelay::Unknown).is_err());
}

#[tokio::test]
async fn local_empty_body_endpoints() {
    let server = MockServer::start().await;
    let empty = || ResponseTemplate::new(204);
    mount(&server, "DELETE", "arm-profiles/p1", None, empty()).await;
    mount(
        &server,
        "PATCH",
        "arm-profiles/settings",
        Some(json!({ "armProfileId": "p1" })),
        empty(),
    )
    .await;
    mount(&server, "POST", "arm-profiles/enable", None, empty()).await;
    mount(&server, "POST", "arm-profiles/disable", None, empty()).await;

    let client = client_for(&server);
    client.set_current_arm_profile("p1").await.unwrap();
    client.enable_arm_alarm().await.unwrap();
    client.disable_arm_alarm().await.unwrap();
    client.delete_arm_profile("p1").await.unwrap();
}

#[tokio::test]
async fn alarm_webhook_encodes_the_id_and_reports_errors() {
    let server = MockServer::start().await;
    mount(
        &server,
        "POST",
        "alarm-manager/webhook/front%20door",
        None,
        ResponseTemplate::new(204),
    )
    .await;
    mount(
        &server,
        "POST",
        "alarm-manager/webhook/bad",
        None,
        ResponseTemplate::new(400)
            .set_body_json(json!({ "error": "'id' is required", "name": "BAD_REQUEST" })),
    )
    .await;

    let client = client_for(&server);
    client.trigger_alarm_webhook("front door").await.unwrap();
    let err = client.trigger_alarm_webhook("bad").await.unwrap_err();
    assert!(
        matches!(&err, Error::Api { status: 400, body } if body.contains("BAD_REQUEST")),
        "{err:?}"
    );
}

#[tokio::test]
async fn list_external_arm_profiles_parses_all_fields() {
    let server = MockServer::start().await;
    let mut full = external_profile("breached");
    full.as_object_mut().unwrap().extend(
        json!({
            "state_set_at": "2026-01-02T00:00:00Z",
            "state_promotion_due_at": "2026-01-02T00:01:00Z",
            "schedule": {
                "sun": { "type": "all_day" },
                "mon": { "type": "intervals", "entries": [
                    { "start": { "hour": 8, "minute": 30 }, "end": { "hour": 23, "minute": 59 } }
                ] },
                "tue": { "type": "lunar_phase", "phase": "full" }
            },
            "updated_at": "2026-01-03T00:00:00Z",
            "created_by": "user1",
            "updated_by": "user2",
            "active_breach_id": 7,
            "has_pin": true,
            "arms_without_pin": false,
            "skips_pin_lockout": true,
            "activation_delay": 30,
            "deactivation_delay": 3600,
            "some_future_field": {}
        })
        .as_object()
        .unwrap()
        .clone(),
    );
    mount(
        &server,
        "GET",
        "external/arm-profiles",
        None,
        ok(json!([full, external_profile("hibernating")])),
    )
    .await;

    let profiles = client_for(&server).external_arm_profiles().await.unwrap();
    let first = &profiles[0];
    assert_eq!(first.state, ExternalArmState::Breached);
    assert_eq!(first.alarm_ids, ["alarm1"]);
    assert_eq!(first.created_at, "2026-01-01T00:00:00Z");
    assert_eq!(first.state_set_at.as_deref(), Some("2026-01-02T00:00:00Z"));
    assert_eq!(
        first.state_promotion_due_at.as_deref(),
        Some("2026-01-02T00:01:00Z")
    );
    assert_eq!(first.updated_at.as_deref(), Some("2026-01-03T00:00:00Z"));
    assert_eq!(first.created_by.as_deref(), Some("user1"));
    assert_eq!(first.updated_by.as_deref(), Some("user2"));
    assert_eq!(first.active_breach_id, Some(7));
    assert_eq!(first.has_pin, Some(true));
    assert_eq!(first.arms_without_pin, Some(false));
    assert_eq!(first.skips_pin_lockout, Some(true));
    assert_eq!(first.activation_delay, Some(30));
    assert_eq!(first.deactivation_delay, Some(3600));
    let schedule = first.schedule.as_ref().unwrap();
    assert_eq!(schedule.sun, Some(ExternalArmDay::AllDay));
    assert_eq!(
        schedule.mon,
        Some(ExternalArmDay::Intervals {
            entries: vec![ExternalArmInterval::new(
                ExternalArmTime::new(8, 30),
                ExternalArmTime::new(23, 59)
            )]
        })
    );
    assert_eq!(schedule.tue, Some(ExternalArmDay::Unknown));
    assert_eq!(schedule.wed, None);

    assert_eq!(profiles[1].state, ExternalArmState::Unknown);
    assert_eq!(profiles[1].schedule, None);
}

#[tokio::test]
async fn create_external_arm_profile_body() {
    let server = MockServer::start().await;
    mount(
        &server,
        "POST",
        "external/arm-profiles",
        Some(json!({
            "title": "Away",
            "activation_delay": 30,
            "deactivation_delay": 0,
            "schedule": {
                "fri": { "type": "intervals", "entries": [
                    { "start": { "hour": 18, "minute": 0 }, "end": { "hour": 24, "minute": 0 } }
                ] },
                "sat": { "type": "all_day" }
            },
            "alarm_ids": ["alarm1"],
            "pin_codes": [{ "title": "Family", "code": "1234" }]
        })),
        ResponseTemplate::new(201).set_body_json(external_profile("disarmed")),
    )
    .await;

    let request = ExternalArmProfileRequest::new("Away")
        .activation_delay(30)
        .deactivation_delay(0)
        .schedule(ExternalArmSchedule {
            fri: Some(ExternalArmDay::Intervals {
                entries: vec![ExternalArmInterval::new(
                    ExternalArmTime::new(18, 0),
                    ExternalArmTime::END_OF_DAY,
                )],
            }),
            sat: Some(ExternalArmDay::AllDay),
            ..Default::default()
        })
        .alarm_ids(vec!["alarm1".to_string()])
        .pin_code("999999")
        .pin_codes(vec![ExternalArmPin::new("Family", "1234")]);
    let profile = client_for(&server)
        .create_external_arm_profile(request)
        .await
        .unwrap();
    assert_eq!(profile.state, ExternalArmState::Disarmed);
}

#[test]
fn external_request_optional_fields_and_single_pin() {
    let request = ExternalArmProfileRequest::new("Away");
    assert_eq!(
        serde_json::to_value(&request).unwrap(),
        json!({ "title": "Away" })
    );
    let request = request
        .pin_codes(vec![ExternalArmPin::new("Family", "1234")])
        .pin_code("999999");
    assert_eq!(
        serde_json::to_value(&request).unwrap(),
        json!({ "title": "Away", "pin_code": "999999" })
    );
}

#[tokio::test]
async fn patch_external_arm_profile_distinguishes_null_from_omitted() {
    let server = MockServer::start().await;
    mount(
        &server,
        "PATCH",
        "external/arm-profiles/ext-1",
        Some(json!({
            "activation_delay": null,
            "deactivation_delay": 15,
            "schedule": null,
            "alarm_ids": null,
            "pin_codes": null
        })),
        ok(external_profile("armed")),
    )
    .await;

    let patch = ExternalArmProfilePatch {
        activation_delay: Some(None),
        deactivation_delay: Some(Some(15)),
        schedule: Some(None),
        alarm_ids: Some(None),
        pin_codes: Some(None),
        ..Default::default()
    };
    client_for(&server)
        .patch_external_arm_profile("ext-1", patch)
        .await
        .unwrap();

    let patch = ExternalArmProfilePatch {
        title: Some("Home".to_string()),
        pin_code: Some(None),
        ..Default::default()
    };
    assert_eq!(
        serde_json::to_value(&patch).unwrap(),
        json!({ "title": "Home", "pin_code": null })
    );
}

#[tokio::test]
async fn external_get_delete_arm_disarm() {
    let server = MockServer::start().await;
    let route = "external/arm-profiles/ext-1";
    mount(&server, "GET", route, None, ok(external_profile("armed"))).await;
    mount(&server, "DELETE", route, None, ResponseTemplate::new(204)).await;
    mount(
        &server,
        "POST",
        &format!("{route}/actions/arm"),
        None,
        ok(external_profile("arming")),
    )
    .await;
    mount(
        &server,
        "POST",
        &format!("{route}/actions/disarm"),
        None,
        ok(external_profile("disarmed")),
    )
    .await;

    let client = client_for(&server);
    let profile = client.external_arm_profile("ext-1").await.unwrap();
    assert_eq!(profile.state, ExternalArmState::Armed);
    let profile = client.arm_external_arm_profile("ext-1").await.unwrap();
    assert_eq!(profile.state, ExternalArmState::Arming);
    let profile = client.disarm_external_arm_profile("ext-1").await.unwrap();
    assert_eq!(profile.state, ExternalArmState::Disarmed);
    client.delete_external_arm_profile("ext-1").await.unwrap();
}

#[test]
fn debug_output_redacts_pins() {
    let single = ExternalArmProfileRequest::new("Away").pin_code("987654");
    let many = ExternalArmProfileRequest::new("Away")
        .pin_codes(vec![ExternalArmPin::new("Family", "4321")]);
    let patch = ExternalArmProfilePatch {
        pin_code: Some(Some("987654".into())),
        pin_codes: Some(Some(vec![ExternalArmPin::new("Family", "4321")])),
        ..Default::default()
    };
    for debug in [
        format!("{single:?}"),
        format!("{many:?}"),
        format!("{patch:?}"),
    ] {
        assert!(debug.contains("<redacted>"), "{debug}");
        assert!(
            !debug.contains("987654") && !debug.contains("4321"),
            "{debug}"
        );
    }
}
