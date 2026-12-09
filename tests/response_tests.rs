#![cfg(feature = "unifi")]

use rustifi::response::{ApiResponse, PaginatedResponse};
use serde::Deserialize;
use serde_json::json;

#[derive(Debug, Deserialize, PartialEq, Eq)]
pub struct MockSite {
    pub id: String,
    pub name: String,
    pub desc: String,
}

#[test]
fn test_api_response_deserialization() {
    let json_data = json!({
        "meta": {
            "rc": "ok"
        },
        "data": [
            {
                "id": "site1",
                "name": "default",
                "desc": "My Site"
            }
        ]
    });

    let response: ApiResponse<Vec<MockSite>> = serde_json::from_value(json_data).unwrap();

    let meta = response.meta.expect("meta should be present");
    assert_eq!(meta.rc, "ok");
    assert_eq!(response.data.len(), 1);
    assert_eq!(response.data[0].id, "site1");
}

#[test]
fn test_paginated_response_deserialization() {
    let json_data = json!({
        "data": [
            {"id": "1", "name": "device1", "desc": "Device 1"},
            {"id": "2", "name": "device2", "desc": "Device 2"}
        ],
        "meta": {
            "total_count": 10,
            "first": 1,
            "last": 2
        }
    });

    let response: PaginatedResponse<MockSite> = serde_json::from_value(json_data).unwrap();

    assert_eq!(response.data.len(), 2);
    assert_eq!(response.meta.total_count, 10);
    assert_eq!(response.meta.first, 1);
    assert_eq!(response.meta.last, 2);
}

#[test]
fn test_response_without_meta() {
    let json_data = json!({
        "data": [
            {"id": "1", "name": "test", "desc": "Test"}
        ]
    });

    let response: ApiResponse<Vec<MockSite>> = serde_json::from_value(json_data).unwrap();

    assert!(response.meta.is_none());
    assert_eq!(response.data.len(), 1);
}

#[test]
fn test_response_with_errors() {
    let json_data = json!({
        "meta": {"rc": "error"},
        "data": [],
        "errors": [
            {"code": "AUTH_FAIL", "message": "Authentication failed"}
        ]
    });

    let response: ApiResponse<Vec<MockSite>> = serde_json::from_value(json_data).unwrap();

    assert!(response.errors.is_some());
    let errors = response.errors.unwrap();
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].code, "AUTH_FAIL");
}

#[tokio::test]
async fn client_details_decode_a_bare_object_and_encode_ids_as_segments() {
    use rustifi::{api::clients::GetClient, UnifiClient};
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(
            "/integration/v1/sites/site%2Fname/clients/client%3Ftest%23%25",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "id": "client?test#%" })))
        .mount(&server)
        .await;

    let client = UnifiClient::with_base_path(server.uri(), "/integration/v1").unwrap();
    let details = client
        .execute(&GetClient::new("site/name", "client?test#%"))
        .await
        .unwrap();
    assert_eq!(details.id, "client?test#%");
}

