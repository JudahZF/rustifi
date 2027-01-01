use super::common::{ModelKey, ProtectDeviceState};
use crate::models::common::MacAddress;
use serde::{Deserialize, Serialize};

/// A Protect chime as returned by `GET /chimes` and `GET /chimes/{id}`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Chime {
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
    #[serde(default)]
    pub volume: Option<u8>,
    #[serde(default)]
    pub camera_ids: Option<Vec<String>>,
    #[serde(default)]
    pub ring_settings: Option<Vec<RingSetting>>,
}

/// Per-camera ring configuration for a chime.
///
/// The console requires `camera_id`, `ringtone_id`, `repeat_times` and `volume`
/// in updates; [`RingSetting::new`] sets them all.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RingSetting {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub camera_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repeat_times: Option<i64>,
    /// Ringtone ID required by Protect 7.4 for each paired camera.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ringtone_id: Option<String>,
    /// Track number reported by older consoles. Read-only; use `ringtone_id`.
    #[serde(default, skip_serializing)]
    pub track_no: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub volume: Option<u8>,
}

impl RingSetting {
    /// Configure the ringtone for a paired doorbell, with 1–10 repeats and 0–100% volume.
    pub fn new(
        camera_id: impl Into<String>,
        ringtone_id: impl Into<String>,
        repeat_times: i64,
        volume: u8,
    ) -> Self {
        Self {
            camera_id: Some(camera_id.into()),
            ringtone_id: Some(ringtone_id.into()),
            repeat_times: Some(repeat_times),
            volume: Some(volume),
            track_no: None,
        }
    }
}

/// Partial update body for `PATCH /chimes/{id}`.
#[derive(Clone, Debug, Default, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ChimePatch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub camera_ids: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ring_settings: Option<Vec<RingSetting>>,
}
