use super::common::{ModelKey, ProtectDeviceState};
use crate::models::common::MacAddress;
use serde::{Deserialize, Serialize};

/// A Protect speaker as returned by `GET /speakers` and `GET /speakers/{id}`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Speaker {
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
    /// Speaker volume from 0 to 100.
    #[serde(default)]
    pub volume: Option<u8>,
    /// Microphone volume from 0 to 100.
    #[serde(default)]
    pub mic_volume: Option<u8>,
    #[serde(default)]
    pub is_mic_enabled: Option<bool>,
    #[serde(default)]
    pub speaker_state: Option<SpeakerState>,
    #[serde(default)]
    pub feature_flags: Option<SpeakerFeatureFlags>,
}

/// Real-time state of a speaker.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SpeakerState {
    #[serde(default)]
    pub status: SpeakerStatus,
    #[serde(default)]
    pub mode: SpeakerMode,
}

/// What a speaker is doing.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum SpeakerStatus {
    Idle,
    Streaming,
    Playing,
    TtsPlaying,
    Uploading,
    #[serde(other)]
    #[default]
    Unknown,
}

/// Whether a speaker is listening or talking.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum SpeakerMode {
    Listen,
    Talk,
    #[serde(other)]
    #[default]
    Unknown,
}

/// Hardware features of a speaker.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SpeakerFeatureFlags {
    #[serde(default)]
    pub has_mic: Option<bool>,
}

/// Partial update body for `PATCH /speakers/{id}`.
#[derive(Clone, Debug, Default, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SpeakerPatch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Speaker volume from 0 to 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volume: Option<u8>,
    /// Microphone volume from 0 to 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mic_volume: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_mic_enabled: Option<bool>,
}
