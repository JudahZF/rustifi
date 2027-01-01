#![cfg(feature = "unifi")]

use rustifi::{
    api::{
        acl::{AclAction, AclRuleKind, AclRuleRequest, CreateAclRule, GetAclRules},
        clients::{GetClientConnection, GetClientConnections, GetClients},
        devices::GetDeviceDetails,
        dns::GetDnsPolicies,
        resources::{
            GetCountries, GetDeviceTags, GetDpiApplications, GetDpiCategories, GetRadiusProfiles,
            GetVpnServers, GetVpnTunnels, GetWans, VpnServer, VpnTunnel,
        },
        sites::GetSites,
        traffic::GetTrafficLists,
        wifi::{CreateWifiBroadcast, DeleteWifiBroadcast, GetWifiBroadcasts, WifiBroadcastRequest},
        Endpoint,
    },
    models::{
        client::ConnectionType,
        device_details::{TxPowerMode, WirelessStandard},
        wifi::{
            BroadcastingDeviceFilter, MacAddressFormat, NasIdSource, RadiusMacAuthentication,
            RadiusNasId, WifiBasicDataRates, WifiBlackoutDay, WifiBlackoutSchedule, WifiBroadcast,
            WifiClientFilteringPolicy, WifiDnsAssistance, WifiDtimPeriods, WifiHandoffSuggestions,
            WifiHotspotConfiguration, WifiMdnsPolicy, WifiMdnsProxyConfiguration, WifiMdnsService,
            WifiMdnsServiceName, WifiMulticastFilteringPolicy, WifiNetworkReference,
            WifiNonEnterpriseRadiusConfiguration, WifiPresharedKey, WifiSecurityConfiguration,
            WifiTimeRange, WifiWeekday,
        },
        Origin,
    },
    UnifiClient,
};
use serde_json::json;
use wiremock::{
    matchers::{body_json, method, path, query_param},
    Mock, MockServer, ResponseTemplate,
};

fn client(server: &MockServer) -> UnifiClient {
    UnifiClient::with_base_path(server.uri(), "/integration/v1").unwrap()
}

#[test]
fn list_queries_preserve_paths_and_do_not_repeat_parameters() {
    macro_rules! check {
        ($endpoint:expr) => {{
            let endpoint = $endpoint;
            let path = endpoint.build_path();
            let query = endpoint.offset(2).filter("name.like('A*')").limit(5);
            assert_eq!(query.build_path(), path);
            assert_eq!(
                query.query_params(),
                vec![
                    ("offset", "2".into()),
                    ("limit", "5".into()),
                    ("filter", "name.like('A*')".into())
                ]
            );
        }};
    }

    check!(GetDpiCategories);
    check!(GetDpiApplications);
    check!(GetCountries);
    check!(GetSites);
    check!(GetAclRules::new("s"));
    check!(GetClients::with_pagination("s", 1, 3));
    check!(GetClientConnections::new("s"));
    check!(GetDnsPolicies::new("s"));
    check!(GetVpnServers::new("s"));
    check!(GetVpnTunnels::new("s"));
    check!(GetRadiusProfiles::new("s"));
    check!(GetDeviceTags::new("s"));
    check!(GetTrafficLists::new("s"));
    check!(GetWifiBroadcasts::new("s"));
    assert_eq!(
        GetWans::new("s").limit(1).offset(0).query_params(),
        vec![("offset", "0".into()), ("limit", "1".into())]
    );
}

#[tokio::test]
async fn sites_return_pagination_and_internal_reference() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/integration/v1/sites"))
        .and(query_param("filter", "name.eq('A & B')"))
        .and(query_param("offset", "1"))
        .and(query_param("limit", "1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{"id":"s", "name":"A & B", "internalReference":"default"}],
            "count":1, "totalCount":3, "limit":1, "offset":1
        })))
        .mount(&server)
        .await;
    let sites = client(&server)
        .execute(&GetSites.filter("name.eq('A & B')").limit(1).offset(1))
        .await
        .unwrap();
    assert_eq!(sites.next_offset(), Some(2));
    assert_eq!(sites.data[0].internal_reference.as_deref(), Some("default"));
}

