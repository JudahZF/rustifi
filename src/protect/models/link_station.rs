use super::alarm_hub::AlarmHubStatus;
use super::common::{ModelKey, ProtectDeviceState, TimestampMillis};
use crate::models::common::MacAddress;
use serde::{Deserialize, Serialize};

/// A Protect link station (gateway).
///
/// Returned by the `/link-stations` endpoints, and by the `/alarm-hubs`
/// endpoints for link stations that are alarm hubs.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LinkStation {
    pub id: String,
    #[serde(default)]
    pub model_key: ModelKey,
    #[serde(default)]
    pub state: ProtectDeviceState,
    /// Empty when the device has no name.
    #[serde(default, deserialize_with = "super::de::null_to_default")]
    pub name: String,
    /// Device model name.
    #[serde(default, rename = "type")]
    pub device_type: Option<String>,
    /// Stable identifier for the device model.
    #[serde(default)]
    pub guid: Option<String>,
    #[serde(default)]
    pub mac: Option<MacAddress>,
    #[serde(default)]
    pub is_alarm_hub: Option<bool>,
    #[serde(default)]
    pub led_settings: Option<LinkStationLedSettings>,
    /// When the last event was detected.
    #[serde(default)]
    pub last_event: Option<TimestampMillis>,
    /// Alarm hub status. Only present when `is_alarm_hub` is true.
    #[serde(default)]
    pub alarm_hub: Option<AlarmHubStatus>,
    #[serde(default)]
    pub thread_state: Option<LinkStationThreadState>,
}

/// Status LED settings of a link station.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LinkStationLedSettings {
    #[serde(default)]
    pub is_enabled: Option<bool>,
}

/// Thread mesh state of a link station.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LinkStationThreadState {
    /// `None` on gateways without Thread support.
    #[serde(default)]
    pub network: Option<LinkStationThreadNetwork>,
}

/// Latest Thread network status reported by a link station.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LinkStationThreadNetwork {
    #[serde(default)]
    pub status: ThreadNetworkStatus,
    #[serde(default)]
    pub role: Option<ThreadRole>,
    #[serde(default)]
    pub network_name: Option<String>,
    /// Radio channel, 11-26.
    #[serde(default)]
    pub channel: Option<u8>,
    /// PAN ID, 4 hex digits.
    #[serde(default)]
    pub pan_id: Option<String>,
    /// Extended PAN ID, 16 hex digits.
    #[serde(default)]
    pub extended_pan_id: Option<String>,
    #[serde(default)]
    pub joined_device_count: Option<u32>,
    #[serde(default)]
    pub error_reason: Option<String>,
    /// When the gateway last refreshed this status.
    #[serde(default)]
    pub last_updated_at: Option<TimestampMillis>,
}

/// Health of a link station's Thread network.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum ThreadNetworkStatus {
    Ready,
    Error,
    #[serde(other)]
    #[default]
    Unknown,
}

/// Role of a link station in its Thread network.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum ThreadRole {
    Disabled,
    Detached,
    Child,
    Router,
    Leader,
    #[serde(other)]
    #[default]
    Unknown,
}

/// Partial update body for `PATCH /link-stations/{id}`.
#[derive(Clone, Debug, Default, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LinkStationPatch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}
