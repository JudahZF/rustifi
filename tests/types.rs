#![cfg(feature = "unifi")]

use rustifi::models::{IpAddress, MacAddress};
use serde_json::json;
use std::net::Ipv4Addr;

#[test]
fn test_ip_address_deserialization() {
    let json_data = json!("192.168.1.100");
    let ip: IpAddress = serde_json::from_value(json_data).unwrap();
    assert_eq!(ip.0, Ipv4Addr::new(192, 168, 1, 100));
}

#[test]
fn test_ip_address_default() {
    let ip = IpAddress::default();
    assert_eq!(ip.0, Ipv4Addr::UNSPECIFIED);
}

#[test]
fn test_ip_address_to_string() {
    let ip = IpAddress::new(Ipv4Addr::new(10, 0, 0, 1));
    assert_eq!(ip.to_string(), "10.0.0.1");
}

#[test]
fn test_mac_address_deserialization() {
    let json_data = json!("00:11:22:33:44:55");
    let mac: MacAddress = serde_json::from_value(json_data).unwrap();
    assert_eq!(mac.as_str(), "00:11:22:33:44:55");
}

#[test]
fn test_mac_address_default() {
    let mac = MacAddress::default();
    assert_eq!(mac.as_str(), "");
}

#[test]
fn test_mac_address_new() {
    let mac = MacAddress::new("aa:bb:cc:dd:ee:ff");
    assert_eq!(mac.as_str(), "aa:bb:cc:dd:ee:ff");
}

#[test]
fn wifi_broadcast_overview_and_details_parse_spec_shape() {
    use rustifi::models::wifi::{
        PmfMode, SaeConfiguration, StandardWifiSettings, WifiBroadcast, WifiBroadcastDetails,
        WifiBroadcastKind, WifiBroadcastType, WifiFrequency, WifiNetworkReference, WifiSecurity,
        WifiSecurityConfiguration,
    };

    let overview: WifiBroadcast = serde_json::from_value(json!({
        "type": "STANDARD", "id": "wifi", "name": "Home", "enabled": true,
        "metadata": { "origin": "USER_DEFINED" },
        "securityConfiguration": { "type": "WPA2_WPA3_PERSONAL" },
        "network": { "type": "NATIVE" },
        "broadcastingFrequenciesGHz": [2.4, 5, 6],
    }))
    .unwrap();
    assert_eq!(overview.broadcast_type, WifiBroadcastType::Standard);
    assert_eq!(
        overview.security_configuration.security_type,
        WifiSecurity::Wpa2Wpa3Personal
    );
    assert_eq!(overview.network, Some(WifiNetworkReference::Native));
    assert_eq!(
        overview.broadcasting_frequencies_ghz,
        Some(vec![
            WifiFrequency::Ghz2_4,
            WifiFrequency::Ghz5,
            WifiFrequency::Ghz6
        ])
    );

    let details: WifiBroadcastDetails = serde_json::from_value(json!({
        "type": "STANDARD", "id": "wifi", "name": "Home", "enabled": true,
        "metadata": { "origin": "USER_DEFINED" },
        "securityConfiguration": {
            "type": "WPA2_WPA3_PERSONAL", "passphrase": "correct horse",
            "pmfMode": "OPTIONAL", "wpa3FastRoamingEnabled": false,
            "saeConfiguration": { "anticloggingThresholdSeconds": 5, "syncTimeSeconds": 5 },
        },
        "hideName": true, "clientIsolationEnabled": false,
        "multicastToUnicastConversionEnabled": false, "uapsdEnabled": false,
        "channel2gLockedTo6": false, "dtimPeriod2gLockedTo3": true,
        "broadcastingFrequenciesGHz": [2.4, 5], "advertiseDeviceName": false,
        "arpProxyEnabled": true, "bssTransitionEnabled": true, "mloEnabled": false,
    }))
    .unwrap();
    assert_eq!(
        details.kind,
        WifiBroadcastKind::Standard(StandardWifiSettings {
            broadcasting_frequencies_ghz: vec![WifiFrequency::Ghz2_4, WifiFrequency::Ghz5],
            advertise_device_name: false,
            arp_proxy_enabled: true,
            bss_transition_enabled: true,
            band_steering_enabled: None,
            mlo_enabled: Some(false),
        })
    );
    assert_eq!(
        details.security_configuration,
        WifiSecurityConfiguration::Wpa2Wpa3Personal {
            passphrase: "correct horse".into(),
            pmf_mode: PmfMode::Optional,
            sae_configuration: SaeConfiguration {
                anticlogging_threshold_seconds: 5,
                sync_time_seconds: 5,
            },
            wpa3_fast_roaming_enabled: false,
            fast_roaming_enabled: None,
            group_rekey_interval_seconds: None,
            radius_configuration: None,
        }
    );
    assert!(details.hide_name);
    assert!(details.dtim_period_2g_locked_to_3);

    let unknown: WifiBroadcast = serde_json::from_value(json!({
        "type": "NEW_TYPE", "id": "wifi", "name": "Home", "enabled": true,
        "securityConfiguration": { "type": "WPA4_PERSONAL" },
        "metadata": { "origin": "USER_DEFINED" },
    }))
    .unwrap();
    assert_eq!(unknown.broadcast_type, WifiBroadcastType::Unknown);
    assert_eq!(
        unknown.security_configuration.security_type,
        WifiSecurity::Unknown
    );
}

