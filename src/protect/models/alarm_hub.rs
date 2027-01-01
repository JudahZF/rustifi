use super::common::TimestampMillis;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// An on/off flag reported by an alarm hub.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum AlarmHubSwitch {
    On,
    Off,
    #[serde(other)]
    #[default]
    Unknown,
}

/// Whether something is wired to an alarm hub connector.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum AlarmHubConnection {
    Connected,
    Disconnected,
    #[serde(other)]
    #[default]
    Unknown,
}

/// Alert flag of an alarm hub power or current meter.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum AlarmHubAlert {
    Normal,
    Alert,
    #[serde(other)]
    #[default]
    Unknown,
}

/// Electronic fuse state.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum AlarmHubEfuse {
    Normal,
    Warning,
    Fault,
    #[serde(other)]
    #[default]
    Unknown,
}

/// Charge level of the alarm hub's backup battery.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum AlarmHubBatteryLevel {
    Ok,
    Low,
    Critical,
    #[serde(other)]
    #[default]
    Unknown,
}

/// Position of the alarm hub's cover.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum AlarmHubCoverStatus {
    Open,
    Close,
    #[serde(other)]
    #[default]
    Unknown,
}

/// Tamper state of the alarm hub.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum AlarmHubTamperStatus {
    Tampered,
    Restored,
    #[serde(other)]
    #[default]
    Unknown,
}

/// Signal level of an input power line.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum AlarmHubPowerLevel {
    Low,
    High,
    #[serde(other)]
    #[default]
    Unknown,
}

/// Whether an output supplies power (`wet`) or only switches a contact (`dry`).
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum AlarmHubOutputContact {
    Wet,
    Dry,
    #[serde(other)]
    #[default]
    Unknown,
}

/// Resting state of an input contact.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
pub enum AlarmHubInputContact {
    /// Normally open (`no`).
    #[serde(rename = "no")]
    NormallyOpen,
    /// Normally closed (`nc`).
    #[serde(rename = "nc")]
    NormallyClosed,
    #[serde(other)]
    #[default]
    Unknown,
}

/// Current state of an alarm hub input.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum AlarmHubInputStatus {
    Normal,
    Alarm,
    Fault,
    Short,
    Cut,
    #[serde(other)]
    #[default]
    Unknown,
}

/// Kind of sensor wired to an alarm hub input.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AlarmHubInputType {
    Motion,
    Entry,
    Smoke,
    GlassBreak,
    EmergencyButton,
    #[serde(other)]
    #[default]
    Unknown,
}

/// State of a single terminal pin, or of a terminal as a whole.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "kebab-case")]
pub enum AlarmHubTerminalState {
    Disabled,
    Idle,
    NotConnected,
    Tamper,
    Triggered,
    Cut,
    Short,
    /// Only reported for a whole terminal, never for a single pin.
    PartiallyConnected,
    #[serde(other)]
    #[default]
    Unknown,
}

/// Contact position of an idle input terminal.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum AlarmHubIdleSubState {
    Open,
    Closed,
    #[serde(other)]
    #[default]
    Unknown,
}

/// Summary state of an output terminal.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum AlarmHubOutputLabel {
    Disabled,
    Off,
    Active,
    #[serde(other)]
    #[default]
    Unknown,
}

/// Electrical mode of an output terminal.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
pub enum AlarmHubOutputMode {
    #[serde(rename = "dry-contact")]
    DryContact,
    #[serde(rename = "powered-12v")]
    Powered12v,
    #[serde(other)]
    #[default]
    Unknown,
}

/// Electronic fuse alert of an output terminal.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "kebab-case")]
pub enum AlarmHubEfuseAlert {
    None,
    HighCurrent,
    OverCurrent,
    #[serde(other)]
    #[default]
    Unknown,
}

/// A pin of an output terminal.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
pub enum AlarmHubPin {
    #[serde(rename = "+")]
    Plus,
    #[serde(rename = "-")]
    Minus,
    /// Normally closed (`nc`).
    #[serde(rename = "nc")]
    NormallyClosed,
    /// Normally open (`no`).
    #[serde(rename = "no")]
    NormallyOpen,
    /// Common (`com`).
    #[serde(rename = "com")]
    Common,
    #[serde(other)]
    #[default]
    Unknown,
}