#[test]
fn vpn_types_and_derived_metadata_decode() {
    let server: VpnServer = serde_json::from_value(json!({
        "id":"v", "name":"road", "enabled":true, "type":"WIREGUARD",
        "metadata":{"origin":"USER_DEFINED"}
    }))
    .unwrap();
    assert_eq!(server.vpn_type.as_deref(), Some("WIREGUARD"));
    assert_eq!(server.metadata.unwrap().origin, Origin::UserDefined);

    let tunnel: VpnTunnel = serde_json::from_value(json!({
        "id":"t","name":"office","type":"IPSEC",
        "metadata":{"origin":"DERIVED", "source":"SDWAN"}
    }))
    .unwrap();
    assert_eq!(tunnel.vpn_type.as_deref(), Some("IPSEC"));
    assert_eq!(tunnel.metadata.unwrap().source.as_deref(), Some("SDWAN"));
}

#[tokio::test]
async fn connections_include_remote_types_and_guest_details() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/integration/v1/sites/s/clients"))
        .and(query_param("filter", "access.type.eq('DEFAULT')"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                {"id":"a","type":"VPN","name":"Alice","access":{"type":"DEFAULT"}},
                {"id":"b","type":"TELEPORT","name":"Bob","access":{"type":"DEFAULT"}},
                {"id":"c","type":"FUTURE","name":"Cat","access":{"type":"DEFAULT"}}
            ],
            "count":3,"totalCount":3,"offset":0,"limit":25
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/integration/v1/sites/s/clients/d"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id":"d","name":"Dan","type":"WIRELESS","macAddress":"aa:bb:cc:dd:ee:ff",
            "uplinkDeviceId":"ap",
            "access":{"type":"GUEST","authorized":true,"authorization":{
                "authorizationMethod":"API","authorizedAt":"2026-01-10T18:00:00Z",
                "expiresAt":"2026-01-10T19:00:00Z","dataUsageLimitMBytes":300
            }}
        })))
        .mount(&server)
        .await;
    let client = client(&server);
    let connections = client
        .execute(&GetClientConnections::new("s").filter("access.type.eq('DEFAULT')"))
        .await
        .unwrap();
    assert_eq!(connections.data[0].client_type, ConnectionType::Vpn);
    assert_eq!(connections.data[1].client_type, ConnectionType::Teleport);
    assert_eq!(connections.data[2].client_type, ConnectionType::Unknown);
    let guest = client
        .execute(&GetClientConnection::new("s", "d"))
        .await
        .unwrap();
    assert_eq!(guest.mac_address.unwrap().as_str(), "aa:bb:cc:dd:ee:ff");
    assert_eq!(guest.access.authorized, Some(true));
    assert_eq!(
        guest.access.authorization.unwrap().data_usage_limit_mbytes,
        Some(300)
    );
}

#[tokio::test]
async fn device_details_include_local_lags_and_ha_low_radios() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/integration/v1/sites/s/devices/ap"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id":"ap","name":"AP","model":"model","macAddress":"aa:bb:cc:dd:ee:ff",
            "ipAddress":"192.0.2.3","state":"ONLINE","configurationId":"cfg",
            "supported":true,"firmwareUpdatable":false,
            "features":{"switching":{"lags":[{"id":"l","portIdxs":[1,2],"metadata":{"origin":"USER_DEFINED"}}]}},
            "interfaces":{"radios":[
                {"wlanStandard":"802.11ah","frequencyGHz":0.9,"channelWidthMHz":2,"txPowerMode":"AUTO"},
                {"wlanStandard":"802.11ax","frequencyGHz":5,"channelWidthMHz":40,"txPowerMode":"NEW"}
            ]}
        }))).mount(&server).await;
    let ap = client(&server)
        .execute(&GetDeviceDetails::new("s", "ap"))
        .await
        .unwrap();
    assert_eq!(ap.features.switching.unwrap().lags[0].port_idxs, [1, 2]);
    assert_eq!(
        ap.interfaces.radios[0].wlan_standard,
        WirelessStandard::Standard802_11ah
    );
    assert_eq!(
        ap.interfaces.radios[0].tx_power_mode,
        Some(TxPowerMode::Auto)
    );
    assert_eq!(
        ap.interfaces.radios[1].tx_power_mode,
        Some(TxPowerMode::Unknown)
    );
}

