use crate::api::devices::page_params;
use crate::api::encode_id;
use crate::api::endpoint::{Endpoint, HttpMethod};
use crate::models::firewall::{
    ConnectionState, FirewallAction, FirewallPolicy, FirewallZone, FirewallZoneMatch,
    IpProtocolScope, IpVersion, IpsecFilter,
};
use crate::response::{DeleteResponse, MutationResponse, SiteResponse};
use serde::{Deserialize, Serialize};
use serde_json::Value;

// ============================================================================
// Firewall Zones
// ============================================================================

/// Fetch all firewall zones for a specific site.
/// Endpoint: GET /v1/sites/{siteId}/firewall/zones
#[derive(Debug, Clone)]
pub struct GetFirewallZones {
    pub site_id: String,
    pub offset: Option<usize>,
    /// Page size, at most 200. The controller defaults to 25.
    pub limit: Option<usize>,
    /// Filter expression, e.g. `name.like('guest*')`.
    pub filter: Option<String>,
}

impl GetFirewallZones {
    pub fn new(site_id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
            offset: None,
            limit: None,
            filter: None,
        }
    }

    /// Set the page offset.
    #[must_use]
    pub fn offset(mut self, offset: usize) -> Self {
        self.offset = Some(offset);
        self
    }

    /// Set the page size, at most 200.
    #[must_use]
    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Set a filter expression, e.g. `name.like('guest*')`.
    #[must_use]
    pub fn filter(mut self, filter: impl Into<String>) -> Self {
        self.filter = Some(filter.into());
        self
    }
}

impl Endpoint for GetFirewallZones {
    const PATH: &'static str = "sites/{site_id}/firewall/zones";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = SiteResponse<FirewallZone>;

    fn build_path(&self) -> String {
        format!("sites/{}/firewall/zones", encode_id(&self.site_id))
    }

    fn query_params(&self) -> Vec<(&'static str, String)> {
        page_params(self.offset, self.limit, self.filter.as_deref())
    }
}

/// Fetch a specific firewall zone by ID within a site.
/// Endpoint: GET /v1/sites/{siteId}/firewall/zones/{id}
#[derive(Debug, Clone)]
pub struct GetFirewallZone {
    pub site_id: String,
    pub id: String,
}

impl GetFirewallZone {
    pub fn new(site_id: impl Into<String>, id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
            id: id.into(),
        }
    }
}

impl Endpoint for GetFirewallZone {
    const PATH: &'static str = "sites/{site_id}/firewall/zones/{id}";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = FirewallZone;

    fn build_path(&self) -> String {
        format!(
            "sites/{}/firewall/zones/{}",
            encode_id(&self.site_id),
            encode_id(&self.id)
        )
    }
}

/// Request body for creating or updating a firewall zone.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FirewallZoneRequest {
    pub name: String,
    /// Networks in the zone. May be empty.
    pub network_ids: Vec<String>,
}

impl FirewallZoneRequest {
    pub fn new(name: impl Into<String>, network_ids: Vec<String>) -> Self {
        Self {
            name: name.into(),
            network_ids,
        }
    }
}

/// Create a new firewall zone within a site.
/// Endpoint: POST /v1/sites/{siteId}/firewall/zones
#[derive(Debug, Clone)]
pub struct CreateFirewallZone {
    pub site_id: String,
    pub request: FirewallZoneRequest,
}

impl CreateFirewallZone {
    pub fn new(site_id: impl Into<String>, request: FirewallZoneRequest) -> Self {
        Self {
            site_id: site_id.into(),
            request,
        }
    }
}

impl Endpoint for CreateFirewallZone {
    const PATH: &'static str = "sites/{site_id}/firewall/zones";
    const METHOD: HttpMethod = HttpMethod::Post;
    type Response = MutationResponse<FirewallZone>;

    fn build_path(&self) -> String {
        format!("sites/{}/firewall/zones", encode_id(&self.site_id))
    }

