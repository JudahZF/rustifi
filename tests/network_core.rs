#![cfg(feature = "unifi")]

//! Application info, devices, firewall, and networks against a mock
//! controller, with bodies shaped like the Network spec (v11.1.65).

use rustifi::api::devices::{GetDevices, GetPendingDevices, RemoveDevice};
use rustifi::api::firewall::{
    FirewallPolicyPatch, GetFirewallPolicies, GetFirewallZones, PatchFirewallPolicy,
};
use rustifi::api::info::GetApplicationInfo;
use rustifi::api::networks::{
    DeleteNetwork, GetNetworkReferences, GetNetworks, NetworkReferenceType,
};
use rustifi::api::Endpoint;
use rustifi::models::firewall::{FirewallAction, IpVersion};
use rustifi::models::{DeviceFeature, DeviceState, Origin};
use rustifi::{Error, UnifiClient};
use serde_json::{json, Value};
use wiremock::matchers::{body_json, method, path, query_param, query_param_is_missing};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn client(server: &MockServer) -> UnifiClient {
    UnifiClient::with_base_path(server.uri(), "/integration/v1").unwrap()
}

fn page(data: &Value) -> Value {
    json!({ "offset": 5, "limit": 10, "count": 1, "totalCount": 6, "data": [data] })
}

/// Serve one page at `route`, but only for the expected paging and filter.
async fn mount_page(server: &MockServer, route: &str, filter: &str, item: &Value) {
    Mock::given(method("GET"))
        .and(path(format!("/integration/v1/{route}")))
        .and(query_param("offset", "5"))
        .and(query_param("limit", "10"))
        .and(query_param("filter", filter))
        .respond_with(ResponseTemplate::new(200).set_body_json(page(item)))
        .expect(1)
        .mount(server)
        .await;
}

fn policy() -> Value {
    json!({
        "id": "policy",
        "name": "Block IoT",
        "enabled": true,
        "action": { "type": "BLOCK" },
        "source": { "zoneId": "iot" },
        "destination": { "zoneId": "lan" },
        "ipProtocolScope": { "ipVersion": "IPV4_AND_IPV6" },
        "loggingEnabled": true,
        "reportFlowEnabled": false,
        "metadata": { "origin": "USER_DEFINED" },
        "index": 10_000,
    })
}

#[tokio::test]
async fn application_info_returns_the_version() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/integration/v1/info"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "applicationVersion": "9.1.0" })),
        )
        .expect(1)
        .mount(&server)
        .await;

    let info = client(&server)
        .execute(&GetApplicationInfo::new())
        .await
        .unwrap();
    assert_eq!(info.application_version, "9.1.0");
}

#[tokio::test]
async fn remove_device_sends_delete_and_accepts_an_empty_body() {
    let server = MockServer::start().await;
    Mock::given(method("DELETE"))
        .and(path("/integration/v1/sites/site/devices/device"))
        .respond_with(ResponseTemplate::new(200))
        .expect(1)
        .mount(&server)
        .await;

    let response = client(&server)
        .execute(&RemoveDevice::new("site", "device"))
        .await
        .unwrap();
    assert_eq!(response.http_status_code, None);
}

#[tokio::test]
async fn remove_device_reports_a_controller_error() {
    let server = MockServer::start().await;
    Mock::given(method("DELETE"))
        .respond_with(ResponseTemplate::new(404).set_body_string("no such device"))
        .mount(&server)
        .await;

    let error = client(&server)
        .execute(&RemoveDevice::new("site", "device"))
        .await
        .unwrap_err();
    assert!(
        matches!(&error, Error::Api { status: 404, body } if body == "no such device"),
        "{error:?}"
    );
}

#[test]
fn ids_are_encoded_in_the_new_paths() {
    assert_eq!(
        RemoveDevice::new("a/b", "c?d").build_path(),
        "sites/a%2Fb/devices/c%3Fd"
    );
    assert_eq!(
        PatchFirewallPolicy::new("a/b", "c?d", FirewallPolicyPatch::new()).build_path(),
        "sites/a%2Fb/firewall/policies/c%3Fd"
    );
    assert_eq!(
        GetNetworkReferences::new("a/b", "c?d").build_path(),
        "sites/a%2Fb/networks/c%3Fd/references"
    );
}