#[tokio::test]
async fn legacy_acl_index_is_opt_in() {
    let server = MockServer::start().await;
    let request = AclRuleRequest::new(
        "allow",
        AclAction::Allow,
        AclRuleKind::Ipv4 {
            source_filter: None,
            destination_filter: None,
            protocol_filter: None,
        },
    );
    assert!(serde_json::to_value(&request)
        .unwrap()
        .get("index")
        .is_none());
    Mock::given(method("POST"))
        .and(path("/integration/v1/sites/s/acl-rules"))
        .and(body_json(
            json!({"name":"allow","enabled":true,"action":"ALLOW","type":"IPV4","index":3}),
        ))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "name":"allow","enabled":true,"action":"ALLOW","type":"IPV4","index":0,
            "id":"a","metadata":{"origin":"USER_DEFINED"}
        })))
        .mount(&server)
        .await;
    let result = client(&server)
        .execute(&CreateAclRule::new("s", request.index(3)))
        .await
        .unwrap();
    assert_eq!(result.data.index, 0);
}

#[test]
fn wifi_overview_keeps_network_references_and_redacts_key_debug() {
    let overview: WifiBroadcast = serde_json::from_value(json!({
        "type":"STANDARD","id":"w","name":"Home","enabled":true,
        "metadata":{"origin":"ORCHESTRATED"},"broadcastingFrequenciesGHz":[2.4],
        "broadcastingDeviceFilter":{"type":"DEVICES","deviceIds":["ap"]},
        "securityConfiguration":{"type":"WPA2_PERSONAL","presharedKeyNetworkIds":[
            {"type":"NATIVE"},{"type":"SPECIFIC","networkId":"vlan"}
        ]},
        "hotspotConfiguration":{"type":"FUTURE"}
    }))
    .unwrap();
    assert_eq!(overview.metadata.unwrap().origin, Origin::Orchestrated);
    assert_eq!(
        overview
            .security_configuration
            .preshared_key_network_ids
            .unwrap(),
        [
            WifiNetworkReference::Native,
            WifiNetworkReference::Specific {
                network_id: "vlan".into()
            }
        ]
    );
    assert_eq!(
        overview.hotspot_configuration,
        Some(WifiHotspotConfiguration::Unknown)
    );
    assert!(serde_json::to_value(overview.hotspot_configuration).is_err());
    let key = WifiPresharedKey {
        network: WifiNetworkReference::Native,
        passphrase: "do not log".into(),
    };
    assert!(!format!("{key:?}").contains("do not log"));
}

fn wifi_request() -> WifiBroadcastRequest {
    WifiBroadcastRequest::new(
        "Test",
        WifiSecurityConfiguration::Wpa2Personal {
            passphrase: Some("secret passphrase".into()),
            preshared_keys: None,
            pmf_mode: None,
            fast_roaming_enabled: None,
            group_rekey_interval_seconds: None,
            radius_configuration: Some(WifiNonEnterpriseRadiusConfiguration {
                profile_id: "r".into(),
                nas_id: RadiusNasId::Derived {
                    source: NasIdSource::Bssid,
                },
                mac_authentication_configuration: RadiusMacAuthentication {
                    mac_address_format: MacAddressFormat::UppercaseDashSeparated,
                },
            }),
        },
    )
    .basic_data_rate_kbps_by_frequency_ghz(WifiBasicDataRates {
        ghz_2_4: 2000,
        ghz_5: 6000,
    })
    .blackout_schedule_configuration(WifiBlackoutSchedule {
        days: vec![
            WifiBlackoutDay::AllDay {
                day: WifiWeekday::Sat,
            },
            WifiBlackoutDay::TimeRange {
                day: WifiWeekday::Sun,
                time_ranges: vec![WifiTimeRange {
                    start_time: "01:00".into(),
                    end_time: "02:00".into(),
                }],
            },
        ],
    })
    .broadcasting_device_filter(BroadcastingDeviceFilter::DeviceTags {
        device_tag_ids: vec!["tag".into()],
    })
    .client_filtering_policy(WifiClientFilteringPolicy::Block {
        mac_address_filter: vec![],
    })
    .multicast_filtering_policy(WifiMulticastFilteringPolicy::Allow {
        source_mac_address_filter: vec![],
    })
    .mdns_proxy_configuration(WifiMdnsProxyConfiguration::Custom {
        policies: vec![WifiMdnsPolicy::Allow {
            device_filter: None,
            bridging_network_ids: Some(vec!["lan".into()]),
            service_filter: Some(vec![
                WifiMdnsService::Predefined {
                    name: WifiMdnsServiceName::AppleAirPlay,
                },
                WifiMdnsService::Custom {
                    name: "Demo".into(),
                    type_domain: "_demo._tcp.local".into(),
                },
            ]),
        }],
    })
    .handoff_suggestions_configuration(WifiHandoffSuggestions {
        band_5_ghz_rssi_threshold: Some(-70),
        band_6_ghz_rssi_threshold: None,
    })
    .dns_assistance_configuration(WifiDnsAssistance::Manual {
        servers: vec!["192.0.2.1".into()],
    })
    .hotspot_configuration(WifiHotspotConfiguration::CaptivePortal)
    .dtim_period_by_frequency_ghz_override(WifiDtimPeriods {
        ghz_2_4: 3,
        ghz_5: 2,
        ghz_6: 1,
    })
}