#[tokio::test]
async fn client_guest_actions_send_the_documented_requests() {
    use rustifi::{
        api::{
            clients::{
                ClientActionResponse, ExecuteClientAction, GuestAccessLimits,
                GuestAuthorizationMethod,
            },
            Endpoint,
        },
        UnifiClient,
    };
    use wiremock::matchers::{body_json, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    let server = MockServer::start().await;
    let authorization = json!({
        "authorizationMethod": "API",
        "authorizedAt": "2026-12-08T00:00:00Z",
        "expiresAt": "2026-12-08T01:00:00Z",
        "dataUsageLimitMBytes": 100,
    });
    for (request, response) in [
        (
            json!({
                "action": "AUTHORIZE_GUEST_ACCESS", "timeLimitMinutes": 60,
                "dataUsageLimitMBytes": 100, "rxRateLimitKbps": 200, "txRateLimitKbps": 300,
            }),
            json!({ "action": "AUTHORIZE_GUEST_ACCESS", "grantedAuthorization": authorization }),
        ),
        (
            json!({ "action": "UNAUTHORIZE_GUEST_ACCESS" }),
            json!({ "action": "UNAUTHORIZE_GUEST_ACCESS", "revokedAuthorization": authorization }),
        ),
    ] {
        Mock::given(method("POST"))
            .and(path("/integration/v1/sites/site/clients/client/actions"))
            .and(body_json(request))
            .respond_with(ResponseTemplate::new(200).set_body_json(response))
            .expect(1)
            .mount(&server)
            .await;
    }

    let client = UnifiClient::with_base_path(server.uri(), "/integration/v1").unwrap();
    let authorize = ExecuteClientAction::authorize_guest_access(
        "site",
        "client",
        GuestAccessLimits {
            time_limit_minutes: Some(60),
            data_usage_limit_mbytes: Some(100),
            rx_rate_limit_kbps: Some(200),
            tx_rate_limit_kbps: Some(300),
        },
    );
    let ClientActionResponse::AuthorizeGuestAccess {
        granted_authorization,
        revoked_authorization: None,
    } = client.execute(&authorize).await.unwrap()
    else {
        panic!("expected a new guest authorization");
    };
    assert_eq!(
        granted_authorization.authorization_method,
        GuestAuthorizationMethod::Api
    );
    assert_eq!(granted_authorization.data_usage_limit_mbytes, Some(100));

    let revoke = ExecuteClientAction::unauthorize_guest_access("site", "client");
    assert_eq!(
        client.execute(&revoke).await.unwrap(),
        ClientActionResponse::UnauthorizeGuestAccess {
            revoked_authorization: granted_authorization,
        }
    );
    let default_limits =
        ExecuteClientAction::authorize_guest_access("site", "client", GuestAccessLimits::default());
    assert_eq!(
        default_limits.request_body().unwrap().unwrap(),
        json!({ "action": "AUTHORIZE_GUEST_ACCESS" })
    );
}

#[tokio::test]
async fn port_power_cycle_sends_the_index_in_the_path_and_accepts_an_empty_success() {
    use rustifi::{api::devices::ExecutePortAction, UnifiClient};
    use wiremock::matchers::{body_json, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path(
            "/integration/v1/sites/site/devices/device/interfaces/ports/3/actions",
        ))
        .and(body_json(json!({ "action": "POWER_CYCLE" })))
        .respond_with(ResponseTemplate::new(200))
        .expect(1)
        .mount(&server)
        .await;

    let client = UnifiClient::with_base_path(server.uri(), "/integration/v1").unwrap();
    client
        .execute(&ExecutePortAction::power_cycle("site", "device", 3))
        .await
        .unwrap();
}

#[tokio::test]
async fn rule_ordering_reads_and_writes_the_documented_requests() {
    use rustifi::api::acl::{AclRuleOrdering, GetAclRuleOrdering, ReorderAclRules};
    use rustifi::api::firewall::{
        FirewallPolicyOrdering, GetFirewallPolicyOrdering, OrderedFirewallPolicyIds,
        ReorderFirewallPolicies,
    };
    use rustifi::UnifiClient;
    use wiremock::matchers::{body_json, method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    let server = MockServer::start().await;
    let policies = json!({ "orderedFirewallPolicyIds": {
        "beforeSystemDefined": ["a"], "afterSystemDefined": ["b", "c"],
    }});
    let rules = json!({ "orderedAclRuleIds": ["r2", "r1"] });
    let firewall_path = "/integration/v1/sites/site/firewall/policies/ordering";
    let acl_path = "/integration/v1/sites/site/acl-rules/ordering";
    Mock::given(method("GET"))
        .and(path(firewall_path))
        .and(query_param("sourceFirewallZoneId", "src"))
        .and(query_param("destinationFirewallZoneId", "dst"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&policies))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path(firewall_path))
        .and(query_param("sourceFirewallZoneId", "src"))
        .and(query_param("destinationFirewallZoneId", "dst"))
        .and(body_json(&policies))
        .respond_with(ResponseTemplate::new(200).set_body_json(&policies))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(acl_path))
        .respond_with(ResponseTemplate::new(200).set_body_json(&rules))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path(acl_path))
        .and(body_json(&rules))
        .respond_with(ResponseTemplate::new(200).set_body_json(&rules))
        .expect(1)
        .mount(&server)
        .await;

    let client = UnifiClient::with_base_path(server.uri(), "/integration/v1").unwrap();
    let ids = OrderedFirewallPolicyIds {
        before_system_defined: vec!["a".into()],
        after_system_defined: vec!["b".into(), "c".into()],
    };
    let expected = FirewallPolicyOrdering {
        ordered_firewall_policy_ids: ids.clone(),
    };
    let get = GetFirewallPolicyOrdering::new("site", "src", "dst");
    assert_eq!(client.execute(&get).await.unwrap(), expected);
    let put = ReorderFirewallPolicies::new("site", "src", "dst", ids);
    assert_eq!(client.execute(&put).await.unwrap(), expected);

    let rule_ids = vec!["r2".to_string(), "r1".to_string()];
    let expected = AclRuleOrdering {
        ordered_acl_rule_ids: rule_ids.clone(),
    };
    let get = GetAclRuleOrdering::new("site");
    assert_eq!(client.execute(&get).await.unwrap(), expected);
    let put = ReorderAclRules::new("site", rule_ids);
    assert_eq!(client.execute(&put).await.unwrap(), expected);
}

