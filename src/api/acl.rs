use crate::api::encode_id;
use crate::api::endpoint::{Endpoint, HttpMethod};
use crate::models::EntityMetadata;
use crate::response::{DeleteResponse, MutationResponse, SiteResponse};
use serde::{Deserialize, Serialize};
use serde_json::Value;

// The `Unknown` variants below exist only so that responses with new API
// values still parse. Serializing one fails, so it can never reach a request.

/// ACL rule action.
#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AclAction {
    Allow,
    Block,
    #[serde(other, skip_serializing)]
    Unknown,
}

/// Rule type (`type`) and the filters that only apply to that type.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AclRuleKind {
    /// Match IPv4 traffic. A `None` filter matches everything.
    #[serde(rename_all = "camelCase")]
    Ipv4 {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        source_filter: Option<IpAclEndpoint>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        destination_filter: Option<IpAclEndpoint>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        protocol_filter: Option<Vec<AclProtocol>>,
    },
    /// Match traffic by MAC address within one network.
    #[serde(rename_all = "camelCase")]
    Mac {
        network_id_filter: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        source_filter: Option<MacAclEndpoint>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        destination_filter: Option<MacAclEndpoint>,
    },
    #[serde(other, skip_serializing)]
    Unknown,
}

/// Source or destination filter of an IPv4 ACL rule.
///
/// `port_filter` ports are 1 to 65535. `None` matches all ports.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum IpAclEndpoint {
    #[serde(rename_all = "camelCase")]
    IpAddressesOrSubnets {
        ip_addresses_or_subnets: Vec<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        port_filter: Option<Vec<u16>>,
    },
    #[serde(rename_all = "camelCase")]
    Networks {
        network_ids: Vec<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        port_filter: Option<Vec<u16>>,
    },
    #[serde(rename_all = "camelCase")]
    Ports { port_filter: Vec<u16> },
    #[serde(other, skip_serializing)]
    Unknown,
}

/// Source or destination filter of a MAC ACL rule.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MacAclEndpoint {
    /// `prefix_length` is 1 to 48. `None` matches full MAC addresses.
    #[serde(rename_all = "camelCase")]
    MacAddresses {
        mac_addresses: Vec<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        prefix_length: Option<u8>,
    },
    #[serde(other, skip_serializing)]
    Unknown,
}

/// Protocol matched by an IPv4 ACL rule.
#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AclProtocol {
    Tcp,
    Udp,
    #[serde(other, skip_serializing)]
    Unknown,
}

/// Switches that enforce an ACL rule.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AclDeviceFilter {
    #[serde(rename_all = "camelCase")]
    Devices { device_ids: Vec<String> },
    #[serde(other, skip_serializing)]
    Unknown,
}

/// ACL rule.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AclRule {
    pub id: String,
    pub name: String,
    pub action: AclAction,
    pub enabled: bool,
    /// Lower index has higher priority. Change it with [`ReorderAclRules`].
    pub index: u32,
    /// Rule type (`type`) and its filters.
    #[serde(flatten)]
    pub rule: AclRuleKind,
    /// Only user-defined rules can be changed, deleted, or reordered.
    pub metadata: EntityMetadata,
    #[serde(default)]
    pub description: Option<String>,
    /// `None` means every switch on the site enforces the rule.
    #[serde(default)]
    pub enforcing_device_filter: Option<AclDeviceFilter>,
}

/// Fetch all ACL rules for a specific site.
/// Endpoint: GET /v1/sites/{siteId}/acl-rules
///
/// Use `.filter()` with `type`, `id`, `enabled`, `name`, `description`, `action`,
/// `index`, `protocolFilter`, `networkId`, `enforcingDeviceFilter.deviceIds`,
/// `metadata.origin`, `sourceFilter.type`, `sourceFilter.ipAddressesOrSubnets`,
/// `sourceFilter.portFilter`, `sourceFilter.networkIds`, `sourceFilter.macAddresses`,
/// `sourceFilter.prefixLength`, `destinationFilter.type`,
/// `destinationFilter.ipAddressesOrSubnets`, `destinationFilter.portFilter`,
/// `destinationFilter.networkIds`, `destinationFilter.macAddresses`, or
/// `destinationFilter.prefixLength`.
#[derive(Debug, Clone)]
pub struct GetAclRules {
    pub site_id: String,
}

impl GetAclRules {
    pub fn new(site_id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
        }
    }
}

impl Endpoint for GetAclRules {
    const PATH: &'static str = "sites/{site_id}/acl-rules";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = SiteResponse<AclRule>;

    fn build_path(&self) -> String {
        format!("sites/{}/acl-rules", encode_id(&self.site_id))
    }
}

/// Fetch a specific ACL rule by ID within a site.
/// Endpoint: GET /v1/sites/{siteId}/acl-rules/{id}
#[derive(Debug, Clone)]
pub struct GetAclRule {
    pub site_id: String,
    pub id: String,
}

impl GetAclRule {
    pub fn new(site_id: impl Into<String>, id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
            id: id.into(),
        }
    }
}

impl Endpoint for GetAclRule {
    const PATH: &'static str = "sites/{site_id}/acl-rules/{id}";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = AclRule;

    fn build_path(&self) -> String {
        format!(
            "sites/{}/acl-rules/{}",
            encode_id(&self.site_id),
            encode_id(&self.id)
        )
    }
}

/// Request body for creating or updating an ACL rule.
///
/// `enabled` is always sent and defaults to `true`. Use [`ReorderAclRules`]
/// to set the order on current controllers.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AclRuleRequest {
    /// Legacy ordering hint. Ignored by current controllers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub index: Option<u32>,
    pub name: String,
    pub action: AclAction,
    pub enabled: bool,
    /// Rule type (`type`) and its filters.
    #[serde(flatten)]
    pub rule: AclRuleKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enforcing_device_filter: Option<AclDeviceFilter>,
}

