#![cfg(feature = "unifi")]

//! Switching endpoints and models, against the Network spec (v11.1.65).

use rustifi::api::switching::{
    GetLag, GetLags, GetMcLagDomain, GetMcLagDomains, GetSwitchStack, GetSwitchStacks,
};
use rustifi::api::Endpoint;
use rustifi::models::switching::{
    Lag, LagKind, LagMember, McLag, McLagDomain, McLagPeer, McLagPeerRole, SwitchStack,
    SwitchStackLag, SwitchStackLagMember, SwitchStackUnit, SwitchStackUnitRole,
};
use rustifi::models::{EntityMetadata, MacAddress, Origin};
use rustifi::UnifiClient;
use serde_json::{json, Value};
use wiremock::matchers::{body_bytes, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

const BASE: &str = "/proxy/network/integration/v1/sites/site/switching";
const USER_DEFINED: EntityMetadata = EntityMetadata {
    origin: Origin::UserDefined,
};

/// Serve `response` for a bodyless GET with exactly these query parameters.
async fn get<E: Endpoint>(
    endpoint: &E,
    route: &str,
    query: &[(&str, &str)],
    response: Value,
) -> E::Response {
    let server = MockServer::start().await;
    let mut mock = Mock::given(method("GET"))
        .and(path(format!("{BASE}/{route}")))
        .and(body_bytes(Vec::<u8>::new()));
    for (name, value) in query {
        mock = mock.and(query_param(*name, *value));
    }
    mock.respond_with(ResponseTemplate::new(200).set_body_json(response))
        .expect(1)
        .mount(&server)
        .await;

    let client = UnifiClient::with_api_key(server.uri(), "key").unwrap();
    let parsed = client.execute(endpoint).await.unwrap();

    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests[0].url.query_pairs().count(), query.len());
    parsed
}

fn page(data: &Value) -> Value {
    json!({ "offset": 5, "limit": 10, "count": 1, "totalCount": 30, "data": data })
}

fn member(device_id: &str, port_idxs: &[i32]) -> LagMember {
    LagMember {
        device_id: device_id.into(),
        port_idxs: port_idxs.to_vec(),
    }
}

fn stack_member() -> SwitchStackLagMember {
    SwitchStackLagMember {
        unit_id: 1,
        unit_mac_address: MacAddress::new("aa:bb:cc:dd:ee:01"),
        port_idxs: vec![3, 4],
    }
}

fn domain_json() -> Value {
    json!({
        "id": "domain",
        "name": "Core",
        "peers": [
            { "deviceId": "a", "linkPortIdxs": [25, 26], "role": "TOP" },
            { "deviceId": "b", "linkPortIdxs": [25], "role": "BOTTOM" },
            { "deviceId": "c", "linkPortIdxs": [1], "role": "MIDDLE" },
        ],
        "lags": [{
            "id": "lag",
            "members": [{ "deviceId": "a", "portIdxs": [1] }, { "deviceId": "b", "portIdxs": [1] }],
            "metadata": { "origin": "USER_DEFINED" },
        }],
        "metadata": { "origin": "USER_DEFINED" },
    })
}

fn domain() -> McLagDomain {
    let peer = |device_id: &str, link_port_idxs: &[i32], role| McLagPeer {
        device_id: device_id.into(),
        link_port_idxs: link_port_idxs.to_vec(),
        role,
    };
    McLagDomain {
        id: "domain".into(),
        name: "Core".into(),
        peers: vec![
            peer("a", &[25, 26], McLagPeerRole::Top),
            peer("b", &[25], McLagPeerRole::Bottom),
            peer("c", &[1], McLagPeerRole::Unknown),
        ],
        lags: vec![McLag {
            id: "lag".into(),
            members: vec![member("a", &[1]), member("b", &[1])],
            metadata: USER_DEFINED,
        }],
        metadata: USER_DEFINED,
    }
}

fn stack_json() -> Value {
    json!({
        "id": "stack",
        "name": "Rack",
        "deviceId": "device",
        "units": [
            { "id": 1, "macAddress": "aa:bb:cc:dd:ee:01", "order": 0, "role": "ACTIVE_CONTROLLER" },
            { "id": 2, "macAddress": "aa:bb:cc:dd:ee:02", "order": 1, "role": "BACKUP_CONTROLLER" },
            { "id": 3, "macAddress": "aa:bb:cc:dd:ee:03", "order": 2, "role": "MEMBER" },
            { "id": 4, "macAddress": "aa:bb:cc:dd:ee:04", "order": 3, "role": "WITNESS" },
            { "id": 5, "macAddress": "aa:bb:cc:dd:ee:05" },
        ],
        "lags": [{
            "id": "lag",
            "members": [{
                "unitId": 1, "unitMacAddress": "aa:bb:cc:dd:ee:01", "portIdxs": [3, 4],
            }],
            "metadata": { "origin": "USER_DEFINED" },
        }],
        "metadata": { "origin": "USER_DEFINED" },
    })
}

fn stack() -> SwitchStack {
    let unit = |id: i32, order, role| SwitchStackUnit {
        id,
        mac_address: MacAddress::new(format!("aa:bb:cc:dd:ee:0{id}")),
        order,
        role,
    };
    SwitchStack {
        id: "stack".into(),
        name: "Rack".into(),
        device_id: Some("device".into()),
        units: vec![
            unit(1, Some(0), Some(SwitchStackUnitRole::ActiveController)),
            unit(2, Some(1), Some(SwitchStackUnitRole::BackupController)),
            unit(3, Some(2), Some(SwitchStackUnitRole::Member)),
            unit(4, Some(3), Some(SwitchStackUnitRole::Unknown)),
            unit(5, None, None),
        ],
        lags: vec![SwitchStackLag {
            id: "lag".into(),
            members: vec![stack_member()],
            metadata: USER_DEFINED,
        }],
        metadata: USER_DEFINED,
    }
}