    fn request_body(&self) -> Result<Option<Value>, serde_json::Error> {
        Ok(Some(serde_json::to_value(&self.request)?))
    }
}

/// Update an existing firewall zone within a site.
/// Endpoint: PUT /v1/sites/{siteId}/firewall/zones/{id}
#[derive(Debug, Clone)]
pub struct UpdateFirewallZone {
    pub site_id: String,
    pub id: String,
    pub request: FirewallZoneRequest,
}

impl UpdateFirewallZone {
    pub fn new(
        site_id: impl Into<String>,
        id: impl Into<String>,
        request: FirewallZoneRequest,
    ) -> Self {
        Self {
            site_id: site_id.into(),
            id: id.into(),
            request,
        }
    }
}

impl Endpoint for UpdateFirewallZone {
    const PATH: &'static str = "sites/{site_id}/firewall/zones/{id}";
    const METHOD: HttpMethod = HttpMethod::Put;
    type Response = MutationResponse<FirewallZone>;

    fn build_path(&self) -> String {
        format!(
            "sites/{}/firewall/zones/{}",
            encode_id(&self.site_id),
            encode_id(&self.id)
        )
    }

    fn request_body(&self) -> Result<Option<Value>, serde_json::Error> {
        Ok(Some(serde_json::to_value(&self.request)?))
    }
}

/// Delete a firewall zone within a site.
/// Endpoint: DELETE /v1/sites/{siteId}/firewall/zones/{id}
#[derive(Debug, Clone)]
pub struct DeleteFirewallZone {
    pub site_id: String,
    pub id: String,
}

impl DeleteFirewallZone {
    pub fn new(site_id: impl Into<String>, id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
            id: id.into(),
        }
    }
}

impl Endpoint for DeleteFirewallZone {
    const PATH: &'static str = "sites/{site_id}/firewall/zones/{id}";
    const METHOD: HttpMethod = HttpMethod::Delete;
    type Response = DeleteResponse;

    fn build_path(&self) -> String {
        format!(
            "sites/{}/firewall/zones/{}",
            encode_id(&self.site_id),
            encode_id(&self.id)
        )
    }
}

// ============================================================================
// Firewall Policies
// ============================================================================

/// Fetch all firewall policies for a specific site.
/// Endpoint: GET /v1/sites/{siteId}/firewall/policies
#[derive(Debug, Clone)]
pub struct GetFirewallPolicies {
    pub site_id: String,
    pub offset: Option<usize>,
    /// Page size, at most 200. The controller defaults to 25.
    pub limit: Option<usize>,
    /// Filter expression, e.g. `metadata.origin.eq('USER_DEFINED')`.
    pub filter: Option<String>,
}

impl GetFirewallPolicies {
    pub fn new(site_id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
            offset: None,
            limit: None,
            filter: None,
        }
    }

    /// Set the page offset.
    #[must_use]
    pub fn offset(mut self, offset: usize) -> Self {
        self.offset = Some(offset);
        self
    }

    /// Set the page size, at most 200.
    #[must_use]
    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Set a filter expression, e.g. `metadata.origin.eq('USER_DEFINED')`.
    #[must_use]
    pub fn filter(mut self, filter: impl Into<String>) -> Self {
        self.filter = Some(filter.into());
        self
    }
}

impl Endpoint for GetFirewallPolicies {
    const PATH: &'static str = "sites/{site_id}/firewall/policies";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = SiteResponse<FirewallPolicy>;

    fn build_path(&self) -> String {
        format!("sites/{}/firewall/policies", encode_id(&self.site_id))
    }

    fn query_params(&self) -> Vec<(&'static str, String)> {
        page_params(self.offset, self.limit, self.filter.as_deref())
    }
}

/// Fetch a specific firewall policy by ID within a site.
/// Endpoint: GET /v1/sites/{siteId}/firewall/policies/{id}
#[derive(Debug, Clone)]
pub struct GetFirewallPolicy {
    pub site_id: String,
    pub id: String,
}

