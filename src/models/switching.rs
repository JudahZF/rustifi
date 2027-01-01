//! Switching models: link aggregation groups (LAGs), multi-chassis LAG
//! (MC-LAG) domains, and switch stacks.

use crate::models::{EntityMetadata, MacAddress};
use serde::Deserialize;

/// Link aggregation group on a site.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct Lag {
    pub id: String,
    /// LAG type (`type`), its members, and what it belongs to.
    #[serde(flatten)]
    pub kind: LagKind,
    pub metadata: EntityMetadata,
}

/// The type-specific part of a [`Lag`], tagged by `type`.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(
    tag = "type",
    rename_all = "SCREAMING_SNAKE_CASE",
    rename_all_fields = "camelCase"
)]
pub enum LagKind {
    /// A LAG that is not part of an MC-LAG domain or a switch stack.
    Local { members: Vec<LagMember> },
    /// A LAG that spans the peers of an MC-LAG domain.
    MultiChassis {
        mc_lag_domain_id: String,
        members: Vec<LagMember>,
    },
    /// A LAG on the units of a switch stack.
    SwitchStack {
        switch_stack_id: String,
        members: Vec<SwitchStackLagMember>,
    },
    /// A LAG type this crate does not know.
    #[serde(other)]
    Unknown,
}

/// Ports that one device adds to a LAG.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LagMember {
    pub device_id: String,
    pub port_idxs: Vec<i32>,
}

/// Ports that one switch stack unit adds to a LAG.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SwitchStackLagMember {
    /// Matches [`SwitchStackUnit::id`].
    pub unit_id: i32,
    pub unit_mac_address: MacAddress,
    pub port_idxs: Vec<i32>,
}

/// Multi-chassis LAG domain: peer switches that share LAGs.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct McLagDomain {
    pub id: String,
    pub name: String,
    pub peers: Vec<McLagPeer>,
    pub lags: Vec<McLag>,
    pub metadata: EntityMetadata,
}

/// A switch in an MC-LAG domain.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct McLagPeer {
    pub device_id: String,
    pub role: McLagPeerRole,
    /// Ports that link this switch to its peer.
    pub link_port_idxs: Vec<i32>,
}

/// Role of a switch in an MC-LAG domain.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum McLagPeerRole {
    Top,
    Bottom,
    #[serde(other)]
    Unknown,
}

/// A LAG as listed in its [`McLagDomain`].
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct McLag {
    pub id: String,
    pub members: Vec<LagMember>,
    pub metadata: EntityMetadata,
}

/// Switches that work as one logical switch.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SwitchStack {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub device_id: Option<String>,
    pub units: Vec<SwitchStackUnit>,
    pub lags: Vec<SwitchStackLag>,
    pub metadata: EntityMetadata,
}

/// A switch in a [`SwitchStack`].
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SwitchStackUnit {
    pub id: i32,
    pub mac_address: MacAddress,
    #[serde(default)]
    pub order: Option<i32>,
    #[serde(default)]
    pub role: Option<SwitchStackUnitRole>,
}

/// Role of a unit in a switch stack.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SwitchStackUnitRole {
    ActiveController,
    BackupController,
    Member,
    #[serde(other)]
    Unknown,
}

/// A LAG as listed in its [`SwitchStack`].
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct SwitchStackLag {
    pub id: String,
    pub members: Vec<SwitchStackLagMember>,
    pub metadata: EntityMetadata,
}
