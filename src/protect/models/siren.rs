use super::common::{ModelKey, ProtectDeviceState, TimestampMillis};
use super::wireless::WirelessConnectionState;
use crate::models::common::MacAddress;
use serde::{Deserialize, Serialize, Serializer};

/// A Protect siren as returned by `GET /sirens` and `GET /sirens/{id}`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Siren {
    pub id: String,
    #[serde(default)]
    pub model_key: ModelKey,
    #[serde(default)]
    pub state: ProtectDeviceState,
    /// Device name. Empty if the console reports none.
    #[serde(default, deserialize_with = "super::de::null_to_default")]
    pub name: String,
    /// Device model name (`type` in the API).
    #[serde(default, rename = "type")]
    pub device_type: Option<String>,
    /// Stable identifier for the device model.
    #[serde(default)]
    pub guid: Option<String>,
    #[serde(default)]
    pub mac: Option<MacAddress>,
    /// Volume from 1 to 100.
    #[serde(default)]
    pub volume: Option<u8>,
    #[serde(default)]
    pub led_settings: Option<SirenLedSettings>,
    #[serde(default)]
    pub siren_status: Option<SirenStatus>,
    #[serde(default)]
    pub connection_type: SirenConnectionType,
    #[serde(default)]
    pub wireless_connection_state: Option<WirelessConnectionState>,
}

/// Status LED settings of a siren.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SirenLedSettings {
    #[serde(default)]
    pub is_enabled: bool,
}

/// Whether a siren is sounding, and since when.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SirenStatus {
    #[serde(default)]
    pub is_active: bool,
    #[serde(default)]
    pub activated_at: Option<TimestampMillis>,
    /// Length of the activation in milliseconds. Requests use seconds, see
    /// [`SirenDuration`].
    #[serde(default)]
    pub duration: Option<u64>,
}

/// How a siren is connected.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum SirenConnectionType {
    Ucp4,
    Lora,
    #[serde(other)]
    #[default]
    Unknown,
}

/// Activation lengths the API accepts for playing a siren.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SirenDuration {
    /// 5 seconds, the API's default.
    #[default]
    Secs5,
    Secs10,
    Secs20,
    Secs30,
}

impl SirenDuration {
    /// Length in seconds, as sent to the API.
    pub fn as_secs(self) -> u8 {
        match self {
            Self::Secs5 => 5,
            Self::Secs10 => 10,
            Self::Secs20 => 20,
            Self::Secs30 => 30,
        }
    }
}

impl Serialize for SirenDuration {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u8(self.as_secs())
    }
}

/// Partial update body for `PATCH /sirens/{id}`.
#[derive(Clone, Debug, Default, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SirenPatch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Volume from 1 to 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub led_settings: Option<SirenLedSettings>,
}