#[tokio::test]
async fn lists_every_lag_type() {
    let metadata = json!({ "origin": "USER_DEFINED" });
    let response = get(
        &GetLags::new("site").filter("type.in('LOCAL', 'SWITCH_STACK')"),
        "lags",
        &[("filter", "type.in('LOCAL', 'SWITCH_STACK')")],
        page(&json!([
            {
                "type": "LOCAL", "id": "local", "metadata": metadata,
                "members": [{ "deviceId": "a", "portIdxs": [1, 2] }],
            },
            {
                "type": "MULTI_CHASSIS", "id": "mc", "metadata": metadata,
                "mcLagDomainId": "domain",
                "members": [{ "deviceId": "a", "portIdxs": [1] }, { "deviceId": "b", "portIdxs": [1] }],
            },
            {
                "type": "SWITCH_STACK", "id": "stacked", "metadata": metadata,
                "switchStackId": "stack",
                "members": [{
                    "unitId": 1, "unitMacAddress": "aa:bb:cc:dd:ee:01", "portIdxs": [3, 4],
                }],
            },
            {
                "type": "FUTURE", "id": "future", "metadata": { "origin": "FUTURE" },
                "members": [{ "something": "else" }],
            },
        ])),
    )
    .await;

    let lag = |id: &str, kind| Lag {
        id: id.into(),
        kind,
        metadata: USER_DEFINED,
    };
    assert_eq!(
        response.data,
        [
            lag(
                "local",
                LagKind::Local {
                    members: vec![member("a", &[1, 2])],
                }
            ),
            lag(
                "mc",
                LagKind::MultiChassis {
                    mc_lag_domain_id: "domain".into(),
                    members: vec![member("a", &[1]), member("b", &[1])],
                }
            ),
            lag(
                "stacked",
                LagKind::SwitchStack {
                    switch_stack_id: "stack".into(),
                    members: vec![stack_member()],
                }
            ),
            Lag {
                id: "future".into(),
                kind: LagKind::Unknown,
                metadata: EntityMetadata {
                    origin: Origin::Unknown,
                },
            },
        ]
    );
}

#[tokio::test]
async fn gets_one_lag() {
    let lag = get(
        &GetLag::new("site", "lag"),
        "lags/lag",
        &[],
        json!({
            "type": "LOCAL", "id": "lag", "metadata": { "origin": "USER_DEFINED" },
            "members": [{ "deviceId": "a", "portIdxs": [] }],
        }),
    )
    .await;
    assert_eq!(
        lag.kind,
        LagKind::Local {
            members: vec![member("a", &[])]
        }
    );
}

#[test]
fn known_lag_type_without_its_required_fields_is_an_error() {
    let lag = json!({
        "type": "MULTI_CHASSIS", "id": "lag", "metadata": { "origin": "USER_DEFINED" },
        "members": [],
    });
    let error = serde_json::from_value::<Lag>(lag).unwrap_err();
    assert!(error.to_string().contains("mcLagDomainId"), "{error}");
}

#[tokio::test]
async fn lists_mc_lag_domains() {
    let response = get(
        &GetMcLagDomains::new("site")
            .offset(5)
            .limit(10)
            .filter("name.like('Core*')"),
        "mc-lag-domains",
        &[
            ("offset", "5"),
            ("limit", "10"),
            ("filter", "name.like('Core*')"),
        ],
        page(&json!([domain_json()])),
    )
    .await;
    assert_eq!(response.data, [domain()]);
    assert_eq!(
        (response.offset, response.limit, response.count),
        (5, 10, 1)
    );
    assert_eq!(response.total_count, 30);
}

#[tokio::test]
async fn gets_one_mc_lag_domain() {
    let response = get(
        &GetMcLagDomain::new("site", "domain"),
        "mc-lag-domains/domain",
        &[],
        domain_json(),
    )
    .await;
    assert_eq!(response, domain());
}

#[tokio::test]
async fn lists_switch_stacks() {
    let response = get(
        &GetSwitchStacks::with_pagination("site", 5, 10),
        "switch-stacks",
        &[("offset", "5"), ("limit", "10")],
        page(&json!([stack_json()])),
    )
    .await;
    assert_eq!(response.data, [stack()]);
}

#[tokio::test]
async fn gets_one_switch_stack_without_a_device_id() {
    let mut body = stack_json();
    body.as_object_mut().unwrap().remove("deviceId");
    let response = get(
        &GetSwitchStack::new("site", "stack"),
        "switch-stacks/stack",
        &[],
        body,
    )
    .await;
    assert_eq!(
        response,
        SwitchStack {
            device_id: None,
            ..stack()
        }
    );
}

#[test]
fn ids_are_encoded_in_paths() {
    assert_eq!(
        GetLags::new("a/b").build_path(),
        "sites/a%2Fb/switching/lags"
    );
    assert_eq!(
        GetLag::new("s", "a/b").build_path(),
        "sites/s/switching/lags/a%2Fb"
    );
    assert_eq!(
        GetMcLagDomain::new("s", "a?b").build_path(),
        "sites/s/switching/mc-lag-domains/a%3Fb"
    );
    assert_eq!(
        GetSwitchStack::new("s", "a#b").build_path(),
        "sites/s/switching/switch-stacks/a%23b"
    );
}