#[test]
fn network_mutations_accept_bare_entities_and_empty_deletes() {
    use rustifi::{
        api::networks::Network,
        response::{DeleteResponse, MutationResponse},
    };

    let network = json!({
        "id": "network", "name": "LAN", "default": true, "enabled": true, "vlanId": 1,
        "management": "UNMANAGED", "metadata": { "origin": "USER_DEFINED" },
    });
    for value in [network.clone(), json!({ "data": network })] {
        let response: MutationResponse<Network> = serde_json::from_value(value).unwrap();
        assert_eq!(response.data.id, "network");
    }
    let response: DeleteResponse = serde_json::from_str("null").unwrap();
    assert!(response.http_status_code.is_none());
}

#[test]
fn mutation_response_unwraps_only_a_single_data_key_and_preserves_parse_errors() {
    use rustifi::response::MutationResponse;

    let response: MutationResponse<MockSite> = serde_json::from_value(json!({
        "id": "outer", "name": "Site", "desc": "A site",
        "data": { "id": "inner", "name": "Other", "desc": "Another site" },
    }))
    .unwrap();
    assert_eq!(response.data.id, "outer");

    let error = serde_json::from_value::<MutationResponse<MockSite>>(json!({
        "data": { "name": "Site", "desc": "A site" },
    }))
    .unwrap_err();
    assert!(error.to_string().contains("missing field `id`"));
}

#[test]
fn dns_policy_responses_keep_required_record_fields_and_accept_unknown_types() {
    use rustifi::api::{
        dns::{CreateDnsPolicy, DnsPolicy, DnsPolicyRecord, DnsPolicyRequest, DnsRecord},
        Endpoint,
    };
    use std::net::Ipv6Addr;

    let mut value = json!({
        "type": "AAAA_RECORD", "id": "policy", "domain": "example.com",
        "ipv6Address": "2001:db8::1", "enabled": true, "ttlSeconds": 300,
        "metadata": { "origin": "USER_DEFINED" },
    });
    let ipv6_address = "2001:db8::1".parse::<Ipv6Addr>().unwrap();
    let policy: DnsPolicy = serde_json::from_value(value.clone()).unwrap();
    assert_eq!(
        policy.record,
        DnsPolicyRecord::AaaaRecord {
            domain: "example.com".into(),
            ipv6_address,
            ttl_seconds: 300,
        }
    );
    value.as_object_mut().unwrap().remove("ttlSeconds");
    assert!(serde_json::from_value::<DnsPolicy>(value.clone()).is_err());
    value["type"] = json!("FUTURE_RECORD");
    let policy: DnsPolicy = serde_json::from_value(value).unwrap();
    assert_eq!(policy.record, DnsPolicyRecord::Unknown);

    let request = DnsPolicyRequest::new(
        "example.com",
        DnsRecord::AaaaRecord {
            ipv6_address,
            ttl_seconds: 300,
        },
    );
    let endpoint = CreateDnsPolicy::new("site", request);
    assert_eq!(
        endpoint.request_body().unwrap().unwrap(),
        json!({
            "type": "AAAA_RECORD", "domain": "example.com",
            "ipv6Address": "2001:db8::1", "enabled": true, "ttlSeconds": 300,
        })
    );
}

#[test]
fn pending_device_pages_use_optional_offset_and_limit() {
    use rustifi::{
        api::{devices::GetPendingDevices, Endpoint},
        response::SiteResponse,
    };

    assert_eq!(GetPendingDevices::new().query_params(), []);
    let endpoint = GetPendingDevices::new().offset(25).limit(10);
    assert_eq!(endpoint.build_path(), "pending-devices");
    assert_eq!(
        endpoint.query_params(),
        [("offset", "25".into()), ("limit", "10".into())]
    );
    let response: SiteResponse<_> =
        serde_json::from_value::<<GetPendingDevices as Endpoint>::Response>(json!({
            "offset": 25, "limit": 10, "count": 1, "totalCount": 26,
            "data": [{
                "macAddress": "aa:bb:cc:dd:ee:ff", "adoptionTargetSiteIds": ["site"],
                "ipAddress": "192.168.1.2", "model": "U6-Pro", "features": ["accessPoint"],
                "state": "PENDING_ADOPTION", "supported": true, "firmwareUpdatable": false,
            }]
        }))
        .unwrap();
    assert_eq!(response.offset, 25);
    assert_eq!(response.data[0].mac, "aa:bb:cc:dd:ee:ff");
    assert_eq!(response.data[0].adoption_target_site_ids, ["site"]);
}