#[test]
fn firewall_policy_and_zone_parse_spec_shape() {
    use rustifi::models::firewall::{
        FirewallAction, FirewallPolicy, FirewallZone, FirewallZoneMatch, IpVersion,
    };
    use rustifi::models::Origin;

    let policy: FirewallPolicy = serde_json::from_value(json!({
        "id": "policy", "name": "IoT to LAN", "enabled": true, "index": 3,
        "action": { "type": "ALLOW", "allowReturnTraffic": true },
        "source": { "zoneId": "iot-zone" },
        "destination": {
            "zoneId": "lan-zone",
            "trafficFilter": {
                "type": "PORT",
                "portFilter": {
                    "type": "PORTS", "matchOpposite": false,
                    "items": [{ "type": "PORT_NUMBER", "value": 443 }],
                },
            },
        },
        "ipProtocolScope": { "ipVersion": "IPV4" },
        "loggingEnabled": false, "reportFlowEnabled": true,
        "metadata": { "origin": "USER_DEFINED" },
    }))
    .unwrap();
    assert_eq!(
        policy.action,
        FirewallAction::Allow {
            allow_return_traffic: true
        }
    );
    assert_eq!(policy.source, FirewallZoneMatch::new("iot-zone"));
    assert_eq!(policy.destination.zone_id, "lan-zone");
    assert_eq!(
        policy.destination.traffic_filter,
        Some(json!({
            "type": "PORT",
            "portFilter": {
                "type": "PORTS", "matchOpposite": false,
                "items": [{ "type": "PORT_NUMBER", "value": 443 }],
            },
        }))
    );
    assert_eq!(policy.ip_protocol_scope.ip_version, IpVersion::Ipv4);
    assert_eq!(policy.index, 3);
    assert_eq!(policy.metadata.origin, Origin::UserDefined);

    let zone: FirewallZone = serde_json::from_value(json!({
        "id": "zone", "name": "Hotspot", "networkIds": [],
        "metadata": { "origin": "SYSTEM_DEFINED" },
    }))
    .unwrap();
    assert_eq!(zone.name, "Hotspot");
    assert_eq!(zone.metadata.origin, Origin::SystemDefined);
    assert_eq!(zone.network_ids, Vec::<String>::new());
}

#[test]
fn acl_rule_parses_typed_filters_and_unknown_types() {
    use rustifi::api::acl::{AclAction, AclRule, AclRuleKind, MacAclEndpoint};
    use rustifi::models::Origin;

    let rule: AclRule = serde_json::from_value(json!({
        "type": "MAC", "id": "rule", "name": "Printer", "action": "ALLOW",
        "enabled": true, "index": 0, "networkIdFilter": "net",
        "sourceFilter": { "type": "MAC_ADDRESSES", "macAddresses": ["aa:bb:cc:dd:ee:ff"] },
        "metadata": { "origin": "USER_DEFINED" },
    }))
    .unwrap();
    assert_eq!(rule.action, AclAction::Allow);
    assert_eq!(rule.metadata.origin, Origin::UserDefined);
    assert_eq!(
        rule.rule,
        AclRuleKind::Mac {
            network_id_filter: "net".into(),
            source_filter: Some(MacAclEndpoint::MacAddresses {
                mac_addresses: vec!["aa:bb:cc:dd:ee:ff".into()],
                prefix_length: None,
            }),
            destination_filter: None,
        }
    );

    let unknown: AclRule = serde_json::from_value(json!({
        "type": "IPV6", "id": "rule", "name": "New", "action": "LOG",
        "enabled": false, "index": 1, "metadata": { "origin": "DERIVED" },
    }))
    .unwrap();
    assert_eq!(unknown.action, AclAction::Unknown);
    assert_eq!(unknown.rule, AclRuleKind::Unknown);
    assert_eq!(unknown.metadata.origin, Origin::Derived);
}

#[test]
fn network_parses_spec_overview_and_details() {
    use rustifi::api::networks::{Ipv4Configuration, Management, Network};
    use rustifi::models::Origin;
    use std::net::Ipv4Addr;

    let overview: Network = serde_json::from_value(json!({
        "management": "GATEWAY", "id": "net", "name": "Default", "enabled": true,
        "vlanId": 1, "default": true, "metadata": { "origin": "SYSTEM_DEFINED" },
        "zoneId": "zone",
    }))
    .unwrap();
    assert_eq!(overview.management, Management::Gateway);
    assert_eq!(overview.metadata.origin, Origin::SystemDefined);
    assert_eq!(overview.vlan_id, 1);
    assert!(overview.default);
    assert_eq!(overview.zone_id.as_deref(), Some("zone"));
    assert!(overview.ipv4_configuration.is_none());

    let details: Network = serde_json::from_value(json!({
        "management": "SWITCH", "id": "net", "name": "Lab", "enabled": true,
        "vlanId": 40, "default": false, "metadata": { "origin": "NEW_ORIGIN" },
        "deviceId": "switch", "isolationEnabled": true, "cellularBackupEnabled": false,
        "ipv4Configuration": {
            "hostIpAddress": "10.40.0.1", "prefixLength": 24, "autoScaleEnabled": false,
        },
    }))
    .unwrap();
    assert_eq!(details.metadata.origin, Origin::Unknown);
    assert_eq!(details.device_id.as_deref(), Some("switch"));
    assert_eq!(
        details.ipv4_configuration,
        Some(Ipv4Configuration::new(Ipv4Addr::new(10, 40, 0, 1), 24))
    );

    let unknown: Network = serde_json::from_value(json!({
        "management": "CLOUD", "id": "net", "name": "New", "enabled": true,
        "vlanId": 50, "default": false, "metadata": { "origin": "USER_DEFINED" },
    }))
    .unwrap();
    assert_eq!(unknown.management, Management::Unknown);
}
