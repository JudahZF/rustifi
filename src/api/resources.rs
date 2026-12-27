use crate::api::encode_id;
use crate::api::endpoint::{Endpoint, HttpMethod};
use crate::models::{EntityMetadata, Origin};
use crate::response::SiteResponse;
use serde::Deserialize;

/// A paginated Network list request. The original endpoints remain usable
/// without query parameters, including unit structs such as `GetCountries`.
#[derive(Debug, Clone)]
pub struct ListQuery<E> {
    endpoint: E,
    offset: Option<usize>,
    limit: Option<usize>,
    filter: Option<String>,
}

impl<E> ListQuery<E> {
    fn new(endpoint: E) -> Self {
        Self {
            endpoint,
            offset: None,
            limit: None,
            filter: None,
        }
    }

    /// Number of entries to skip.
    #[must_use]
    pub fn offset(mut self, offset: usize) -> Self {
        self.offset = Some(offset);
        self
    }

    /// Maximum number of entries to return.
    #[must_use]
    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }

    fn params(&self) -> Vec<(&'static str, String)> {
        crate::api::devices::page_params(self.offset, self.limit, self.filter.as_deref())
    }
}

// Keep the base endpoints' public fields and constructors intact. In
// particular, querying GetSites opts into the paginated response format.
macro_rules! list_query {
    ($endpoint:ty, $item:ty) => {
        impl $endpoint {
            /// Return a page with the controller's pagination metadata.
            #[must_use]
            pub fn page(self) -> ListQuery<Self> {
                ListQuery::new(self)
            }

            /// Number of entries to skip.
            #[must_use]
            pub fn offset(self, offset: usize) -> ListQuery<Self> {
                self.page().offset(offset)
            }

            /// Maximum number of entries to return.
            #[must_use]
            pub fn limit(self, limit: usize) -> ListQuery<Self> {
                self.page().limit(limit)
            }
        }

        list_query!(@endpoint $endpoint, $item);
    };
    (@endpoint $endpoint:ty, $item:ty) => {
        impl Endpoint for ListQuery<$endpoint> {
            const PATH: &'static str = <$endpoint>::PATH;
            const METHOD: HttpMethod = HttpMethod::Get;
            type Response = SiteResponse<$item>;

            fn build_path(&self) -> String {
                self.endpoint.build_path()
            }

            fn query_params(&self) -> Vec<(&'static str, String)> {
                self.params()
            }
        }
    };
    ($endpoint:ty, $item:ty, filter) => {
        list_query!($endpoint, $item);
        list_query!(@filter $endpoint);
    };
    (@filter $endpoint:ty) => {
        impl $endpoint {
            /// Apply a raw UniFi filter expression.
            #[must_use]
            pub fn filter(self, filter: impl Into<String>) -> ListQuery<Self> {
                self.page().filter(filter)
            }
        }

        impl ListQuery<$endpoint> {
            /// Apply a raw UniFi filter expression.
            #[must_use]
            pub fn filter(mut self, filter: impl Into<String>) -> Self {
                self.filter = Some(filter.into());
                self
            }
        }
    };
}

impl crate::api::clients::GetClients {
    /// Wrap existing paging options so a filter can be added in any order.
    #[must_use]
    pub fn page(self) -> ListQuery<Self> {
        ListQuery {
            offset: self.offset,
            limit: self.limit,
            filter: None,
            endpoint: self,
        }
    }
}

list_query!(@endpoint crate::api::clients::GetClients, crate::models::Client);
list_query!(@filter crate::api::clients::GetClients);
list_query!(
    crate::api::clients::GetClientConnections,
    crate::models::client::ClientConnection,
    filter
);
list_query!(GetWans, Wan);
list_query!(GetVpnServers, VpnServer, filter);
list_query!(GetVpnTunnels, VpnTunnel, filter);
list_query!(GetRadiusProfiles, RadiusProfile, filter);
list_query!(GetDeviceTags, DeviceTag, filter);
list_query!(GetDpiCategories, DpiCategory, filter);
list_query!(GetDpiApplications, DpiApplication, filter);
list_query!(GetCountries, Country, filter);
list_query!(crate::api::sites::GetSites, crate::models::Site, filter);
list_query!(
    crate::api::acl::GetAclRules,
    crate::api::acl::AclRule,
    filter
);
list_query!(
    crate::api::dns::GetDnsPolicies,
    crate::api::dns::DnsPolicy,
    filter
);
list_query!(
    crate::api::traffic::GetTrafficLists,
    crate::api::traffic::TrafficList,
    filter
);
list_query!(
    crate::api::wifi::GetWifiBroadcasts,
    crate::models::WifiBroadcast,
    filter
);