/// Wiring state of an auxiliary power terminal.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "kebab-case")]
pub enum AlarmHubAuxiliaryPowerState {
    NotConnected,
    PartiallyConnected,
    Connected,
    #[serde(other)]
    #[default]
    Unknown,
}

/// Status and configuration of an alarm hub.
///
/// Maps are keyed by the channel or terminal name the console reports.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct AlarmHubStatus {
    pub armed: AlarmHubSwitch,
    pub battery: Option<AlarmHubBattery>,
    pub buckboost: AlarmHubSwitch,
    pub connector: Option<AlarmHubConnectors>,
    pub cover: Option<AlarmHubCover>,
    pub device_tamper_status: Option<AlarmHubTamperStatus>,
    pub current_meter_channel_status: BTreeMap<String, AlarmHubCurrentMeterChannel>,
    pub current_meter_status: BTreeMap<String, AlarmHubCurrentMeter>,
    pub input_power: Option<AlarmHubInputPower>,
    pub poeout: Option<AlarmHubPoeOut>,
    pub power_meter: BTreeMap<String, AlarmHubPowerMeter>,
    pub output: BTreeMap<String, AlarmHubOutput>,
    pub input: BTreeMap<String, AlarmHubInput>,
    pub input_terminal_status: Option<BTreeMap<String, AlarmHubInputTerminal>>,
    pub output_terminal_status: Option<BTreeMap<String, AlarmHubOutputTerminal>>,
    pub emergency_terminal_status: Option<AlarmHubInputTerminal>,
    pub auxiliary_power_terminal_status: Option<BTreeMap<String, AlarmHubAuxiliaryPowerTerminal>>,
}

/// Backup battery of an alarm hub.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct AlarmHubBattery {
    pub charging: Option<AlarmHubSwitch>,
    pub connection: Option<AlarmHubConnection>,
    pub voltage: Option<f64>,
    pub battery_status: Option<AlarmHubBatteryLevel>,
}

/// Wiring state of every connector on an alarm hub.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct AlarmHubConnectors {
    pub emergency: Option<AlarmHubPolarConnector>,
    /// 12 V connectors (`12v`).
    #[serde(rename = "12v")]
    pub twelve_volt: Option<BTreeMap<String, AlarmHubPolarConnector>>,
    pub relay: Option<BTreeMap<String, AlarmHubRelayConnector>>,
    pub tb: Option<BTreeMap<String, AlarmHubPolarConnector>>,
    pub battery: Option<AlarmHubConnection>,
    pub poeout: Option<AlarmHubConnection>,
}

/// Wiring state of a connector with a plus and a minus pin.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct AlarmHubPolarConnector {
    #[serde(rename = "+")]
    pub plus: AlarmHubConnection,
    #[serde(rename = "-")]
    pub minus: AlarmHubConnection,
}

/// Wiring state of a relay connector.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct AlarmHubRelayConnector {
    /// Common pin.
    pub com: AlarmHubConnection,
    /// Normally closed pin.
    pub nc: AlarmHubConnection,
    /// Normally open pin.
    pub no: AlarmHubConnection,
}

/// Cover sensor of an alarm hub.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct AlarmHubCover {
    pub distance: Option<i64>,
    pub status: Option<AlarmHubCoverStatus>,
}

/// Current reading and thresholds of one meter channel.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct AlarmHubCurrentMeterChannel {
    pub critical_alarm: AlarmHubAlert,
    pub critical_threshold: f64,
    pub value: f64,
    pub warning_alarm: AlarmHubAlert,
    pub warning_threshold: f64,
}

/// State of a current meter.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct AlarmHubCurrentMeter {
    pub critical: AlarmHubAlert,
    pub efuse: AlarmHubEfuse,
    pub enable: AlarmHubSwitch,
    pub power_valid: AlarmHubAlert,
    pub timing_control: AlarmHubAlert,
    pub warning: AlarmHubAlert,
}

