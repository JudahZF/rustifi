use crate::api::encode_id;
use crate::api::endpoint::{Endpoint, HttpMethod};
use crate::response::{DeleteResponse, MutationResponse, SiteResponse};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::net::Ipv4Addr;

/// What manages a network.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Management {
    Unmanaged,
    Gateway,
    Switch,
    #[serde(other)]
    Unknown,
}

/// Who created a network.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Origin {
    UserDefined,
    SystemDefined,
    Orchestrated,
    #[serde(other)]
    Unknown,
}

/// Network metadata.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq, Hash)]
pub struct NetworkMetadata {
    pub origin: Origin,
}

/// IPv4 settings of a gateway- or switch-managed network.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Ipv4Configuration {
    pub host_ip_address: Ipv4Addr,
    /// 8 to 30.
    pub prefix_length: u8,
    /// Grow the subnet with the number of active DHCP leases.
    pub auto_scale_enabled: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub additional_host_ip_subnets: Option<Vec<String>>,
    /// The spec's "Gateway Managed IPv4 DHCP Configuration" or "Switch Managed
    /// IPv4 DHCP Configuration" object, as raw JSON. `None` means no DHCP.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dhcp_configuration: Option<Value>,
    /// Gateway networks only. Raw "WAN NAT Outbound Configuration" objects.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nat_outbound_ip_address_configuration: Option<Vec<Value>>,
}

impl Ipv4Configuration {
    /// A static subnet with no DHCP and auto-scaling off.
    pub fn new(host_ip_address: Ipv4Addr, prefix_length: u8) -> Self {
        Self {
            host_ip_address,
            prefix_length,
            auto_scale_enabled: false,
            additional_host_ip_subnets: None,
            dhcp_configuration: None,
            nat_outbound_ip_address_configuration: None,
        }
    }
}

/// DHCP guarding: only the listed DHCP servers may answer on the network.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DhcpGuarding {
    pub trusted_dhcp_server_ip_addresses: Vec<Ipv4Addr>,
}

/// Network resource from the UniFi API.
///
/// The list endpoint returns the common fields and `zone_id` or `device_id`.
/// Get, create, and update also return the management-specific settings.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Network {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    /// The site's default network.
    pub default: bool,
    pub vlan_id: u16,
    pub management: Management,
    pub metadata: NetworkMetadata,
    /// Firewall zone. Gateway networks only.
    #[serde(default)]
    pub zone_id: Option<String>,
    /// Managing switch. Switch networks only.
    #[serde(default)]
    pub device_id: Option<String>,
    #[serde(default)]
    pub dhcp_guarding: Option<DhcpGuarding>,
    #[serde(default)]
    pub ipv4_configuration: Option<Ipv4Configuration>,
    /// Gateway networks only. The spec's "Network IPv6 Configuration" object,
    /// as raw JSON.
    #[serde(default)]
    pub ipv6_configuration: Option<Value>,
    #[serde(default)]
    pub internet_access_enabled: Option<bool>,
    #[serde(default)]
    pub isolation_enabled: Option<bool>,
    #[serde(default)]
    pub cellular_backup_enabled: Option<bool>,
    #[serde(default)]
    pub mdns_forwarding_enabled: Option<bool>,
}

/// Fetch all networks for a specific site.
/// Endpoint: GET /v1/sites/{siteId}/networks
#[derive(Debug, Clone)]
pub struct GetNetworks {
    pub site_id: String,
}

impl GetNetworks {
    pub fn new(site_id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
        }
    }
}

impl Endpoint for GetNetworks {
    const PATH: &'static str = "sites/{site_id}/networks";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = SiteResponse<Network>;

    fn build_path(&self) -> String {
        format!("sites/{}/networks", encode_id(&self.site_id))
    }
}

/// Fetch a specific network by ID within a site.
/// Endpoint: GET /v1/sites/{siteId}/networks/{id}
#[derive(Debug, Clone)]
pub struct GetNetwork {
    pub site_id: String,
    pub id: String,
}

impl GetNetwork {
    pub fn new(site_id: impl Into<String>, id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
            id: id.into(),
        }
    }
}

impl Endpoint for GetNetwork {
    const PATH: &'static str = "sites/{site_id}/networks/{id}";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = Network;

    fn build_path(&self) -> String {
        format!(
            "sites/{}/networks/{}",
            encode_id(&self.site_id),
            encode_id(&self.id)
        )
    }
}

/// What manages a new network (`management`), and its settings.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(tag = "management", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum NetworkManagement {
    /// A VLAN with no gateway or switch interface.
    Unmanaged,
    Gateway(GatewayNetwork),
    Switch(SwitchNetwork),
}

/// Settings for a gateway-managed network.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GatewayNetwork {
    pub ipv4_configuration: Ipv4Configuration,
    pub internet_access_enabled: bool,
    /// Isolate the network from all other networks.
    pub isolation_enabled: bool,
    /// Use cellular data when the WAN connections are down.
    pub cellular_backup_enabled: bool,
    /// `None` uses the site mDNS setting.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mdns_forwarding_enabled: Option<bool>,
    /// Firewall zone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zone_id: Option<String>,
    /// The spec's "Network IPv6 Configuration" object, as raw JSON. `None`
    /// leaves IPv6 unconfigured.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ipv6_configuration: Option<Value>,
}