// ============================================================================
// WAN Resources
// ============================================================================

/// WAN interface configuration.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Wan {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub interface_type: Option<String>,
    #[serde(default)]
    pub ip_address: Option<String>,
    #[serde(default)]
    pub gateway: Option<String>,
}

/// Fetch all WAN interfaces for a specific site.
/// Endpoint: GET /v1/sites/{siteId}/wans
#[derive(Debug, Clone)]
pub struct GetWans {
    pub site_id: String,
}

impl GetWans {
    pub fn new(site_id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
        }
    }
}

impl Endpoint for GetWans {
    const PATH: &'static str = "sites/{site_id}/wans";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = SiteResponse<Wan>;

    fn build_path(&self) -> String {
        format!("sites/{}/wans", encode_id(&self.site_id))
    }
}

// ============================================================================
// VPN Resources
// ============================================================================

/// VPN connection status.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum VpnStatus {
    Connected,
    Disconnected,
    Connecting,
    Error,
    #[serde(other)]
    Unknown,
}

/// VPN server configuration.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct VpnServer {
    /// Who created the resource.
    #[serde(default)]
    pub metadata: Option<EntityMetadata>,
    pub id: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub enabled: bool,
    /// Server protocol, including L2TP, OPENVPN, PPTP, UID and WIREGUARD.
    #[serde(default, rename = "type", alias = "vpnType")]
    pub vpn_type: Option<String>,
    #[serde(default)]
    pub status: Option<VpnStatus>,
}

/// Fetch all VPN servers for a specific site.
/// Endpoint: GET /v1/sites/{siteId}/vpn/servers
///
/// Use `.filter()` with `type`, `id`, `name`, `enabled`, or `metadata.origin`.
#[derive(Debug, Clone)]
pub struct GetVpnServers {
    pub site_id: String,
}

impl GetVpnServers {
    pub fn new(site_id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
        }
    }
}

impl Endpoint for GetVpnServers {
    const PATH: &'static str = "sites/{site_id}/vpn/servers";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = SiteResponse<VpnServer>;

    fn build_path(&self) -> String {
        format!("sites/{}/vpn/servers", encode_id(&self.site_id))
    }
}

/// Origin of a VPN tunnel, including the source of derived tunnels.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct VpnTunnelMetadata {
    /// Controller-reported origin.
    pub origin: Origin,
    /// Derived tunnels can be provisioned by SD-WAN (`SDWAN`).
    #[serde(default)]
    pub source: Option<String>,
}

/// Site-to-site VPN tunnel.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct VpnTunnel {
    /// Tunnel protocol, including IPSEC, OPENVPN and WIREGUARD.
    #[serde(default, rename = "type", alias = "vpnType")]
    pub vpn_type: Option<String>,
    /// Tunnel origin and source.
    #[serde(default)]
    pub metadata: Option<VpnTunnelMetadata>,
    pub id: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub status: Option<VpnStatus>,
    #[serde(default)]
    pub remote_host: Option<String>,
}

/// Fetch all site-to-site VPN tunnels for a specific site.
/// Endpoint: GET /v1/sites/{siteId}/vpn/site-to-site-tunnels
///
/// Use `.filter()` with `type`, `id`, `name`, `metadata.origin`, or `metadata.source`.
#[derive(Debug, Clone)]
pub struct GetVpnTunnels {
    pub site_id: String,
}

impl GetVpnTunnels {
    pub fn new(site_id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
        }
    }
}

impl Endpoint for GetVpnTunnels {
    const PATH: &'static str = "sites/{site_id}/vpn/site-to-site-tunnels";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = SiteResponse<VpnTunnel>;

    fn build_path(&self) -> String {
        format!(
            "sites/{}/vpn/site-to-site-tunnels",
            encode_id(&self.site_id)
        )
    }
}

