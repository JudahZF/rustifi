use crate::api::encode_id;
use crate::api::endpoint::{Endpoint, HttpMethod};
use crate::models::wifi::{
    BroadcastingDeviceFilter, StandardWifiSettings, WifiBasicDataRates, WifiBlackoutSchedule,
    WifiBroadcast, WifiBroadcastDetails, WifiBroadcastKind, WifiClientFilteringPolicy,
    WifiDnsAssistance, WifiDtimPeriods, WifiHandoffSuggestions, WifiHotspotConfiguration,
    WifiMdnsProxyConfiguration, WifiMulticastFilteringPolicy, WifiNetworkReference,
    WifiNonEnterpriseRadiusConfiguration, WifiSecurityConfiguration,
};
use crate::response::{DeleteResponse, MutationResponse, SiteResponse};
use serde::Serialize;
use serde_json::{Map, Value};

/// Fetch all WiFi broadcasts (SSIDs) for a specific site.
/// Endpoint: GET /v1/sites/{siteId}/wifi/broadcasts
///
/// Use `.filter()` with `type`, `id`, `enabled`, `name`, `broadcastingFrequenciesGHz`,
/// `metadata.origin`, `network.type`, `network.networkId`,
/// `securityConfiguration.type`, `broadcastingDeviceFilter.type`,
/// `broadcastingDeviceFilter.deviceIds`, `broadcastingDeviceFilter.deviceTagIds`, or
/// `hotspotConfiguration.type`.
#[derive(Debug, Clone)]
pub struct GetWifiBroadcasts {
    pub site_id: String,
}

impl GetWifiBroadcasts {
    pub fn new(site_id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
        }
    }
}

impl Endpoint for GetWifiBroadcasts {
    const PATH: &'static str = "sites/{site_id}/wifi/broadcasts";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = SiteResponse<WifiBroadcast>;

    fn build_path(&self) -> String {
        format!("sites/{}/wifi/broadcasts", encode_id(&self.site_id))
    }
}

/// Fetch a specific WiFi broadcast by ID within a site.
/// Endpoint: GET /v1/sites/{siteId}/wifi/broadcasts/{id}
#[derive(Debug, Clone)]
pub struct GetWifiBroadcast {
    pub site_id: String,
    pub id: String,
}

impl GetWifiBroadcast {
    pub fn new(site_id: impl Into<String>, id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
            id: id.into(),
        }
    }
}

impl Endpoint for GetWifiBroadcast {
    const PATH: &'static str = "sites/{site_id}/wifi/broadcasts/{id}";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = WifiBroadcastDetails;

    fn build_path(&self) -> String {
        format!(
            "sites/{}/wifi/broadcasts/{}",
            encode_id(&self.site_id),
            encode_id(&self.id)
        )
    }
}