impl GatewayNetwork {
    /// Internet access on; isolation and cellular backup off.
    pub fn new(ipv4_configuration: Ipv4Configuration) -> Self {
        Self {
            ipv4_configuration,
            internet_access_enabled: true,
            isolation_enabled: false,
            cellular_backup_enabled: false,
            mdns_forwarding_enabled: None,
            zone_id: None,
            ipv6_configuration: None,
        }
    }
}

/// Settings for a network managed by an L3 switch.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SwitchNetwork {
    /// The managing switch.
    pub device_id: String,
    pub ipv4_configuration: Ipv4Configuration,
    pub isolation_enabled: bool,
    pub cellular_backup_enabled: bool,
}

impl SwitchNetwork {
    /// Isolation and cellular backup off.
    pub fn new(device_id: impl Into<String>, ipv4_configuration: Ipv4Configuration) -> Self {
        Self {
            device_id: device_id.into(),
            ipv4_configuration,
            isolation_enabled: false,
            cellular_backup_enabled: false,
        }
    }
}

/// Request body for creating or updating a network.
///
/// `enabled` is always sent and defaults to `true`. Updates use `PUT`, which
/// replaces the whole network.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct NetworkRequest {
    pub name: String,
    /// 1 for the default network, 2 to 4009 for others.
    pub vlan_id: u16,
    pub enabled: bool,
    #[serde(flatten)]
    pub management: NetworkManagement,
    /// `None` turns DHCP guarding off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dhcp_guarding: Option<DhcpGuarding>,
}

impl NetworkRequest {
    /// Start an enabled network.
    pub fn new(name: impl Into<String>, vlan_id: u16, management: NetworkManagement) -> Self {
        Self {
            name: name.into(),
            vlan_id,
            enabled: true,
            management,
            dhcp_guarding: None,
        }
    }

    /// Default: `true`.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    #[must_use]
    pub fn dhcp_guarding(mut self, dhcp_guarding: DhcpGuarding) -> Self {
        self.dhcp_guarding = Some(dhcp_guarding);
        self
    }
}

/// Create a new network within a site.
/// Endpoint: POST /v1/sites/{siteId}/networks
#[derive(Debug, Clone)]
pub struct CreateNetwork {
    pub site_id: String,
    pub request: NetworkRequest,
}

impl CreateNetwork {
    pub fn new(site_id: impl Into<String>, request: NetworkRequest) -> Self {
        Self {
            site_id: site_id.into(),
            request,
        }
    }
}

impl Endpoint for CreateNetwork {
    const PATH: &'static str = "sites/{site_id}/networks";
    const METHOD: HttpMethod = HttpMethod::Post;
    type Response = MutationResponse<Network>;

    fn build_path(&self) -> String {
        format!("sites/{}/networks", encode_id(&self.site_id))
    }

    fn request_body(&self) -> Result<Option<Value>, serde_json::Error> {
        Ok(Some(serde_json::to_value(&self.request)?))
    }
}

/// Update an existing network within a site.
/// Endpoint: PUT /v1/sites/{siteId}/networks/{id}
#[derive(Debug, Clone)]
pub struct UpdateNetwork {
    pub site_id: String,
    pub id: String,
    pub request: NetworkRequest,
}

impl UpdateNetwork {
    pub fn new(site_id: impl Into<String>, id: impl Into<String>, request: NetworkRequest) -> Self {
        Self {
            site_id: site_id.into(),
            id: id.into(),
            request,
        }
    }
}

impl Endpoint for UpdateNetwork {
    const PATH: &'static str = "sites/{site_id}/networks/{id}";
    const METHOD: HttpMethod = HttpMethod::Put;
    type Response = MutationResponse<Network>;

    fn build_path(&self) -> String {
        format!(
            "sites/{}/networks/{}",
            encode_id(&self.site_id),
            encode_id(&self.id)
        )
    }

    fn request_body(&self) -> Result<Option<Value>, serde_json::Error> {
        Ok(Some(serde_json::to_value(&self.request)?))
    }
}

/// Delete a network within a site.
/// Endpoint: DELETE /v1/sites/{siteId}/networks/{id}
#[derive(Debug, Clone)]
pub struct DeleteNetwork {
    pub site_id: String,
    pub id: String,
}

impl DeleteNetwork {
    pub fn new(site_id: impl Into<String>, id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
            id: id.into(),
        }
    }
}

impl Endpoint for DeleteNetwork {
    const PATH: &'static str = "sites/{site_id}/networks/{id}";
    const METHOD: HttpMethod = HttpMethod::Delete;
    type Response = DeleteResponse;

    fn build_path(&self) -> String {
        format!(
            "sites/{}/networks/{}",
            encode_id(&self.site_id),
            encode_id(&self.id)
        )
    }
}