#[test]
fn dpi_ids_accept_the_controllers_numeric_ids() {
    use rustifi::api::resources::{DpiApplication, DpiCategory};

    let category: DpiCategory =
        serde_json::from_value(json!({ "id": 3, "name": "Protocols" })).unwrap();
    let app: DpiApplication =
        serde_json::from_value(json!({ "id": 786_435, "name": "Express" })).unwrap();
    assert_eq!(category.id, "3");
    assert_eq!(app.id, "786435");
}

#[test]
fn voucher_preserves_activation_and_limit_fields() {
    use rustifi::models::Voucher;

    let voucher: Voucher = serde_json::from_value(json!({
        "id": "voucher", "code": "0000000123", "name": "Guest",
        "activatedAt": "2026-12-08T00:00:00Z", "timeLimitMinutes": 60,
        "dataUsageLimitMBytes": 100, "rxRateLimitKbps": 200, "txRateLimitKbps": 300,
    }))
    .unwrap();
    assert!(voucher.used);
    assert_eq!(voucher.note.as_deref(), Some("Guest"));
    assert_eq!(voucher.duration_minutes, Some(60));
    assert_eq!(voucher.data_limit_mb, Some(100));
    assert_eq!(voucher.bandwidth_limit_down, Some(200));
    assert_eq!(voucher.bandwidth_limit_up, Some(300));
}

#[test]
fn traffic_lists_round_trip_typed_matching_items() {
    use rustifi::api::{
        traffic::{
            CreateTrafficList, Ipv4Matching, Ipv6Matching, PortMatching, TrafficList,
            TrafficListItems, TrafficListRequest,
        },
        Endpoint,
    };

    for (wire_type, items, matching) in [
        (
            "IPV4_ADDRESSES",
            json!([
                { "type": "IP_ADDRESS", "value": "192.168.1.5" },
                { "type": "IP_ADDRESS_RANGE", "start": "192.168.1.10", "stop": "192.168.1.20" },
                { "type": "SUBNET", "value": "192.168.1.0/24" },
            ]),
            TrafficListItems::Ipv4Addresses {
                items: vec![
                    Ipv4Matching::IpAddress {
                        value: "192.168.1.5".parse().unwrap(),
                    },
                    Ipv4Matching::IpAddressRange {
                        start: "192.168.1.10".parse().unwrap(),
                        stop: "192.168.1.20".parse().unwrap(),
                    },
                    Ipv4Matching::Subnet {
                        value: "192.168.1.0/24".into(),
                    },
                ],
            },
        ),
        (
            "IPV6_ADDRESSES",
            json!([
                { "type": "IP_ADDRESS", "value": "2001:db8::1" },
                { "type": "SUBNET", "value": "2001:db8::/64" },
            ]),
            TrafficListItems::Ipv6Addresses {
                items: vec![
                    Ipv6Matching::IpAddress {
                        value: "2001:db8::1".parse().unwrap(),
                    },
                    Ipv6Matching::Subnet {
                        value: "2001:db8::/64".into(),
                    },
                ],
            },
        ),
        (
            "PORTS",
            json!([
                { "type": "PORT_NUMBER", "value": 443 },
                { "type": "PORT_NUMBER_RANGE", "start": 8000, "stop": 8080 },
            ]),
            TrafficListItems::Ports {
                items: vec![
                    PortMatching::PortNumber { value: 443 },
                    PortMatching::PortNumberRange {
                        start: 8000,
                        stop: 8080,
                    },
                ],
            },
        ),
    ] {
        let request = json!({ "name": "Allowed traffic", "type": wire_type, "items": items });
        let mut response = request.clone();
        response["id"] = json!("matching-list");
        let list: TrafficList = serde_json::from_value(response).unwrap();
        assert_eq!(list.matching, matching);
        let endpoint = CreateTrafficList::new("site", TrafficListRequest::new(list.name, matching));
        assert_eq!(endpoint.request_body().unwrap().unwrap(), request);
    }

    let list: TrafficList = serde_json::from_value(json!({
        "id": "matching-list", "name": "Allowed ports", "type": "PORTS",
        "items": [{ "type": "FUTURE_MATCH", "value": 443 }],
    }))
    .unwrap();
    assert_eq!(
        list.matching,
        TrafficListItems::Ports {
            items: vec![PortMatching::Unknown]
        }
    );

    let list: TrafficList = serde_json::from_value(json!({
        "id": "matching-list", "name": "Future list", "type": "FUTURE_LIST",
        "items": [{ "type": "FUTURE_MATCH" }],
    }))
    .unwrap();
    assert_eq!(list.matching, TrafficListItems::Unknown);
}