impl AclRuleRequest {
    /// Start an enabled rule.
    pub fn new(name: impl Into<String>, action: AclAction, rule: AclRuleKind) -> Self {
        Self {
            name: name.into(),
            action,
            enabled: true,
            index: None,
            rule,
            description: None,
            enforcing_device_filter: None,
        }
    }

    /// Send the deprecated index field for compatibility with older controllers.
    #[must_use]
    pub fn index(mut self, index: u32) -> Self {
        self.index = Some(index);
        self
    }

    /// Default: `true`.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Enforce the rule only on these switches. Default: every switch.
    #[must_use]
    pub fn enforcing_device_filter(mut self, filter: AclDeviceFilter) -> Self {
        self.enforcing_device_filter = Some(filter);
        self
    }
}

/// Create a new ACL rule within a site.
/// Endpoint: POST /v1/sites/{siteId}/acl-rules
#[derive(Debug, Clone)]
pub struct CreateAclRule {
    pub site_id: String,
    pub request: AclRuleRequest,
}

impl CreateAclRule {
    pub fn new(site_id: impl Into<String>, request: AclRuleRequest) -> Self {
        Self {
            site_id: site_id.into(),
            request,
        }
    }
}

impl Endpoint for CreateAclRule {
    const PATH: &'static str = "sites/{site_id}/acl-rules";
    const METHOD: HttpMethod = HttpMethod::Post;
    type Response = MutationResponse<AclRule>;

    fn build_path(&self) -> String {
        format!("sites/{}/acl-rules", encode_id(&self.site_id))
    }

    fn request_body(&self) -> Result<Option<Value>, serde_json::Error> {
        Ok(Some(serde_json::to_value(&self.request)?))
    }
}

/// Update an existing ACL rule within a site.
/// Endpoint: PUT /v1/sites/{siteId}/acl-rules/{id}
#[derive(Debug, Clone)]
pub struct UpdateAclRule {
    pub site_id: String,
    pub id: String,
    pub request: AclRuleRequest,
}

impl UpdateAclRule {
    pub fn new(site_id: impl Into<String>, id: impl Into<String>, request: AclRuleRequest) -> Self {
        Self {
            site_id: site_id.into(),
            id: id.into(),
            request,
        }
    }
}

impl Endpoint for UpdateAclRule {
    const PATH: &'static str = "sites/{site_id}/acl-rules/{id}";
    const METHOD: HttpMethod = HttpMethod::Put;
    type Response = MutationResponse<AclRule>;

    fn build_path(&self) -> String {
        format!(
            "sites/{}/acl-rules/{}",
            encode_id(&self.site_id),
            encode_id(&self.id)
        )
    }

    fn request_body(&self) -> Result<Option<Value>, serde_json::Error> {
        Ok(Some(serde_json::to_value(&self.request)?))
    }
}

/// Delete an ACL rule within a site.
/// Endpoint: DELETE /v1/sites/{siteId}/acl-rules/{id}
#[derive(Debug, Clone)]
pub struct DeleteAclRule {
    pub site_id: String,
    pub id: String,
}

impl DeleteAclRule {
    pub fn new(site_id: impl Into<String>, id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
            id: id.into(),
        }
    }
}

impl Endpoint for DeleteAclRule {
    const PATH: &'static str = "sites/{site_id}/acl-rules/{id}";
    const METHOD: HttpMethod = HttpMethod::Delete;
    type Response = DeleteResponse;

    fn build_path(&self) -> String {
        format!(
            "sites/{}/acl-rules/{}",
            encode_id(&self.site_id),
            encode_id(&self.id)
        )
    }
}

/// Fetch the order of user-defined ACL rules.
/// Endpoint: GET /v1/sites/{siteId}/acl-rules/ordering
#[derive(Debug, Clone)]
pub struct GetAclRuleOrdering {
    pub site_id: String,
}

impl GetAclRuleOrdering {
    pub fn new(site_id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
        }
    }
}

impl Endpoint for GetAclRuleOrdering {
    const PATH: &'static str = "sites/{site_id}/acl-rules/ordering";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = AclRuleOrdering;

    fn build_path(&self) -> String {
        format!("sites/{}/acl-rules/ordering", encode_id(&self.site_id))
    }
}

/// Reorder ACL rules within a site.
/// Endpoint: PUT /v1/sites/{siteId}/acl-rules/ordering
#[derive(Debug, Clone)]
pub struct ReorderAclRules {
    pub site_id: String,
    pub rule_ids: Vec<String>,
}

impl ReorderAclRules {
    pub fn new(site_id: impl Into<String>, rule_ids: Vec<String>) -> Self {
        Self {
            site_id: site_id.into(),
            rule_ids,
        }
    }
}

/// The order of user-defined ACL rules.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AclRuleOrdering {
    pub ordered_acl_rule_ids: Vec<String>,
}

impl Endpoint for ReorderAclRules {
    const PATH: &'static str = "sites/{site_id}/acl-rules/ordering";
    const METHOD: HttpMethod = HttpMethod::Put;
    type Response = AclRuleOrdering;

    fn build_path(&self) -> String {
        format!("sites/{}/acl-rules/ordering", encode_id(&self.site_id))
    }

    fn request_body(&self) -> Result<Option<Value>, serde_json::Error> {
        Ok(Some(
            serde_json::json!({ "orderedAclRuleIds": self.rule_ids }),
        ))
    }
}