impl GetFirewallPolicy {
    pub fn new(site_id: impl Into<String>, id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
            id: id.into(),
        }
    }
}

impl Endpoint for GetFirewallPolicy {
    const PATH: &'static str = "sites/{site_id}/firewall/policies/{id}";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = FirewallPolicy;

    fn build_path(&self) -> String {
        format!(
            "sites/{}/firewall/policies/{}",
            encode_id(&self.site_id),
            encode_id(&self.id)
        )
    }
}

/// Request body for creating or updating a firewall policy.
///
/// `new` takes the fields that have no safe default. The other required
/// fields are always sent with the default shown on their builder methods.
/// Updates use `PUT`, which replaces the whole policy. Change the policy order
/// with [`ReorderFirewallPolicies`].
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FirewallPolicyRequest {
    pub name: String,
    pub action: FirewallAction,
    pub source: FirewallZoneMatch,
    pub destination: FirewallZoneMatch,
    pub enabled: bool,
    pub ip_protocol_scope: IpProtocolScope,
    pub logging_enabled: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_state_filter: Option<Vec<ConnectionState>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ipsec_filter: Option<IpsecFilter>,
    /// The controller treats `None` as `true`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_flow_enabled: Option<bool>,
    /// The spec's "Firewall schedule" object, as raw JSON. `None` means always.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schedule: Option<Value>,
}

impl FirewallPolicyRequest {
    /// Start an enabled policy for traffic from `source` to `destination`.
    pub fn new(
        name: impl Into<String>,
        action: FirewallAction,
        source: FirewallZoneMatch,
        destination: FirewallZoneMatch,
    ) -> Self {
        Self {
            name: name.into(),
            action,
            source,
            destination,
            enabled: true,
            ip_protocol_scope: IpProtocolScope::new(IpVersion::Ipv4AndIpv6),
            logging_enabled: false,
            description: None,
            connection_state_filter: None,
            ipsec_filter: None,
            report_flow_enabled: None,
            schedule: None,
        }
    }

    /// Default: `true`.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Default: IPv4 and IPv6, all protocols.
    #[must_use]
    pub fn ip_protocol_scope(mut self, scope: IpProtocolScope) -> Self {
        self.ip_protocol_scope = scope;
        self
    }

    /// Send matches to the remote syslog server. Default: `false`.
    #[must_use]
    pub fn logging_enabled(mut self, enabled: bool) -> Self {
        self.logging_enabled = enabled;
        self
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Match only these connection states.
    #[must_use]
    pub fn connection_state_filter(mut self, states: Vec<ConnectionState>) -> Self {
        self.connection_state_filter = Some(states);
        self
    }

    #[must_use]
    pub fn ipsec_filter(mut self, filter: IpsecFilter) -> Self {
        self.ipsec_filter = Some(filter);
        self
    }

    /// Report matches in Insights Flows.
    #[must_use]
    pub fn report_flow_enabled(mut self, enabled: bool) -> Self {
        self.report_flow_enabled = Some(enabled);
        self
    }

    /// Set a raw "Firewall schedule" object.
    #[must_use]
    pub fn schedule(mut self, schedule: Value) -> Self {
        self.schedule = Some(schedule);
        self
    }
}

/// Create a new firewall policy within a site.
/// Endpoint: POST /v1/sites/{siteId}/firewall/policies
#[derive(Debug, Clone)]
pub struct CreateFirewallPolicy {
    pub site_id: String,
    pub request: FirewallPolicyRequest,
}

impl CreateFirewallPolicy {
    pub fn new(site_id: impl Into<String>, request: FirewallPolicyRequest) -> Self {
        Self {
            site_id: site_id.into(),
            request,
        }
    }
}

impl Endpoint for CreateFirewallPolicy {
    const PATH: &'static str = "sites/{site_id}/firewall/policies";
    const METHOD: HttpMethod = HttpMethod::Post;
    type Response = MutationResponse<FirewallPolicy>;