// ============================================================================
// RADIUS Resources
// ============================================================================

/// RADIUS profile configuration.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RadiusProfile {
    /// Who created the resource.
    #[serde(default)]
    pub metadata: Option<EntityMetadata>,
    pub id: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub ip_address: Option<String>,
    #[serde(default)]
    pub port: Option<u16>,
}

/// Fetch all RADIUS profiles for a specific site.
/// Endpoint: GET /v1/sites/{siteId}/radius/profiles
///
/// Use `.filter()` with `id`, `name`, or `metadata.origin`.
#[derive(Debug, Clone)]
pub struct GetRadiusProfiles {
    pub site_id: String,
}

impl GetRadiusProfiles {
    pub fn new(site_id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
        }
    }
}

impl Endpoint for GetRadiusProfiles {
    const PATH: &'static str = "sites/{site_id}/radius/profiles";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = SiteResponse<RadiusProfile>;

    fn build_path(&self) -> String {
        format!("sites/{}/radius/profiles", encode_id(&self.site_id))
    }
}

// ============================================================================
// Device Tags
// ============================================================================

/// Device tag for grouping devices.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DeviceTag {
    /// Who created the resource.
    #[serde(default)]
    pub metadata: Option<EntityMetadata>,
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub device_ids: Vec<String>,
}

/// Fetch all device tags for a specific site.
/// Endpoint: GET /v1/sites/{siteId}/device-tags
///
/// Use `.filter()` with `id`, `name`, or `deviceIds`.
#[derive(Debug, Clone)]
pub struct GetDeviceTags {
    pub site_id: String,
}

impl GetDeviceTags {
    pub fn new(site_id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
        }
    }
}

impl Endpoint for GetDeviceTags {
    const PATH: &'static str = "sites/{site_id}/device-tags";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = SiteResponse<DeviceTag>;

    fn build_path(&self) -> String {
        format!("sites/{}/device-tags", encode_id(&self.site_id))
    }
}

// ============================================================================
// DPI (Deep Packet Inspection)
// ============================================================================

fn deserialize_dpi_id<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<String, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Id {
        Number(i32),
        Text(String),
    }

    Ok(match Id::deserialize(deserializer)? {
        Id::Number(id) => id.to_string(),
        Id::Text(id) => id,
    })
}

/// DPI application category.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DpiCategory {
    #[serde(deserialize_with = "deserialize_dpi_id")]
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub applications: Vec<String>,
}

/// Fetch all DPI categories.
/// Endpoint: GET /v1/dpi/categories
///
/// Use `.filter()` with `id` or `name`.
#[derive(Debug, Clone, Default)]
pub struct GetDpiCategories;

impl GetDpiCategories {
    /// Start a request with the controller's default paging and no filter.
    pub fn new() -> Self {
        Self
    }
}

impl Endpoint for GetDpiCategories {
    const PATH: &'static str = "dpi/categories";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = SiteResponse<DpiCategory>;
}

/// DPI application.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DpiApplication {
    #[serde(deserialize_with = "deserialize_dpi_id")]
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub category_id: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
}

/// Fetch all DPI applications.
/// Endpoint: GET /v1/dpi/applications
///
/// Use `.filter()` with `id` or `name`.
#[derive(Debug, Clone, Default)]
pub struct GetDpiApplications;

impl GetDpiApplications {
    /// Start a request with the controller's default paging and no filter.
    pub fn new() -> Self {
        Self
    }
}

impl Endpoint for GetDpiApplications {
    const PATH: &'static str = "dpi/applications";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = SiteResponse<DpiApplication>;
}

// ============================================================================
// Countries
// ============================================================================

/// Country reference data.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Country {
    pub code: String,
    pub name: String,
}

/// Fetch all available countries.
/// Endpoint: GET /v1/countries
///
/// Use `.filter()` with `code` or `name`.
#[derive(Debug, Clone, Default)]
pub struct GetCountries;

impl GetCountries {
    /// Start a request with the controller's default paging and no filter.
    pub fn new() -> Self {
        Self
    }
}

impl Endpoint for GetCountries {
    const PATH: &'static str = "countries";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = SiteResponse<Country>;
}
