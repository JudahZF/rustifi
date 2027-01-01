use super::common::{ModelKey, ProtectDeviceState};
use crate::models::common::MacAddress;
use serde::{Deserialize, Serialize};

/// A Protect viewer (ViewPort) as returned by `GET /viewers` and `GET /viewers/{id}`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Viewer {
    pub id: String,
    #[serde(default)]
    pub model_key: ModelKey,
    #[serde(default)]
    pub state: ProtectDeviceState,
    /// Device name, empty if the console reports null.
    #[serde(default, deserialize_with = "super::de::null_to_default")]
    pub name: String,
    /// Model name reported by Protect.
    #[serde(default, rename = "type")]
    pub type_field: Option<String>,
    /// Stable device GUID, when known.
    #[serde(default)]
    pub guid: Option<String>,
    #[serde(default)]
    pub mac: Option<MacAddress>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub firmware_version: Option<String>,
    /// ID of the liveview currently shown on this viewer.
    #[serde(default)]
    pub liveview: Option<String>,
    /// Maximum number of simultaneous streams.
    #[serde(default)]
    pub stream_limit: Option<u64>,
}

/// Partial update body for `PATCH /viewers/{id}`.
#[derive(Clone, Debug, Default, Serialize, PartialEq, Eq)]
pub struct ViewerPatch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Liveview ID to display, or `Some(None)` to clear it.
    #[allow(clippy::option_option)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub liveview: Option<Option<String>>,
}
