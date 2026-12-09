//! Firewall zone and policy models.
//!
//! The types here are shared by responses and by
//! [`FirewallPolicyRequest`](crate::api::firewall::FirewallPolicyRequest).
//! Their `Unknown` variants exist only so that responses with new API values
//! still parse. Serializing an `Unknown` variant fails, so it can never reach a
//! request body.

use crate::models::EntityMetadata;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// What a firewall policy does with matched traffic, tagged by `type`.
#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq, Hash)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FirewallAction {
    /// Allow the traffic. `allow_return_traffic` also creates a derived
    /// policy that allows the return traffic for the mirrored zone pair.
    #[serde(rename_all = "camelCase")]
    Allow { allow_return_traffic: bool },
    /// Drop the traffic silently.
    Block,
    /// Drop the traffic and notify the sender.
    Reject,
    /// An action this crate does not know. Cannot be serialized.
    #[serde(other, skip_serializing)]
    Unknown,
}

/// The source or destination side of a firewall policy.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FirewallZoneMatch {
    /// Firewall zone the traffic comes from (source) or goes to (destination).
    pub zone_id: String,
    /// Narrows the match within the zone. `None` matches all traffic in the
    /// zone.
    ///
    /// This is the spec's "Firewall policy source traffic filter" or
    /// "Firewall policy destination traffic filter" object, kept as raw JSON
    /// because its variants nest several levels deep. Example:
    /// `{"type": "NETWORK", "networkFilter": {"networkIds": [..], "matchOpposite": false}}`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub traffic_filter: Option<Value>,
}

impl FirewallZoneMatch {
    /// Match all traffic in a zone.
    pub fn new(zone_id: impl Into<String>) -> Self {
        Self {
            zone_id: zone_id.into(),
            traffic_filter: None,
        }
    }

    /// Narrow the match with a raw traffic filter object.
    #[must_use]
    pub fn traffic_filter(mut self, traffic_filter: Value) -> Self {
        self.traffic_filter = Some(traffic_filter);
        self
    }
}

/// IP versions a firewall policy matches.
#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum IpVersion {
    Ipv4,
    Ipv6,
    Ipv4AndIpv6,
    #[serde(other, skip_serializing)]
    Unknown,
}

/// IP version and protocol matching for a firewall policy.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct IpProtocolScope {
    pub ip_version: IpVersion,
    /// Protocol match. `None` matches all protocols.
    ///
    /// Kept as raw JSON: the spec's "Firewall policy IPv4 protocol", "IPv6
    /// protocol", or "IPv4 and IPv6 protocol" object, to match `ip_version`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protocol_filter: Option<Value>,
}

impl IpProtocolScope {
    /// Match all protocols on the given IP versions.
    pub fn new(ip_version: IpVersion) -> Self {
        Self {
            ip_version,
            protocol_filter: None,
        }
    }

    /// Match only some protocols, with a raw protocol filter object.
    #[must_use]
    pub fn protocol_filter(mut self, protocol_filter: Value) -> Self {
        self.protocol_filter = Some(protocol_filter);
        self
    }
}

/// Firewall connection state.
#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ConnectionState {
    New,
    Invalid,
    Established,
    Related,
    #[serde(other, skip_serializing)]
    Unknown,
}

/// Match traffic by IPsec encryption.
#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum IpsecFilter {
    MatchEncrypted,
    MatchNotEncrypted,
    #[serde(other, skip_serializing)]
    Unknown,
}

/// Firewall zone.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FirewallZone {
    pub id: String,
    pub name: String,
    pub network_ids: Vec<String>,
    /// System-defined zones accept changes to `network_ids` only.
    pub metadata: EntityMetadata,
}

/// Firewall policy.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FirewallPolicy {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub action: FirewallAction,
    pub source: FirewallZoneMatch,
    pub destination: FirewallZoneMatch,
    pub ip_protocol_scope: IpProtocolScope,
    /// Send matches to the remote syslog server.
    pub logging_enabled: bool,
    /// Report matches in Insights Flows.
    pub report_flow_enabled: bool,
    /// Only user-defined policies can be changed, deleted, or reordered.
    pub metadata: EntityMetadata,
    /// Position in the policy order. Change it with
    /// [`ReorderFirewallPolicies`](crate::api::firewall::ReorderFirewallPolicies).
    pub index: i32,
    #[serde(default)]
    pub description: Option<String>,
    /// `None` matches all connection states.
    #[serde(default)]
    pub connection_state_filter: Option<Vec<ConnectionState>>,
    /// `None` matches all traffic.
    #[serde(default)]
    pub ipsec_filter: Option<IpsecFilter>,
    /// The spec's "Firewall schedule" object, kept as raw JSON.
    #[serde(default)]
    pub schedule: Option<Value>,
}