/// Request body for creating or updating a WiFi broadcast.
///
/// `new` takes the fields that have no safe default. Every other required
/// field is always sent with the default shown on its builder method: the
/// broadcast is `STANDARD` on 2.4 GHz and 5 GHz, enabled, and every other flag
/// is off. Updates use `PUT`, which replaces the whole broadcast, so set every
/// field you want to keep.
///
/// `extra` holds additional top-level fields from newer controllers.
/// Do not repeat a modeled field there.
// The bools are independent API flags, not states.
#[allow(clippy::struct_excessive_bools)]
#[derive(Clone, Serialize, PartialEq, Eq)]
#[serde(remote = "Self", rename_all = "camelCase")]
pub struct WifiBroadcastRequest {
    /// The SSID.
    pub name: String,
    /// Broadcast type (`type`) and its type-specific settings.
    #[serde(flatten)]
    pub kind: WifiBroadcastKind,
    pub security_configuration: WifiSecurityConfiguration,
    pub enabled: bool,
    pub hide_name: bool,
    pub client_isolation_enabled: bool,
    pub multicast_to_unicast_conversion_enabled: bool,
    pub uapsd_enabled: bool,
    #[serde(rename = "channel2gLockedTo6")]
    pub channel_2g_locked_to_6: bool,
    #[serde(rename = "dtimPeriod2gLockedTo3")]
    pub dtim_period_2g_locked_to_3: bool,
    /// Network for clients. `None` lets the controller choose.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network: Option<WifiNetworkReference>,
    /// Set the basic rates for 2.4 and 5 GHz.
    #[serde(
        rename = "basicDataRateKbpsByFrequencyGHz",
        skip_serializing_if = "Option::is_none"
    )]
    pub basic_data_rate_kbps_by_frequency_ghz: Option<WifiBasicDataRates>,
    /// Schedule periods when broadcasting is disabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blackout_schedule_configuration: Option<WifiBlackoutSchedule>,
    /// Restrict broadcasting to selected devices or tags.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub broadcasting_device_filter: Option<BroadcastingDeviceFilter>,
    /// Filter clients by MAC address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_filtering_policy: Option<WifiClientFilteringPolicy>,
    /// Configure mDNS filtering.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mdns_proxy_configuration: Option<WifiMdnsProxyConfiguration>,
    /// Filter multicast traffic.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub multicast_filtering_policy: Option<WifiMulticastFilteringPolicy>,
    /// Configure failover DNS for standard broadcasts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dns_assistance_configuration: Option<WifiDnsAssistance>,
    /// Override per-band DTIM periods for standard broadcasts.
    #[serde(
        rename = "dtimPeriodByFrequencyGHzOverride",
        skip_serializing_if = "Option::is_none"
    )]
    pub dtim_period_by_frequency_ghz_override: Option<WifiDtimPeriods>,
    /// Set roaming thresholds for standard broadcasts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub handoff_suggestions_configuration: Option<WifiHandoffSuggestions>,
    /// Select the hotspot mode for standard broadcasts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hotspot_configuration: Option<WifiHotspotConfiguration>,
    /// Configure RADIUS MAC authentication on open or personal broadcasts.
    #[serde(skip)]
    pub non_enterprise_radius_configuration: Option<WifiNonEnterpriseRadiusConfiguration>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl std::fmt::Debug for WifiBroadcastRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WifiBroadcastRequest")
            .field("name", &self.name)
            .field("kind", &self.kind)
            .field("security_configuration", &self.security_configuration)
            .finish_non_exhaustive()
    }
}

impl Serialize for WifiBroadcastRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::Error as _;

        if matches!(self.kind, WifiBroadcastKind::IotOptimized)
            && (self.dns_assistance_configuration.is_some()
                || self.dtim_period_by_frequency_ghz_override.is_some()
                || self.handoff_suggestions_configuration.is_some()
                || self.hotspot_configuration.is_some())
        {
            return Err(S::Error::custom("DNS assistance, DTIM overrides, handoff suggestions and hotspots require a standard WiFi broadcast"));
        }
        if matches!(self.kind, WifiBroadcastKind::IotOptimized)
            && self.security_configuration.has_standard_only_options()
        {
            return Err(S::Error::custom(
                "PMF, fast roaming and group rekeying require a standard WiFi broadcast",
            ));
        }
        if self.dtim_period_2g_locked_to_3
            && self
                .dtim_period_by_frequency_ghz_override
                .is_some_and(|periods| periods.ghz_2_4 != 3)
        {
            return Err(S::Error::custom(
                "the 2.4 GHz DTIM period must be 3 while it is locked to 3",
            ));
        }
        let Some(radius) = &self.non_enterprise_radius_configuration else {
            return Self::serialize(self, serializer);
        };
        if !self.security_configuration.supports_mac_radius() {
            return Err(S::Error::custom(
                "enterprise WiFi already includes a RADIUS configuration",
            ));
        }
        let mut value =
            Self::serialize(self, serde_json::value::Serializer).map_err(S::Error::custom)?;
        let security = value
            .get_mut("securityConfiguration")
            .and_then(Value::as_object_mut)
            .ok_or_else(|| S::Error::custom("expected a WiFi security configuration"))?;
        security.insert(
            "radiusConfiguration".into(),
            serde_json::to_value(radius).map_err(S::Error::custom)?,
        );
        value.serialize(serializer)
    }
}

impl WifiBroadcastRequest {
    /// Start a `STANDARD`, enabled broadcast with the given SSID and security.
    pub fn new(name: impl Into<String>, security_configuration: WifiSecurityConfiguration) -> Self {
        Self {
            name: name.into(),
            kind: WifiBroadcastKind::Standard(StandardWifiSettings::default()),
            security_configuration,
            enabled: true,
            hide_name: false,
            client_isolation_enabled: false,
            multicast_to_unicast_conversion_enabled: false,
            uapsd_enabled: false,
            channel_2g_locked_to_6: false,
            dtim_period_2g_locked_to_3: false,
            network: None,
            basic_data_rate_kbps_by_frequency_ghz: None,
            blackout_schedule_configuration: None,
            broadcasting_device_filter: None,
            client_filtering_policy: None,
            mdns_proxy_configuration: None,
            multicast_filtering_policy: None,
            dns_assistance_configuration: None,
            dtim_period_by_frequency_ghz_override: None,
            handoff_suggestions_configuration: None,
            hotspot_configuration: None,
            non_enterprise_radius_configuration: None,
            extra: Map::new(),
        }
    }