    fn build_path(&self) -> String {
        format!("sites/{}/firewall/policies", encode_id(&self.site_id))
    }

    fn request_body(&self) -> Result<Option<Value>, serde_json::Error> {
        Ok(Some(serde_json::to_value(&self.request)?))
    }
}

/// Update an existing firewall policy within a site.
/// Endpoint: PUT /v1/sites/{siteId}/firewall/policies/{id}
#[derive(Debug, Clone)]
pub struct UpdateFirewallPolicy {
    pub site_id: String,
    pub id: String,
    pub request: FirewallPolicyRequest,
}

impl UpdateFirewallPolicy {
    pub fn new(
        site_id: impl Into<String>,
        id: impl Into<String>,
        request: FirewallPolicyRequest,
    ) -> Self {
        Self {
            site_id: site_id.into(),
            id: id.into(),
            request,
        }
    }
}

impl Endpoint for UpdateFirewallPolicy {
    const PATH: &'static str = "sites/{site_id}/firewall/policies/{id}";
    const METHOD: HttpMethod = HttpMethod::Put;
    type Response = MutationResponse<FirewallPolicy>;

    fn build_path(&self) -> String {
        format!(
            "sites/{}/firewall/policies/{}",
            encode_id(&self.site_id),
            encode_id(&self.id)
        )
    }

    fn request_body(&self) -> Result<Option<Value>, serde_json::Error> {
        Ok(Some(serde_json::to_value(&self.request)?))
    }
}

/// Request body for patching a firewall policy.
///
/// Fields left as `None` are not sent and keep their current value. To change
/// anything else, use [`UpdateFirewallPolicy`].
#[derive(Debug, Clone, Copy, Default, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FirewallPolicyPatch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logging_enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_flow_enabled: Option<bool>,
}

impl FirewallPolicyPatch {
    /// Start an empty patch.
    pub fn new() -> Self {
        Self::default()
    }

    /// Send matches to the remote syslog server.
    #[must_use]
    pub fn logging_enabled(mut self, enabled: bool) -> Self {
        self.logging_enabled = Some(enabled);
        self
    }

    /// Report matches in Insights Flows. The controller ignores this for the
    /// predefined Allow Return Traffic policies and the predefined policies
    /// that allow only multicast or IPv6 neighbor discovery traffic.
    #[must_use]
    pub fn report_flow_enabled(mut self, enabled: bool) -> Self {
        self.report_flow_enabled = Some(enabled);
        self
    }
}

/// Change the logging settings of a firewall policy.
/// Endpoint: PATCH /v1/sites/{siteId}/firewall/policies/{id}
#[derive(Debug, Clone)]
pub struct PatchFirewallPolicy {
    pub site_id: String,
    pub id: String,
    pub patch: FirewallPolicyPatch,
}

impl PatchFirewallPolicy {
    pub fn new(
        site_id: impl Into<String>,
        id: impl Into<String>,
        patch: FirewallPolicyPatch,
    ) -> Self {
        Self {
            site_id: site_id.into(),
            id: id.into(),
            patch,
        }
    }
}

impl Endpoint for PatchFirewallPolicy {
    const PATH: &'static str = "sites/{site_id}/firewall/policies/{id}";
    const METHOD: HttpMethod = HttpMethod::Patch;
    type Response = MutationResponse<FirewallPolicy>;

    fn build_path(&self) -> String {
        format!(
            "sites/{}/firewall/policies/{}",
            encode_id(&self.site_id),
            encode_id(&self.id)
        )
    }

    fn request_body(&self) -> Result<Option<Value>, serde_json::Error> {
        Ok(Some(serde_json::to_value(self.patch)?))
    }
}

/// Delete a firewall policy within a site.
/// Endpoint: DELETE /v1/sites/{siteId}/firewall/policies/{id}
#[derive(Debug, Clone)]
pub struct DeleteFirewallPolicy {
    pub site_id: String,
    pub id: String,
}

