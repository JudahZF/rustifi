use super::common::{ModelKey, ProtectDeviceState};
use super::wireless::WirelessConnectionState;
use crate::models::common::MacAddress;
use serde::{Deserialize, Serialize};

/// A Protect key fob or keypad as returned by `GET /fobs` and `GET /fobs/{id}`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Fob {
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
    /// Whether the fob is present or away.
    #[serde(default)]
    pub away_state: FobAwayState,
    /// Label style used when this fob appears in button selection lists.
    #[serde(default)]
    pub button_labels: FobButtonLabels,
    #[serde(default)]
    pub feature_flags: Option<FobFeatureFlags>,
    #[serde(default)]
    pub arm_control_settings: Option<FobArmControlSettings>,
    /// Only meaningful when [`FobFeatureFlags::has_keypad`] is true.
    #[serde(default)]
    pub keypad_settings: Option<FobKeypadSettings>,
    #[serde(default)]
    pub wireless_connection_state: Option<WirelessConnectionState>,
}

/// Presence state of a fob.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FobAwayState {
    Online,
    RecentlySeen,
    NoRecentHeartbeat,
    DeviceLost,
    #[serde(other)]
    #[default]
    Unknown,
}

/// Label style for a fob's buttons.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum FobButtonLabels {
    SecurityActions,
    PositionHint,
    #[serde(other)]
    #[default]
    Unknown,
}

/// What a fob's hardware supports.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FobFeatureFlags {
    /// Buttons available on the fob.
    #[serde(default)]
    pub buttons: Vec<FobButton>,
    /// Whether the device has a PIN keypad.
    #[serde(default)]
    pub has_keypad: Option<bool>,
}

/// A button on a fob.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum FobButton {
    Function,
    AlarmHubButton,
    Arm,
    Disarm,
    Night,
    Panic,
    Left,
    Right,
    Input1,
    Input2,
    Main,
    #[serde(other)]
    #[default]
    Unknown,
}

/// Which external arm profiles a fob may arm and disarm.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FobArmControlSettings {
    /// Whether this fob may arm and disarm external arm profiles.
    #[serde(default)]
    pub enabled: Option<bool>,
    /// Profile armed by the Arm button and disarmed by the Disarm button.
    #[serde(default)]
    pub arm_profile_id: Option<String>,
    /// Profile armed by the Night button and disarmed by the Disarm button.
    #[serde(default)]
    pub night_profile_id: Option<String>,
}

/// Feedback settings for a fob's keypad.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FobKeypadSettings {
    /// Whether a keypress beeps.
    #[serde(default)]
    pub beep_enabled: Option<bool>,
    /// Keypress beep volume, 0-100%.
    #[serde(default)]
    pub beep_volume: Option<u8>,
    /// Whether the Arm key blinks while its arm profile is armed.
    #[serde(default)]
    pub arm_indicator_enabled: Option<bool>,
    /// Seconds between blinks of the Arm key, 1-60.
    #[serde(default)]
    pub arm_indicator_interval: Option<u8>,
    /// Brightness of the Arm key blink, 1-100%.
    #[serde(default)]
    pub arm_indicator_brightness: Option<u8>,
    /// Whether the Night key blinks while its arm profile is armed.
    #[serde(default)]
    pub night_indicator_enabled: Option<bool>,
    /// Seconds between blinks of the Night key, 1-60.
    #[serde(default)]
    pub night_indicator_interval: Option<u8>,
    /// Brightness of the Night key blink, 1-100%.
    #[serde(default)]
    pub night_indicator_brightness: Option<u8>,
}

/// Partial update body for `PATCH /fobs/{id}`.
#[derive(Clone, Debug, Default, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FobPatch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}
