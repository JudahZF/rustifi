use super::common::{ModelKey, ProtectDeviceState};
use crate::models::common::MacAddress;
use serde::{Deserialize, Serialize};

/// A Protect bridge as returned by `GET /bridges` and `GET /bridges/{id}`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Bridge {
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
    /// Hardware platform, such as `mt7621`.
    #[serde(default)]
    pub platform: Option<String>,
    /// MAC addresses of the devices this bridge holds a slot for.
    #[serde(default)]
    pub clients: Vec<MacAddress>,
    /// Most clients a V2 bridge accepts. V1 bridges do not support this.
    #[serde(default)]
    pub max_clients: Option<u32>,
}

/// Partial update body for `PATCH /bridges/{id}`.
#[derive(Clone, Debug, Default, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BridgePatch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}