    /// Set the broadcast type. Default: `STANDARD` with
    /// [`StandardWifiSettings::default`].
    #[must_use]
    pub fn kind(mut self, kind: WifiBroadcastKind) -> Self {
        self.kind = kind;
        self
    }

    /// Default: `true`.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Hide the SSID. Default: `false`.
    #[must_use]
    pub fn hide_name(mut self, hide_name: bool) -> Self {
        self.hide_name = hide_name;
        self
    }

    /// Default: `false`.
    #[must_use]
    pub fn client_isolation_enabled(mut self, enabled: bool) -> Self {
        self.client_isolation_enabled = enabled;
        self
    }

    /// Default: `false`.
    #[must_use]
    pub fn multicast_to_unicast_conversion_enabled(mut self, enabled: bool) -> Self {
        self.multicast_to_unicast_conversion_enabled = enabled;
        self
    }

    /// Unscheduled Automatic Power Save Delivery. Default: `false`.
    #[must_use]
    pub fn uapsd_enabled(mut self, enabled: bool) -> Self {
        self.uapsd_enabled = enabled;
        self
    }

    /// Lock the 2.4 GHz channel to 6 on all broadcasting devices. Default: `false`.
    #[must_use]
    pub fn channel_2g_locked_to_6(mut self, locked: bool) -> Self {
        self.channel_2g_locked_to_6 = locked;
        self
    }

    /// Lock the 2.4 GHz DTIM period to 3. Default: `false`.
    #[must_use]
    pub fn dtim_period_2g_locked_to_3(mut self, locked: bool) -> Self {
        self.dtim_period_2g_locked_to_3 = locked;
        self
    }

    /// Set the network for clients.
    #[must_use]
    pub fn network(mut self, network: WifiNetworkReference) -> Self {
        self.network = Some(network);
        self
    }

    /// Set the basic rates for 2.4 and 5 GHz.
    #[must_use]
    pub fn basic_data_rate_kbps_by_frequency_ghz(mut self, value: WifiBasicDataRates) -> Self {
        self.basic_data_rate_kbps_by_frequency_ghz = Some(value);
        self
    }

    /// Schedule periods when broadcasting is disabled.
    #[must_use]
    pub fn blackout_schedule_configuration(mut self, value: WifiBlackoutSchedule) -> Self {
        self.blackout_schedule_configuration = Some(value);
        self
    }

    /// Restrict broadcasting to selected devices or tags.
    #[must_use]
    pub fn broadcasting_device_filter(mut self, value: BroadcastingDeviceFilter) -> Self {
        self.broadcasting_device_filter = Some(value);
        self
    }

    /// Filter clients by MAC address.
    #[must_use]
    pub fn client_filtering_policy(mut self, value: WifiClientFilteringPolicy) -> Self {
        self.client_filtering_policy = Some(value);
        self
    }

    /// Configure mDNS filtering.
    #[must_use]
    pub fn mdns_proxy_configuration(mut self, value: WifiMdnsProxyConfiguration) -> Self {
        self.mdns_proxy_configuration = Some(value);
        self
    }

    /// Filter multicast traffic.
    #[must_use]
    pub fn multicast_filtering_policy(mut self, value: WifiMulticastFilteringPolicy) -> Self {
        self.multicast_filtering_policy = Some(value);
        self
    }

    /// Configure failover DNS for standard broadcasts.
    #[must_use]
    pub fn dns_assistance_configuration(mut self, value: WifiDnsAssistance) -> Self {
        self.dns_assistance_configuration = Some(value);
        self
    }

    /// Override per-band DTIM periods for standard broadcasts.
    #[must_use]
    pub fn dtim_period_by_frequency_ghz_override(mut self, value: WifiDtimPeriods) -> Self {
        self.dtim_period_by_frequency_ghz_override = Some(value);
        self
    }

    /// Set roaming thresholds for standard broadcasts.
    #[must_use]
    pub fn handoff_suggestions_configuration(mut self, value: WifiHandoffSuggestions) -> Self {
        self.handoff_suggestions_configuration = Some(value);
        self
    }