/// Input power lines of an alarm hub.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct AlarmHubInputPower {
    pub bt: Option<AlarmHubPowerLevel>,
    pub typ1: Option<AlarmHubPowerLevel>,
    pub typ2: Option<AlarmHubPowerLevel>,
}

/// PoE output of an alarm hub.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct AlarmHubPoeOut {
    pub connection: Option<AlarmHubConnection>,
    pub power_supply: Option<AlarmHubSwitch>,
}

/// Reading of a power meter.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct AlarmHubPowerMeter {
    pub alarm: AlarmHubAlert,
    pub current: f64,
    pub efuse: AlarmHubEfuse,
    pub enable: AlarmHubSwitch,
    pub power: f64,
    pub power_threshold: f64,
    pub voltage: f64,
}

/// Configuration and state of an alarm hub output.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct AlarmHubOutput {
    pub enable: AlarmHubSwitch,
    pub active: AlarmHubSwitch,
    pub status: AlarmHubOutputContact,
    pub delay: Option<i64>,
    pub duration: Option<i64>,
    pub name: Option<String>,
}

/// Configuration and state of an alarm hub input.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct AlarmHubInput {
    pub enable: AlarmHubSwitch,
    /// Resting state of the contact (`type` in the API).
    #[serde(rename = "type")]
    pub contact: AlarmHubInputContact,
    /// Number of end-of-line resistors, 0 to 2.
    pub eolr: u8,
    /// Resistor value, 0 to 10.
    pub resistor: f64,
    pub status: AlarmHubInputStatus,
    pub trigger: i64,
    pub name: Option<String>,
    pub input_type: Option<AlarmHubInputType>,
    pub allowed_arming_profiles: Option<Vec<String>>,
    pub trigger_when_disarmed: Option<AlarmHubSwitch>,
    pub trigger_on_current_arming_profile: Option<AlarmHubSwitch>,
    pub last_triggered_at: Option<TimestampMillis>,
    pub camera_id: Option<String>,
    pub power_reset: Option<bool>,
}

/// Pin states of an input or emergency terminal.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct AlarmHubInputTerminal {
    pub plus_pin_status: AlarmHubTerminalState,
    pub minus_pin_status: AlarmHubTerminalState,
    pub terminal_status: AlarmHubTerminalState,
    pub idle_sub_state: Option<AlarmHubIdleSubState>,
}

/// State of an output terminal.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct AlarmHubOutputTerminal {
    pub pins: AlarmHubOutputPins,
    pub status_label: AlarmHubOutputLabel,
    pub mode: AlarmHubOutputMode,
    pub efuse_alert: AlarmHubEfuseAlert,
    pub wired_pins: Vec<AlarmHubPin>,
}

/// Pin states of an output terminal.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct AlarmHubOutputPins {
    /// Normally open pin.
    pub no: AlarmHubTerminalState,
    /// Common pin.
    pub com: AlarmHubTerminalState,
    /// Normally closed pin.
    pub nc: AlarmHubTerminalState,
}

/// State of an auxiliary power terminal.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct AlarmHubAuxiliaryPowerTerminal {
    pub plus_pin_status: AlarmHubTerminalState,
    pub minus_pin_status: AlarmHubTerminalState,
    pub status: AlarmHubAuxiliaryPowerState,
    /// Current draw in milliamperes.
    pub current_ma: Option<f64>,
    pub load_percent: Option<f64>,
}

/// Partial update body for `PATCH /alarm-hubs/{id}`.
#[derive(Clone, Debug, Default, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AlarmHubPatch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// How to trigger an alarm hub output.
///
/// There is no default, because leaving out `enable` toggles the output even
/// when `duration` is set.
#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AlarmHubOutputTrigger {
    /// `true` turns the output on, `false` turns it off, `None` toggles it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable: Option<bool>,
    /// Delay in milliseconds before the output activates.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delay: Option<u64>,
    /// How long the output stays active, in milliseconds. 0 keeps it active
    /// until it is turned off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<u64>,
}
