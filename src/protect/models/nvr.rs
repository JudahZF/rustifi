use super::common::{ModelKey, TimestampMillis};
use crate::models::common::MacAddress;
use serde::Deserialize;

/// The Protect NVR / console as returned by `GET /nvrs`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Nvr {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub model_key: ModelKey,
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
    /// Features enabled for this NVR.
    #[serde(default)]
    pub feature_flags: Option<NvrFeatureFlags>,
    /// LCD defaults and available custom doorbell messages.
    #[serde(default)]
    pub doorbell_settings: Option<DoorbellSettings>,
    /// Local Alarm Manager state, when Protect manages arming.
    #[serde(default)]
    pub arm_mode: Option<NvrArmMode>,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub firmware_version: Option<String>,
    #[serde(default)]
    pub uptime: Option<i64>,
    #[serde(default)]
    pub hardware_platform: Option<String>,
    #[serde(default)]
    pub hardware_id: Option<String>,
    #[serde(default)]
    pub host: Option<String>,
    #[serde(default)]
    pub ports: Option<serde_json::Value>,
    #[serde(default)]
    pub storage_stats: Option<serde_json::Value>,
}

/// Features exposed by the Protect console.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct NvrFeatureFlags {
    /// When true, use the external arm profile endpoints for arming state.
    pub use_external_alarm_manager: bool,
}

/// Doorbell message defaults and custom assets stored on the NVR.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DoorbellSettings {
    /// Text displayed when no temporary message is active.
    #[serde(default)]
    pub default_message_text: Option<String>,
    /// Time before restoring the default message, in milliseconds.
    #[serde(default)]
    pub default_message_reset_timeout_ms: Option<i64>,
    /// User-defined text messages.
    #[serde(default)]
    pub custom_messages: Option<Vec<String>>,
    /// User-defined LCD images and their previews.
    #[serde(default)]
    pub custom_images: Option<Vec<DoorbellImage>>,
}

/// Files for a custom doorbell image.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct DoorbellImage {
    /// Preview file name.
    pub preview: String,
    /// Image ID used by an `IMAGE` LCD message.
    pub sprite: String,
}

/// Current state of the local Alarm Manager.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum NvrArmStatus {
    /// Waiting for the exit delay.
    Arming,
    /// The selected profile is active.
    Armed,
    /// An alarm has been triggered.
    Breach,
    /// No profile is active.
    Disabled,
    /// Unrecognized status from a newer console.
    #[default]
    #[serde(other)]
    Unknown,
}

/// Local Alarm Manager profile, timing, and breach information.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct NvrArmMode {
    /// Current arming status.
    pub status: NvrArmStatus,
    /// Selected profile.
    #[serde(default)]
    pub arm_profile_id: Option<String>,
    /// Time the current profile became armed.
    #[serde(default)]
    pub armed_at: Option<TimestampMillis>,
    /// Scheduled arming time.
    #[serde(default)]
    pub will_be_armed_at: Option<TimestampMillis>,
    /// Time a breach was detected.
    #[serde(default)]
    pub breach_detected_at: Option<TimestampMillis>,
    /// Number of detected breach events.
    pub breach_event_count: u64,
    /// Event that caused the breach.
    #[serde(default)]
    pub breach_trigger_event_id: Option<String>,
    /// Event representing the breach.
    #[serde(default)]
    pub breach_event_id: Option<String>,
}

/// Application version info from `GET /meta/info`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MetaInfo {
    #[serde(default)]
    pub application_version: String,
}