#[tokio::test]
async fn wifi_optional_settings_round_trip_and_delete_can_force() {
    let server = MockServer::start().await;
    let mut body = json!({
        "name":"Test","type":"STANDARD","broadcastingFrequenciesGHz":[2.4,5],
        "advertiseDeviceName":false,"arpProxyEnabled":false,"bssTransitionEnabled":false,
        "enabled":true,"hideName":false,"clientIsolationEnabled":false,
        "multicastToUnicastConversionEnabled":false,"uapsdEnabled":false,
        "channel2gLockedTo6":false,"dtimPeriod2gLockedTo3":false,
        "securityConfiguration":{"type":"WPA2_PERSONAL","passphrase":"secret passphrase",
            "radiusConfiguration":{"profileId":"r","nasId":{"type":"DERIVED","source":"BSSID"},
                "macAuthenticationConfiguration":{"macAddressFormat":"UPPERCASE_DASH_SEPARATED"}}},
        "basicDataRateKbpsByFrequencyGHz":{"2.4":2000,"5":6000},
        "blackoutScheduleConfiguration":{"days":[{"type":"ALL_DAY","day":"SAT"},
            {"type":"TIME_RANGE","day":"SUN","timeRanges":[{"startTime":"01:00","endTime":"02:00"}]}]},
        "broadcastingDeviceFilter":{"type":"DEVICE_TAGS","deviceTagIds":["tag"]},
        "clientFilteringPolicy":{"action":"BLOCK","macAddressFilter":[]},
        "multicastFilteringPolicy":{"action":"ALLOW","sourceMacAddressFilter":[]},
        "mdnsProxyConfiguration":{"mode":"CUSTOM","policies":[{"action":"ALLOW",
            "bridgingNetworkIds":["lan"],"serviceFilter":[{"type":"PREDEFINED","name":"APPLE_AIR_PLAY"},
                {"type":"CUSTOM","name":"Demo","typeDomain":"_demo._tcp.local"}]}]},
        "handoffSuggestionsConfiguration":{"band5GHzRssiThreshold":-70},
        "dnsAssistanceConfiguration":{"mode":"MANUAL","servers":["192.0.2.1"]},
        "hotspotConfiguration":{"type":"CAPTIVE_PORTAL"},
        "dtimPeriodByFrequencyGHzOverride":{"2.4":3,"5":2,"6":1}
    });
    let request = wifi_request();
    assert!(!format!("{request:?}").contains("secret passphrase"));
    assert_eq!(serde_json::to_value(&request).unwrap(), body);
    let mock = Mock::given(method("POST"))
        .and(path("/integration/v1/sites/s/wifi/broadcasts"))
        .and(body_json(body.clone()));
    body["id"] = json!("w");
    body["metadata"] = json!({"origin":"USER_DEFINED"});
    mock.respond_with(ResponseTemplate::new(201).set_body_json(body))
        .mount(&server)
        .await;
    let client = client(&server);
    let details = client
        .execute(&CreateWifiBroadcast::new("s", request.clone()))
        .await
        .unwrap()
        .data;
    assert!(!format!("{details:?}").contains("secret passphrase"));
    assert_eq!(
        details.security_configuration,
        request.security_configuration
    );
    assert_eq!(
        details.mdns_proxy_configuration,
        request.mdns_proxy_configuration
    );
    assert_eq!(
        details.blackout_schedule_configuration,
        request.blackout_schedule_configuration
    );
    assert_eq!(
        details.handoff_suggestions_configuration,
        request.handoff_suggestions_configuration
    );
    assert_eq!(
        details.basic_data_rate_kbps_by_frequency_ghz,
        request.basic_data_rate_kbps_by_frequency_ghz
    );
    assert_eq!(
        details.dtim_period_by_frequency_ghz_override,
        request.dtim_period_by_frequency_ghz_override
    );

    Mock::given(method("DELETE"))
        .and(path("/integration/v1/sites/s/wifi/broadcasts/w"))
        .and(query_param("force", "true"))
        .respond_with(ResponseTemplate::new(200))
        .mount(&server)
        .await;
    let delete = DeleteWifiBroadcast::new("s", "w");
    assert_eq!(delete.query_params(), []);
    client.execute(&delete.force(true)).await.unwrap();
}

