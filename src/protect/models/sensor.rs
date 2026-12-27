use super::common::{ModelKey, ProtectDeviceState, TimestampMillis};
use super::wireless::WirelessConnectionState;
use crate::models::common::MacAddress;
use serde::{Deserialize, Serialize};

/// A Protect sensor as returned by `GET /sensors` and `GET /sensors/{id}`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Sensor {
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
    /// Mounting type (`door`, `window`, `garage`, `leak`, or `none`).
    #[serde(default)]
    pub mount_type: Option<String>,
    #[serde(default)]
    pub is_opened: Option<bool>,
    /// Last time the door, window, or garage changed state.
    #[serde(default)]
    pub open_status_changed_at: Option<TimestampMillis>,
    #[serde(default)]
    pub is_motion_detected: Option<bool>,
    /// Last time the sensor detected motion.
    #[serde(default)]
    pub motion_detected_at: Option<TimestampMillis>,
    /// Legacy battery status. Prefer `wireless_connection_state.battery_status`.
    #[serde(default)]
    pub battery_status: Option<BatteryStatus>,
    /// Bluetooth signal, battery, and bridge details.
    #[serde(default)]
    pub wireless_connection_state: Option<WirelessConnectionState>,
    /// Number of channels exposed for each supported capability.
    #[serde(default)]
    pub feature_flags: Option<SensorFeatureFlags>,
    #[serde(default)]
    pub stats: Option<SensorStats>,
    #[serde(default)]
    pub alarm_settings: Option<SensorAlarmSettings>,
    #[serde(default)]
    pub light_settings: Option<SensorSettings>,
    #[serde(default)]
    pub motion_settings: Option<SensorSettings>,
    #[serde(default)]
    pub temperature_settings: Option<SensorSettings>,
    #[serde(default)]
    pub humidity_settings: Option<SensorSettings>,
    /// Glass break detection and sensitivity.
    #[serde(default)]
    pub glass_break_settings: Option<SensorSettings>,
    /// Schedule shared by motion and glass break detection.
    #[serde(default)]
    pub schedule_mode: Option<SensorScheduleMode>,
    /// Armed profiles that enable detection. Empty or null means all.
    #[serde(default)]
    pub arm_profile_ids: Option<Vec<String>>,
    /// Whether armed motion and glass break sensitivity overrides are active.
    #[serde(default)]
    pub has_custom_sensitivity_when_armed: Option<bool>,
    /// Last smoke or carbon monoxide alarm.
    #[serde(default)]
    pub alarm_triggered_at: Option<TimestampMillis>,
    /// Last internal water leak detection.
    #[serde(default)]
    pub leak_detected_at: Option<TimestampMillis>,
    /// Last external water leak detection.
    #[serde(default)]
    pub external_leak_detected_at: Option<TimestampMillis>,
    /// Internal and external water leak detection settings.
    #[serde(default)]
    pub leak_settings: Option<SensorLeakSettings>,
    /// Last tamper detection.
    #[serde(default)]
    pub tampering_detected_at: Option<TimestampMillis>,
    /// Mounting orientation warning, if reported.
    #[serde(default)]
    pub is_mounted_incorrectly: Option<bool>,
}

/// When to run motion and glass break detection.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum SensorScheduleMode {
    /// Run continuously.
    Always,
    /// Run only when a selected profile is armed.
    WhenArmed,
    /// Unrecognized schedule from a newer console.
    #[serde(other, skip_serializing)]
    Unknown,
}

/// Channels a sensor exposes for one measurement or input.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SensorIntegrationFeatureCapability {
    /// Number of independent channels.
    pub channel_count: u64,
}

/// Supported sensor capabilities. Omitted capabilities are unavailable.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SensorFeatureFlags {
    /// Temperature probes.
    #[serde(default)]
    pub temperature: Option<SensorIntegrationFeatureCapability>,
    /// Humidity probes.
    #[serde(default)]
    pub humidity: Option<SensorIntegrationFeatureCapability>,
    /// Ambient light sensors.
    #[serde(default)]
    pub light: Option<SensorIntegrationFeatureCapability>,
    /// Motion detectors.
    #[serde(default)]
    pub motion: Option<SensorIntegrationFeatureCapability>,
    /// Water leak detectors.
    #[serde(default)]
    pub water_leak: Option<SensorIntegrationFeatureCapability>,
    /// Door, window, or garage sensors.
    #[serde(default)]
    pub open: Option<SensorIntegrationFeatureCapability>,
    /// Tamper detectors.
    #[serde(default)]
    pub tamper: Option<SensorIntegrationFeatureCapability>,
    /// Smoke and carbon monoxide alarm detectors.
    #[serde(default)]
    pub smoke: Option<SensorIntegrationFeatureCapability>,
}