    /// Select the hotspot mode for standard broadcasts.
    #[must_use]
    pub fn hotspot_configuration(mut self, value: WifiHotspotConfiguration) -> Self {
        self.hotspot_configuration = Some(value);
        self
    }

    /// Configure RADIUS MAC authentication on open or personal broadcasts.
    #[must_use]
    pub fn non_enterprise_radius_configuration(
        mut self,
        value: WifiNonEnterpriseRadiusConfiguration,
    ) -> Self {
        self.non_enterprise_radius_configuration = Some(value);
        self
    }

    /// Add a top-level field that this crate does not model.
    #[must_use]
    pub fn extra_field(mut self, key: impl Into<String>, value: Value) -> Self {
        self.extra.insert(key.into(), value);
        self
    }
}

/// Create a new WiFi broadcast within a site.
/// Endpoint: POST /v1/sites/{siteId}/wifi/broadcasts
#[derive(Debug, Clone)]
pub struct CreateWifiBroadcast {
    pub site_id: String,
    pub request: WifiBroadcastRequest,
}

impl CreateWifiBroadcast {
    pub fn new(site_id: impl Into<String>, request: WifiBroadcastRequest) -> Self {
        Self {
            site_id: site_id.into(),
            request,
        }
    }
}

impl Endpoint for CreateWifiBroadcast {
    const PATH: &'static str = "sites/{site_id}/wifi/broadcasts";
    const METHOD: HttpMethod = HttpMethod::Post;
    type Response = MutationResponse<WifiBroadcastDetails>;

    fn build_path(&self) -> String {
        format!("sites/{}/wifi/broadcasts", encode_id(&self.site_id))
    }

    fn request_body(&self) -> Result<Option<Value>, serde_json::Error> {
        Ok(Some(serde_json::to_value(&self.request)?))
    }
}

/// Update an existing WiFi broadcast within a site.
/// Endpoint: PUT /v1/sites/{siteId}/wifi/broadcasts/{id}
#[derive(Debug, Clone)]
pub struct UpdateWifiBroadcast {
    pub site_id: String,
    pub id: String,
    pub request: WifiBroadcastRequest,
}

impl UpdateWifiBroadcast {
    pub fn new(
        site_id: impl Into<String>,
        id: impl Into<String>,
        request: WifiBroadcastRequest,
    ) -> Self {
        Self {
            site_id: site_id.into(),
            id: id.into(),
            request,
        }
    }
}

impl Endpoint for UpdateWifiBroadcast {
    const PATH: &'static str = "sites/{site_id}/wifi/broadcasts/{id}";
    const METHOD: HttpMethod = HttpMethod::Put;
    type Response = MutationResponse<WifiBroadcastDetails>;

    fn build_path(&self) -> String {
        format!(
            "sites/{}/wifi/broadcasts/{}",
            encode_id(&self.site_id),
            encode_id(&self.id)
        )
    }

    fn request_body(&self) -> Result<Option<Value>, serde_json::Error> {
        Ok(Some(serde_json::to_value(&self.request)?))
    }
}

/// Delete a WiFi broadcast within a site.
/// Endpoint: DELETE /v1/sites/{siteId}/wifi/broadcasts/{id}
#[derive(Debug, Clone)]
pub struct DeleteWifiBroadcast {
    pub site_id: String,
    pub id: String,
    /// Override deletion protections when requested.
    pub force: Option<bool>,
}

impl DeleteWifiBroadcast {
    pub fn new(site_id: impl Into<String>, id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
            id: id.into(),
            force: None,
        }
    }

    /// Explicitly set the controller's force flag.
    #[must_use]
    pub fn force(mut self, force: bool) -> Self {
        self.force = Some(force);
        self
    }
}

impl Endpoint for DeleteWifiBroadcast {
    const PATH: &'static str = "sites/{site_id}/wifi/broadcasts/{id}";
    const METHOD: HttpMethod = HttpMethod::Delete;
    type Response = DeleteResponse;

    fn query_params(&self) -> Vec<(&'static str, String)> {
        self.force
            .map(|value| ("force", value.to_string()))
            .into_iter()
            .collect()
    }

    fn build_path(&self) -> String {
        format!(
            "sites/{}/wifi/broadcasts/{}",
            encode_id(&self.site_id),
            encode_id(&self.id)
        )
    }
}
