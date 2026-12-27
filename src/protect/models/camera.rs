use super::common::{ModelKey, ProtectDeviceState};
use crate::models::common::MacAddress;
use serde::{Deserialize, Serialize};

/// A Protect camera as returned by `GET /cameras` and `GET /cameras/{id}`.
///
/// Fields that are not guaranteed to be present on every camera model or
/// Protect release are `Option` — Ubiquiti adds fields per release.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Camera {
    pub id: String,
    #[serde(default)]
    pub model_key: ModelKey,
    #[serde(default)]
    pub state: ProtectDeviceState,
    /// Device name, empty if the console reports null.
    #[serde(default, deserialize_with = "super::de::null_to_default")]
    pub name: String,
    /// Stable device GUID, when known.
    #[serde(default)]
    pub guid: Option<String>,
    #[serde(default)]
    pub mac: Option<MacAddress>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default, rename = "type")]
    pub type_field: Option<String>,
    #[serde(default)]
    pub firmware_version: Option<String>,
    #[serde(default)]
    pub is_mic_enabled: Option<bool>,
    #[serde(default)]
    pub mic_volume: Option<u8>,
    #[serde(default)]
    pub video_mode: Option<String>,
    #[serde(default)]
    pub hdr_type: Option<String>,
    #[serde(default)]
    pub osd_settings: Option<OsdSettings>,
    #[serde(default)]
    pub led_settings: Option<LedSettings>,
    #[serde(default)]
    pub lcd_message: Option<LcdMessage>,
    #[serde(default)]
    pub smart_detect_settings: Option<SmartDetectSettings>,
    #[serde(default)]
    pub recording_settings: Option<RecordingSettings>,
    #[serde(default)]
    pub feature_flags: Option<CameraFeatureFlags>,
    #[serde(default)]
    pub is_third_party_camera: Option<bool>,
    #[serde(default)]
    pub active_patrol_slot: Option<i64>,
    /// Whether this device includes a second camera for packages.
    #[serde(default)]
    pub has_package_camera: Option<bool>,
}

/// Position of the on-screen camera overlay.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum OsdOverlayLocation {
    TopLeft,
    TopMiddle,
    TopRight,
    BottomLeft,
    BottomMiddle,
    BottomRight,
    /// A position reported by a newer console.
    #[serde(other, skip_serializing)]
    Unknown,
}

/// On-screen display settings for a camera.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct OsdSettings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_name_enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_date_enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_logo_enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_debug_enabled: Option<bool>,
    /// Placement of the overlay within the image.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub overlay_location: Option<OsdOverlayLocation>,
}

/// Status LED settings for a camera.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LedSettings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_enabled: Option<bool>,
    /// Whether the welcome light is enabled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub welcome_led: Option<bool>,
    /// Whether the flood light is enabled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flood_led: Option<bool>,
}

/// LCD message shown on doorbell cameras.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(from = "LcdMessageBody<String>")]
pub struct LcdMessage {
    /// Message discriminator, including any new values reported by Protect.
    pub type_field: Option<String>,
    /// Required for custom text and images. For images this is the file ID.
    pub text: Option<String>,
    /// Unix timestamp for restoring the default message.
    pub reset_at: Option<i64>,
    /// Send `resetAt: null` for an indefinite message if no timestamp is set.
    /// By default, omitting the timestamp uses the NVR's timeout.
    pub keep_until_changed: bool,
}

impl LcdMessage {
    /// Display the built-in do-not-disturb message.
    pub fn do_not_disturb() -> Self {
        Self {
            type_field: Some("DO_NOT_DISTURB".into()),
            ..Self::default()
        }
    }

    /// Ask the visitor to leave a package at the door.
    pub fn leave_package_at_door() -> Self {
        Self {
            type_field: Some("LEAVE_PACKAGE_AT_DOOR".into()),
            ..Self::default()
        }
    }

    /// Display a custom text message.
    pub fn custom(text: impl Into<String>) -> Self {
        Self {
            type_field: Some("CUSTOM_MESSAGE".into()),
            text: Some(text.into()),
            ..Self::default()
        }
    }

    /// Display an uploaded image by ID.
    pub fn image(id: impl Into<String>) -> Self {
        Self {
            type_field: Some("IMAGE".into()),
            text: Some(id.into()),
            ..Self::default()
        }
    }
}

// A missing resetAt uses the default timeout. An explicit null means forever.
// Keep the existing public reset_at field usable with integer timestamps.
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct LcdMessageBody<T> {
    #[serde(default, rename = "type", skip_serializing_if = "Option::is_none")]
    type_field: Option<T>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    text: Option<T>,
    #[allow(clippy::option_option)]
    #[serde(
        default,
        deserialize_with = "deserialize_reset_at",
        skip_serializing_if = "Option::is_none"
    )]
    reset_at: Option<Option<i64>>,
}

#[allow(clippy::option_option)] // An explicit null disables the default timeout.
fn deserialize_reset_at<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<Option<i64>>, D::Error> {
    Option::<i64>::deserialize(deserializer).map(Some)
}