/// Water leak detection settings reported by a sensor.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SensorLeakSettings {
    /// Whether internal leak detection is enabled.
    #[serde(default)]
    pub is_internal_enabled: Option<bool>,
    /// Whether external leak detection is enabled.
    #[serde(default)]
    pub is_external_enabled: Option<bool>,
}

/// Battery level and charge state.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BatteryStatus {
    #[serde(default)]
    pub percentage: Option<i64>,
    #[serde(default)]
    pub is_low: Option<bool>,
}

/// Latest environmental readings from the sensor.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SensorStats {
    #[serde(default)]
    pub light: Option<SensorReading>,
    #[serde(default)]
    pub temperature: Option<SensorReading>,
    #[serde(default)]
    pub humidity: Option<SensorReading>,
}

/// A single reading with its value and status.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SensorReading {
    #[serde(default)]
    pub value: Option<f64>,
    /// Reading range (`neutral`, `low`, `safe`, `high`, or `unknown`).
    #[serde(default)]
    pub status: Option<String>,
}

/// Alarm sound detection settings.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SensorAlarmSettings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_enabled: Option<bool>,
}

/// Generic enable/threshold settings block shared by sensor capabilities.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SensorSettings {
    #[serde(default)]
    pub is_enabled: Option<bool>,
    #[serde(default)]
    pub sensitivity: Option<i64>,
    /// Motion or glass break sensitivity when armed, in percent.
    #[serde(default)]
    pub sensitivity_when_armed: Option<f64>,
    /// Read-only hysteresis margin for environmental measurements.
    #[serde(default)]
    pub margin: Option<f64>,
    #[serde(default)]
    pub low_threshold: Option<f64>,
    #[serde(default)]
    pub high_threshold: Option<f64>,
    /// Send an explicit null if no replacement low threshold is supplied.
    #[serde(skip)]
    pub clear_low_threshold: bool,
    /// Send an explicit null if no replacement high threshold is supplied.
    #[serde(skip)]
    pub clear_high_threshold: bool,
}

impl Serialize for SensorSettings {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        // Keep existing numeric field assignments and distinguish an explicit
        // null from a missing threshold on the wire. Margin is read-only.
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        #[allow(clippy::option_option)]
        struct Body {
            #[serde(skip_serializing_if = "Option::is_none")]
            is_enabled: Option<bool>,
            #[serde(skip_serializing_if = "Option::is_none")]
            sensitivity: Option<i64>,
            #[serde(skip_serializing_if = "Option::is_none")]
            sensitivity_when_armed: Option<f64>,
            #[serde(skip_serializing_if = "Option::is_none")]
            low_threshold: Option<Option<f64>>,
            #[serde(skip_serializing_if = "Option::is_none")]
            high_threshold: Option<Option<f64>>,
        }
        Body {
            is_enabled: self.is_enabled,
            sensitivity: self.sensitivity,
            sensitivity_when_armed: self.sensitivity_when_armed,
            low_threshold: self
                .low_threshold
                .map(Some)
                .or_else(|| self.clear_low_threshold.then_some(None)),
            high_threshold: self
                .high_threshold
                .map(Some)
                .or_else(|| self.clear_high_threshold.then_some(None)),
        }
        .serialize(serializer)
    }
}

/// Partial update body for `PATCH /sensors/{id}`.
#[derive(Clone, Debug, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SensorPatch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alarm_settings: Option<SensorAlarmSettings>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub light_settings: Option<SensorSettings>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub motion_settings: Option<SensorSettings>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature_settings: Option<SensorSettings>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub humidity_settings: Option<SensorSettings>,
    /// Glass break detection and sensitivity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub glass_break_settings: Option<SensorSettings>,
    /// Schedule shared by motion and glass break detection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schedule_mode: Option<SensorScheduleMode>,
    /// Omit to keep the current profiles or use `Some(None)` for all profiles.
    #[allow(clippy::option_option)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arm_profile_ids: Option<Option<Vec<String>>>,
    /// Use motion and glass break sensitivity overrides while armed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_custom_sensitivity_when_armed: Option<bool>,
}