impl DeleteFirewallPolicy {
    pub fn new(site_id: impl Into<String>, id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
            id: id.into(),
        }
    }
}

impl Endpoint for DeleteFirewallPolicy {
    const PATH: &'static str = "sites/{site_id}/firewall/policies/{id}";
    const METHOD: HttpMethod = HttpMethod::Delete;
    type Response = DeleteResponse;

    fn build_path(&self) -> String {
        format!(
            "sites/{}/firewall/policies/{}",
            encode_id(&self.site_id),
            encode_id(&self.id)
        )
    }
}

/// User-defined policy IDs on each side of the system-defined policies.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct OrderedFirewallPolicyIds {
    pub before_system_defined: Vec<String>,
    pub after_system_defined: Vec<String>,
}

/// Fetch the order of user-defined firewall policies for a source and
/// destination zone pair.
/// Endpoint: GET /v1/sites/{siteId}/firewall/policies/ordering
#[derive(Debug, Clone)]
pub struct GetFirewallPolicyOrdering {
    pub site_id: String,
    pub source_zone_id: String,
    pub destination_zone_id: String,
}

impl GetFirewallPolicyOrdering {
    pub fn new(
        site_id: impl Into<String>,
        source_zone_id: impl Into<String>,
        destination_zone_id: impl Into<String>,
    ) -> Self {
        Self {
            site_id: site_id.into(),
            source_zone_id: source_zone_id.into(),
            destination_zone_id: destination_zone_id.into(),
        }
    }
}

impl Endpoint for GetFirewallPolicyOrdering {
    const PATH: &'static str = "sites/{site_id}/firewall/policies/ordering";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = FirewallPolicyOrdering;

    fn build_path(&self) -> String {
        format!(
            "sites/{}/firewall/policies/ordering",
            encode_id(&self.site_id)
        )
    }

    fn query_params(&self) -> Vec<(&'static str, String)> {
        zone_pair_params(&self.source_zone_id, &self.destination_zone_id)
    }
}

/// Reorder user-defined firewall policies for a source and destination zone pair.
/// Endpoint: PUT /v1/sites/{siteId}/firewall/policies/ordering
#[derive(Debug, Clone)]
pub struct ReorderFirewallPolicies {
    pub site_id: String,
    pub source_zone_id: String,
    pub destination_zone_id: String,
    pub policy_ids: OrderedFirewallPolicyIds,
}

impl ReorderFirewallPolicies {
    pub fn new(
        site_id: impl Into<String>,
        source_zone_id: impl Into<String>,
        destination_zone_id: impl Into<String>,
        policy_ids: OrderedFirewallPolicyIds,
    ) -> Self {
        Self {
            site_id: site_id.into(),
            source_zone_id: source_zone_id.into(),
            destination_zone_id: destination_zone_id.into(),
            policy_ids,
        }
    }
}

fn zone_pair_params(source: &str, destination: &str) -> Vec<(&'static str, String)> {
    vec![
        ("sourceFirewallZoneId", source.to_owned()),
        ("destinationFirewallZoneId", destination.to_owned()),
    ]
}

/// The policy ordering for the requested zone pair.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FirewallPolicyOrdering {
    pub ordered_firewall_policy_ids: OrderedFirewallPolicyIds,
}

impl Endpoint for ReorderFirewallPolicies {
    const PATH: &'static str = "sites/{site_id}/firewall/policies/ordering";
    const METHOD: HttpMethod = HttpMethod::Put;
    type Response = FirewallPolicyOrdering;

    fn build_path(&self) -> String {
        format!(
            "sites/{}/firewall/policies/ordering",
            encode_id(&self.site_id)
        )
    }

    fn query_params(&self) -> Vec<(&'static str, String)> {
        zone_pair_params(&self.source_zone_id, &self.destination_zone_id)
    }

    fn request_body(&self) -> Result<Option<Value>, serde_json::Error> {
        Ok(Some(
            serde_json::json!({ "orderedFirewallPolicyIds": self.policy_ids }),
        ))
    }
}