#[tokio::test]
async fn patch_firewall_policy_sends_only_the_set_fields() {
    let server = MockServer::start().await;
    Mock::given(method("PATCH"))
        .and(path("/integration/v1/sites/site/firewall/policies/policy"))
        .and(body_json(json!({ "loggingEnabled": true })))
        .respond_with(ResponseTemplate::new(200).set_body_json(policy()))
        .expect(1)
        .mount(&server)
        .await;

    let patch = FirewallPolicyPatch::new().logging_enabled(true);
    let updated = client(&server)
        .execute(&PatchFirewallPolicy::new("site", "policy", patch))
        .await
        .unwrap()
        .data;
    assert_eq!(updated.id, "policy");
    assert_eq!(updated.action, FirewallAction::Block);
    assert_eq!(updated.ip_protocol_scope.ip_version, IpVersion::Ipv4AndIpv6);
    assert!(updated.logging_enabled);
    assert!(!updated.report_flow_enabled);
}

#[test]
fn firewall_policy_patch_bodies() {
    let body = |patch| {
        PatchFirewallPolicy::new("site", "policy", patch)
            .request_body()
            .unwrap()
            .unwrap()
    };
    assert_eq!(body(FirewallPolicyPatch::new()), json!({}));
    assert_eq!(
        body(
            FirewallPolicyPatch::new()
                .logging_enabled(false)
                .report_flow_enabled(true)
        ),
        json!({ "loggingEnabled": false, "reportFlowEnabled": true })
    );
}

#[tokio::test]
async fn network_references_parse_every_type_and_unknown_ones() {
    let server = MockServer::start().await;
    let types = [
        ("CLIENT", NetworkReferenceType::Client),
        ("DEVICE", NetworkReferenceType::Device),
        ("STATIC_ROUTE", NetworkReferenceType::StaticRoute),
        ("OSPF_ROUTE", NetworkReferenceType::OspfRoute),
        ("NEXT_AI", NetworkReferenceType::NextAi),
        ("WIFI", NetworkReferenceType::Wifi),
        ("NAT_RULE", NetworkReferenceType::NatRule),
        ("SD_WAN", NetworkReferenceType::SdWan),
        ("WAN", NetworkReferenceType::Wan),
        ("SOMETHING_NEW", NetworkReferenceType::Unknown),
    ];
    let mut resources: Vec<Value> = types
        .iter()
        .map(|(name, _)| json!({ "resourceType": name, "referenceCount": 2 }))
        .collect();
    resources[0]["references"] = json!([{ "referenceId": "one" }, { "referenceId": "two" }]);
    Mock::given(method("GET"))
        .and(path(
            "/integration/v1/sites/site/networks/network/references",
        ))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "referenceResources": resources })),
        )
        .expect(1)
        .mount(&server)
        .await;

    let resources = client(&server)
        .execute(&GetNetworkReferences::new("site", "network"))
        .await
        .unwrap()
        .reference_resources;
    let parsed: Vec<_> = resources.iter().map(|r| r.resource_type).collect();
    assert_eq!(parsed, types.map(|(_, expected)| expected));
    assert!(resources.iter().all(|r| r.reference_count == 2));
    let ids: Vec<_> = resources[0]
        .references
        .iter()
        .flatten()
        .map(|r| r.reference_id.as_str())
        .collect();
    assert_eq!(ids, ["one", "two"]);
    assert_eq!(resources[1].references, None);
}

#[tokio::test]
async fn delete_network_sends_force_only_when_set() {
    let server = MockServer::start().await;
    Mock::given(method("DELETE"))
        .and(path("/integration/v1/sites/site/networks/plain"))
        .and(query_param_is_missing("force"))
        .respond_with(ResponseTemplate::new(200))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/integration/v1/sites/site/networks/forced"))
        .and(query_param("force", "true"))
        .respond_with(ResponseTemplate::new(200))
        .expect(1)
        .mount(&server)
        .await;

    let client = client(&server);
    client
        .execute(&DeleteNetwork::new("site", "plain"))
        .await
        .unwrap();
    client
        .execute(&DeleteNetwork::new("site", "forced").force(true))
        .await
        .unwrap();
}