#[test]
fn numeric_enums_accept_the_spec_strings_and_emit_integers() {
    let rates: WifiBasicDataRates =
        serde_json::from_value(json!({"2.4":"5500","5":12000})).unwrap();
    assert_eq!(
        serde_json::to_value(rates).unwrap(),
        json!({"2.4":5500,"5":12000})
    );
    for ty in [json!("3"), json!(3)] {
        let poe: rustifi::models::PoE = serde_json::from_value(json!({
            "type":ty,"standard":"802.3bt","enabled":true,"state":"LIMITED"
        }))
        .unwrap();
        assert_eq!(poe.r#type, Some(3));
    }
}

#[test]
fn iot_broadcasts_reject_standard_only_options() {
    use rustifi::models::wifi::WifiBroadcastKind;
    let request = WifiBroadcastRequest::new(
        "Test",
        WifiSecurityConfiguration::Open {
            encryption: None,
            radius_configuration: None,
        },
    )
    .kind(WifiBroadcastKind::IotOptimized)
    .hotspot_configuration(WifiHotspotConfiguration::Passpoint);
    assert!(CreateWifiBroadcast::new("s", request)
        .request_body()
        .is_err());
}

#[test]
fn guest_limit_builders_preserve_wire_units() {
    use rustifi::api::clients::GuestAccessLimits;
    let limits = GuestAccessLimits::default()
        .time_limit_minutes(30)
        .data_usage_limit_mbytes(500)
        .rx_rate_limit_kbps(1000)
        .tx_rate_limit_kbps(50);
    assert_eq!(
        serde_json::to_value(limits).unwrap(),
        json!({
            "timeLimitMinutes":30,"dataUsageLimitMBytes":500,"rxRateLimitKbps":1000,"txRateLimitKbps":50
        })
    );
}

#[test]
fn conflicting_wifi_options_are_rejected() {
    use rustifi::models::wifi::{WifiBroadcastKind, WifiDtimPeriods};
    let is_ok = |request| {
        CreateWifiBroadcast::new("s", request)
            .request_body()
            .is_ok()
    };
    let wpa2 = |rekey| WifiSecurityConfiguration::Wpa2Personal {
        passphrase: Some("password123".into()),
        preshared_keys: None,
        pmf_mode: None,
        fast_roaming_enabled: None,
        group_rekey_interval_seconds: rekey,
        radius_configuration: None,
    };
    let iot = |rekey| {
        WifiBroadcastRequest::new("Test", wpa2(rekey)).kind(WifiBroadcastKind::IotOptimized)
    };
    assert!(is_ok(iot(None)));
    assert!(!is_ok(iot(Some(3600))));

    let locked = |ghz_2_4| {
        WifiBroadcastRequest::new("Test", wpa2(None))
            .dtim_period_2g_locked_to_3(true)
            .dtim_period_by_frequency_ghz_override(WifiDtimPeriods {
                ghz_2_4,
                ghz_5: 3,
                ghz_6: 3,
            })
    };
    assert!(is_ok(locked(3)));
    assert!(!is_ok(locked(1)));
}