impl From<LcdMessageBody<String>> for LcdMessage {
    fn from(body: LcdMessageBody<String>) -> Self {
        Self {
            type_field: body.type_field,
            text: body.text,
            reset_at: body.reset_at.flatten(),
            keep_until_changed: body.reset_at == Some(None),
        }
    }
}

impl Serialize for LcdMessage {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::Error as _;

        match (self.type_field.as_deref(), &self.text) {
            (None, _) => return Err(S::Error::custom("an LCD message needs a type")),
            (Some("CUSTOM_MESSAGE" | "IMAGE"), None) => {
                return Err(S::Error::custom("this LCD message type needs a text"));
            }
            _ => {}
        }
        LcdMessageBody {
            type_field: self.type_field.as_deref(),
            text: self.text.as_deref(),
            reset_at: self
                .reset_at
                .map(Some)
                .or_else(|| self.keep_until_changed.then_some(None)),
        }
        .serialize(serializer)
    }
}

/// Smart detection configuration for a camera.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SmartDetectSettings {
    /// Object classes: `person`, `vehicle`, `package`, `licensePlate`, `face`, and `animal`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub object_types: Option<Vec<String>>,
    /// Auto-tracking classes reported by older consoles. Read-only.
    #[serde(default, skip_serializing)]
    pub auto_tracking_object_types: Option<Vec<String>>,
    /// Audio classes: `alrmSmoke`, `alrmCmonx`, `alrmSiren`, `alrmBabyCry`, `alrmSpeak`,
    /// `alrmBark`, `alrmBurglar`, `alrmCarHorn`, and `alrmGlassBreak`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio_types: Option<Vec<String>>,
}

/// Recording configuration for a camera.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RecordingSettings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pre_padding_secs: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub post_padding_secs: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retention_duration_ms: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_motion_event_delay: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suppress_illumination_surge: Option<bool>,
}

/// Capabilities reported by a camera.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CameraFeatureFlags {
    /// Whether snapshots can be captured at full HD or higher resolution.
    #[serde(default)]
    pub support_full_hd_snapshot: Option<bool>,
    #[serde(default)]
    pub has_hdr: Option<bool>,
    #[serde(default)]
    pub has_mic: Option<bool>,
    #[serde(default)]
    pub has_led_status: Option<bool>,
    #[serde(default)]
    pub has_speaker: Option<bool>,
    #[serde(default)]
    pub has_chime: Option<bool>,
    #[serde(default)]
    pub has_smart_detect: Option<bool>,
    #[serde(default)]
    pub smart_detect_types: Option<Vec<String>>,
    #[serde(default)]
    pub smart_detect_audio_types: Option<Vec<String>>,
    #[serde(default)]
    pub video_modes: Option<Vec<String>>,
    #[serde(default)]
    pub hdr_types: Option<Vec<String>>,
    #[serde(default)]
    pub is_ptz: Option<bool>,
}

/// Partial update body for `PATCH /cameras/{id}`.
///
/// Only fields set to `Some` are serialized and sent.
#[derive(Clone, Debug, Default, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CameraPatch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub osd_settings: Option<OsdSettings>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub led_settings: Option<LedSettings>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lcd_message: Option<LcdMessage>,
    /// Microphone volume in the range 1–100 for updates.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mic_volume: Option<u8>,
    /// One of `default`, `highFps`, `sport`, `slowShutter`, `lprReflex`,
    /// `lprNoneReflex`, or `antiFlicker`. The capability list can also include `homekit`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_mode: Option<String>,
    /// Dynamic range mode (`auto`, `on`, or `off`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hdr_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub smart_detect_settings: Option<SmartDetectSettings>,
}

/// RTSPS stream URLs per quality, from the `/cameras/{id}/rtsps-stream` endpoints.
///
/// A quality is `None` when no stream is provisioned for it.
#[derive(Clone, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RtspsStreams {
    #[serde(default)]
    pub high: Option<String>,
    #[serde(default)]
    pub medium: Option<String>,
    #[serde(default)]
    pub low: Option<String>,
    #[serde(default)]
    pub package: Option<String>,
}

impl std::fmt::Debug for RtspsStreams {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RtspsStreams")
            .field("high", &self.high.as_ref().map(|_| "[REDACTED]"))
            .field("medium", &self.medium.as_ref().map(|_| "[REDACTED]"))
            .field("low", &self.low.as_ref().map(|_| "[REDACTED]"))
            .field("package", &self.package.as_ref().map(|_| "[REDACTED]"))
            .finish()
    }
}

/// Stream quality selector for RTSPS stream management.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum RtspsQuality {
    High,
    Medium,
    Low,
    Package,
}

impl RtspsQuality {
    pub fn as_str(&self) -> &'static str {
        match self {
            RtspsQuality::High => "high",
            RtspsQuality::Medium => "medium",
            RtspsQuality::Low => "low",
            RtspsQuality::Package => "package",
        }
    }
}