#[tokio::test]
async fn networks_and_firewall_lists_send_paging_and_filter() {
    let server = MockServer::start().await;
    let filter = "name.like('guest*')";
    mount_page(
        &server,
        "sites/site/networks",
        filter,
        &json!({
            "id": "network", "name": "Guests", "enabled": true, "default": false, "vlanId": 20,
            "management": "GATEWAY", "metadata": { "origin": "ORCHESTRATED" }, "zoneId": "zone",
        }),
    )
    .await;
    mount_page(
        &server,
        "sites/site/firewall/zones",
        filter,
        &json!({
            "id": "zone", "name": "Guests", "networkIds": ["network"],
            "metadata": { "origin": "SYSTEM_DEFINED" },
        }),
    )
    .await;
    mount_page(&server, "sites/site/firewall/policies", filter, &policy()).await;

    let client = client(&server);
    let networks = client
        .execute(&GetNetworks::new("site").offset(5).limit(10).filter(filter))
        .await
        .unwrap();
    assert_eq!((networks.offset, networks.total_count), (5, 6));
    assert_eq!(networks.data[0].zone_id.as_deref(), Some("zone"));
    assert_eq!(networks.data[0].metadata.origin, Origin::Orchestrated);

    let zones = client
        .execute(
            &GetFirewallZones::new("site")
                .offset(5)
                .limit(10)
                .filter(filter),
        )
        .await
        .unwrap();
    assert_eq!(zones.data[0].network_ids, ["network"]);

    let policies = client
        .execute(
            &GetFirewallPolicies::new("site")
                .offset(5)
                .limit(10)
                .filter(filter),
        )
        .await
        .unwrap();
    assert_eq!(policies.data[0].name, "Block IoT");
}

#[tokio::test]
async fn device_lists_send_filter_and_pending_devices_parse_all_fields() {
    let server = MockServer::start().await;
    mount_page(
        &server,
        "sites/site/devices",
        "state.eq('ONLINE')",
        &json!({
            "id": "device", "macAddress": "94:2a:6f:26:c6:ca", "ipAddress": "192.168.1.55",
            "name": "AP", "model": "UHDIW", "state": "ONLINE", "supported": true,
            "firmwareUpdatable": false, "features": ["accessPoint"], "interfaces": ["radios"],
        }),
    )
    .await;
    mount_page(
        &server,
        "pending-devices",
        "supported.eq(true)",
        &json!({
            "macAddress": "94:2a:6f:26:c6:ca", "ipAddress": "192.168.1.55", "model": "UHDIW",
            "adoptionTargetSiteIds": ["site"], "state": "PENDING_ADOPTION", "supported": true,
            "firmwareVersion": "6.6.55", "firmwareUpdatable": true,
            "features": ["switching", "somethingNew"],
        }),
    )
    .await;

    let client = client(&server);
    let devices = client
        .execute(&GetDevices::with_pagination("site", 5, 10).filter("state.eq('ONLINE')"))
        .await
        .unwrap();
    assert_eq!(devices.data[0].id, "device");

    let pending = client
        .execute(&GetPendingDevices::with_pagination(5, 10).filter("supported.eq(true)"))
        .await
        .unwrap();
    let device = &pending.data[0];
    assert_eq!(device.state, DeviceState::PendingAdoption);
    assert_eq!(device.supported, Some(true));
    assert_eq!(device.firmware_version.as_deref(), Some("6.6.55"));
    assert_eq!(device.firmware_updatable, Some(true));
    assert_eq!(
        device.features,
        [DeviceFeature::Switching, DeviceFeature::Unknown]
    );
}

#[test]
fn lists_send_no_query_by_default() {
    assert_eq!(GetNetworks::new("site").query_params(), []);
    assert_eq!(GetFirewallZones::new("site").query_params(), []);
    assert_eq!(GetFirewallPolicies::new("site").query_params(), []);
    assert_eq!(GetDevices::new("site").query_params(), []);
    assert_eq!(GetPendingDevices::new().query_params(), []);
}
