#![cfg(feature = "unifi")]

//! Request bodies must carry every field the Network spec (v11.1.61) marks as
//! required, with the spec's names and discriminators.

use rustifi::api::acl::{AclAction, AclProtocol, AclRuleKind, AclRuleRequest, IpAclEndpoint};
use rustifi::api::firewall::{
    CreateFirewallPolicy, CreateFirewallZone, FirewallPolicyRequest, FirewallZoneRequest,
};
use rustifi::api::networks::{
    CreateNetwork, GatewayNetwork, Ipv4Configuration, NetworkManagement, NetworkRequest,
};
use rustifi::api::wifi::{CreateWifiBroadcast, WifiBroadcastRequest};
use rustifi::api::{acl::CreateAclRule, Endpoint};
use rustifi::models::firewall::{FirewallAction, FirewallZoneMatch};
use rustifi::models::wifi::{
    SaeConfiguration, WifiBroadcastKind, WifiNetworkReference, WifiSecurityConfiguration,
};
use serde_json::{json, Value};
use std::net::Ipv4Addr;

fn body(endpoint: &impl Endpoint) -> Value {
    endpoint.request_body().unwrap().unwrap()
}

#[test]
fn wifi_broadcast_request_sends_type_security_and_required_flags() {
    let standard = WifiBroadcastRequest::new(
        "Home",
        WifiSecurityConfiguration::wpa2_personal("correct horse"),
    )
    .extra_field("hotspotConfiguration", json!({ "type": "CAPTIVE_PORTAL" }));
    assert_eq!(
        body(&CreateWifiBroadcast::new("site", standard)),
        json!({
            "name": "Home",
            "type": "STANDARD",
            "broadcastingFrequenciesGHz": [2.4, 5],
            "advertiseDeviceName": false,
            "arpProxyEnabled": false,
            "bssTransitionEnabled": false,
            "securityConfiguration": { "type": "WPA2_PERSONAL", "passphrase": "correct horse" },
            "enabled": true,
            "hideName": false,
            "clientIsolationEnabled": false,
            "multicastToUnicastConversionEnabled": false,
            "uapsdEnabled": false,
            "channel2gLockedTo6": false,
            "dtimPeriod2gLockedTo3": false,
            "hotspotConfiguration": { "type": "CAPTIVE_PORTAL" },
        })
    );

    let iot = WifiBroadcastRequest::new(
        "Things",
        WifiSecurityConfiguration::Wpa3Personal {
            passphrase: "correct horse".into(),
            sae_configuration: SaeConfiguration {
                anticlogging_threshold_seconds: 5,
                sync_time_seconds: 5,
            },
            fast_roaming_enabled: None,
            group_rekey_interval_seconds: None,
            radius_configuration: None,
        },
    )
    .kind(WifiBroadcastKind::IotOptimized)
    .hide_name(true)
    .network(WifiNetworkReference::Specific {
        network_id: "net".into(),
    });
    assert_eq!(
        body(&CreateWifiBroadcast::new("site", iot)),
        json!({
            "name": "Things",
            "type": "IOT_OPTIMIZED",
            "securityConfiguration": {
                "type": "WPA3_PERSONAL",
                "passphrase": "correct horse",
                "saeConfiguration": { "anticloggingThresholdSeconds": 5, "syncTimeSeconds": 5 },
            },
            "enabled": true,
            "hideName": true,
            "clientIsolationEnabled": false,
            "multicastToUnicastConversionEnabled": false,
            "uapsdEnabled": false,
            "channel2gLockedTo6": false,
            "dtimPeriod2gLockedTo3": false,
            "network": { "type": "SPECIFIC", "networkId": "net" },
        })
    );
}

