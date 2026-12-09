use crate::api::encode_id;
use crate::api::endpoint::{Endpoint, HttpMethod};
use crate::models::wifi::{
    StandardWifiSettings, WifiBroadcast, WifiBroadcastDetails, WifiBroadcastKind,
    WifiNetworkReference, WifiSecurityConfiguration,
};
use crate::response::{DeleteResponse, MutationResponse, SiteResponse};
use serde::Serialize;
use serde_json::{Map, Value};

/// Fetch all WiFi broadcasts (SSIDs) for a specific site.
/// Endpoint: GET /v1/sites/{siteId}/wifi/broadcasts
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
/// `extra` holds fields this crate does not model (for example
/// `hotspotConfiguration` or `blackoutScheduleConfiguration`). They are merged
/// into the top level of the JSON body; do not repeat a modeled field there.
// The bools are independent API flags, not states.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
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
    #[serde(flatten)]
    pub extra: Map<String, Value>,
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
}

impl DeleteWifiBroadcast {
    pub fn new(site_id: impl Into<String>, id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
            id: id.into(),
        }
    }
}

impl Endpoint for DeleteWifiBroadcast {
    const PATH: &'static str = "sites/{site_id}/wifi/broadcasts/{id}";
    const METHOD: HttpMethod = HttpMethod::Delete;
    type Response = DeleteResponse;

    fn build_path(&self) -> String {
        format!(
            "sites/{}/wifi/broadcasts/{}",
            encode_id(&self.site_id),
            encode_id(&self.id)
        )
    }
}
