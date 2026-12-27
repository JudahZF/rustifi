use super::common::{ModelKey, ProtectDeviceState, TimestampMillis};
use crate::models::common::MacAddress;
use serde::{Deserialize, Serialize};

/// A Protect floodlight as returned by `GET /lights` and `GET /lights/{id}`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Light {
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
    /// Whether the scene is dark enough for night-only activation.
    #[serde(default)]
    pub is_dark: Option<bool>,
    /// Whether the main LED is forced on, independently of motion.
    #[serde(default)]
    pub is_light_force_enabled: Option<bool>,
    /// Time of the most recent PIR motion detection.
    #[serde(default)]
    pub last_motion: Option<TimestampMillis>,
    #[serde(default)]
    pub is_light_on: Option<bool>,
    #[serde(default)]
    pub is_pir_motion_detected: Option<bool>,
    #[serde(default)]
    pub is_locating: Option<bool>,
    /// Paired camera ID. Older consoles use `cameraId`.
    #[serde(default, rename = "camera", alias = "cameraId")]
    pub camera_id: Option<String>,
    #[serde(default)]
    pub light_mode_settings: Option<LightModeSettings>,
    #[serde(default)]
    pub light_device_settings: Option<LightDeviceSettings>,
}

/// When and how the light activates.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LightModeSettings {
    /// Activation mode (`always`, `motion`, or `off`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    /// When the mode applies (`fulltime` or `dark`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enable_at: Option<String>,
}

/// Hardware settings for the light.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LightDeviceSettings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_indicator_enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub led_level: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pir_duration: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pir_sensitivity: Option<i64>,
}

/// Partial update body for `PATCH /lights/{id}`.
#[derive(Clone, Debug, Default, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LightPatch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// `true` forces the main LED on; `false` releases the override, so the
    /// light follows its mode settings again.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_light_force_enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub light_mode_settings: Option<LightModeSettings>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub light_device_settings: Option<LightDeviceSettings>,
}