#[test]
fn firewall_policy_request_sends_source_destination_and_scope() {
    let request = FirewallPolicyRequest::new(
        "IoT to LAN",
        FirewallAction::Allow {
            allow_return_traffic: true,
        },
        FirewallZoneMatch::new("iot-zone"),
        FirewallZoneMatch::new("lan-zone").traffic_filter(json!({
            "type": "NETWORK",
            "networkFilter": { "networkIds": ["net"], "matchOpposite": false },
        })),
    );
    assert_eq!(
        body(&CreateFirewallPolicy::new("site", request)),
        json!({
            "name": "IoT to LAN",
            "action": { "type": "ALLOW", "allowReturnTraffic": true },
            "source": { "zoneId": "iot-zone" },
            "destination": {
                "zoneId": "lan-zone",
                "trafficFilter": {
                    "type": "NETWORK",
                    "networkFilter": { "networkIds": ["net"], "matchOpposite": false },
                },
            },
            "enabled": true,
            "ipProtocolScope": { "ipVersion": "IPV4_AND_IPV6" },
            "loggingEnabled": false,
        })
    );
}

#[test]
fn firewall_zone_request_sends_empty_network_ids() {
    let request = FirewallZoneRequest::new("Quarantine", Vec::new());
    assert_eq!(
        body(&CreateFirewallZone::new("site", request)),
        json!({ "name": "Quarantine", "networkIds": [] })
    );
}

#[test]
fn acl_rule_request_sends_type_enabled_and_typed_filters() {
    let request = AclRuleRequest::new(
        "Cameras to NVR only",
        AclAction::Block,
        AclRuleKind::Ipv4 {
            source_filter: Some(IpAclEndpoint::Networks {
                network_ids: vec!["cameras".into()],
                port_filter: None,
            }),
            destination_filter: Some(IpAclEndpoint::IpAddressesOrSubnets {
                ip_addresses_or_subnets: vec!["10.0.0.0/8".into()],
                port_filter: Some(vec![443]),
            }),
            protocol_filter: Some(vec![AclProtocol::Tcp]),
        },
    );
    assert_eq!(
        body(&CreateAclRule::new("site", request)),
        json!({
            "name": "Cameras to NVR only",
            "action": "BLOCK",
            "enabled": true,
            "type": "IPV4",
            "sourceFilter": { "type": "NETWORKS", "networkIds": ["cameras"] },
            "destinationFilter": {
                "type": "IP_ADDRESSES_OR_SUBNETS",
                "ipAddressesOrSubnets": ["10.0.0.0/8"],
                "portFilter": [443],
            },
            "protocolFilter": ["TCP"],
        })
    );
}

#[test]
fn network_request_sends_management_vlan_and_enabled() {
    let gateway = NetworkRequest::new(
        "IoT",
        20,
        NetworkManagement::Gateway(GatewayNetwork::new(Ipv4Configuration::new(
            Ipv4Addr::new(10, 20, 0, 1),
            24,
        ))),
    );
    assert_eq!(
        body(&CreateNetwork::new("site", gateway)),
        json!({
            "name": "IoT",
            "vlanId": 20,
            "enabled": true,
            "management": "GATEWAY",
            "ipv4Configuration": {
                "hostIpAddress": "10.20.0.1",
                "prefixLength": 24,
                "autoScaleEnabled": false,
            },
            "internetAccessEnabled": true,
            "isolationEnabled": false,
            "cellularBackupEnabled": false,
        })
    );

    let unmanaged = NetworkRequest::new("Guest", 30, NetworkManagement::Unmanaged).enabled(false);
    assert_eq!(
        body(&CreateNetwork::new("site", unmanaged)),
        json!({ "name": "Guest", "vlanId": 30, "enabled": false, "management": "UNMANAGED" })
    );
}

/// `Unknown` variants exist so responses with new values parse. They must
/// fail to serialize instead of sending an invalid value.
#[test]
fn unknown_response_variants_cannot_be_sent() {
    let request = AclRuleRequest::new(
        "rule",
        AclAction::Unknown,
        AclRuleKind::Mac {
            network_id_filter: "net".into(),
            source_filter: None,
            destination_filter: None,
        },
    );
    assert!(CreateAclRule::new("site", request).request_body().is_err());

    let request = FirewallPolicyRequest::new(
        "policy",
        FirewallAction::Unknown,
        FirewallZoneMatch::new("a"),
        FirewallZoneMatch::new("b"),
    );
    assert!(CreateFirewallPolicy::new("site", request)
        .request_body()
        .is_err());
}
