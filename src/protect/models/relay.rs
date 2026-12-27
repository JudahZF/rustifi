use super::common::{ModelKey, ProtectDeviceState};
use super::wireless::WirelessConnectionState;
use crate::models::common::MacAddress;
use serde::{Deserialize, Serialize};

/// A Protect relay as returned by `GET /relays` and `GET /relays/{id}`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Relay {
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
    #[serde(default)]
    pub led_settings: Option<RelayLedSettings>,
    #[serde(default)]
    pub outputs: Vec<RelayOutput>,
    #[serde(default)]
    pub inputs: Vec<RelayInput>,
    #[serde(default)]
    pub wireless_connection_state: Option<WirelessConnectionState>,
}

/// Status LED settings of a relay.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RelayLedSettings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_enabled: Option<bool>,
}

/// An output channel of a relay.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RelayOutput {
    /// Channel index.
    pub id: u32,
    #[serde(default)]
    pub name: Option<String>,
    /// Kind of device connected to the output (`type` in the API).
    #[serde(default, rename = "type")]
    pub output_type: Option<RelayOutputType>,
    /// Delay in milliseconds before activation. `None` uses the default.
    #[serde(default)]
    pub delay: Option<u64>,
    /// Auto-off time in milliseconds. 0 stays on until turned off, `None` uses
    /// the default.
    #[serde(default)]
    pub pulse_duration: Option<u64>,
    #[serde(default)]
    pub state: Option<RelayOutputState>,
    /// State the output takes after a power cycle.
    #[serde(default)]
    pub reboot_state: RelayOutputRebootState,
}

/// Kind of device connected to a relay output.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum RelayOutputType {
    GarageDoor,
    Gate,
    Valve,
    Siren,
    Custom,
    #[serde(other)]
    #[default]
    Unknown,
}

/// Current state of a relay output.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum RelayOutputState {
    On,
    Off,
    /// The API's `offOtp` state.
    OffOtp,
    #[serde(other)]
    #[default]
    Unknown,
}

/// State a relay output takes after a power cycle.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum RelayOutputRebootState {
    Restore,
    On,
    Off,
    #[serde(other)]
    #[default]
    Unknown,
}

/// An input channel of a relay.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RelayInput {
    /// Channel index.
    pub id: u32,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub state: Option<RelayInputState>,
    /// Input change that runs the action.
    #[serde(default)]
    pub action_trigger: Option<RelayInputActionTrigger>,
    #[serde(default)]
    pub action_type: Option<RelayInputActionType>,
    /// Index of the output the action controls.
    #[serde(default)]
    pub action_output_id: Option<u32>,
}

/// Current state of a relay input.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum RelayInputState {
    On,
    Off,
    #[serde(other)]
    #[default]
    Unknown,
}

/// Input change that runs a relay input's action.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum RelayInputActionTrigger {
    SwitchedOn,
    SwitchedOff,
    #[serde(other)]
    #[default]
    Unknown,
}

/// Action a relay input runs when triggered.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum RelayInputActionType {
    SetOutputOn,
    SetOutputOff,
    ToggleOutput,
    FollowInput,
    #[serde(other)]
    #[default]
    Unknown,
}

/// Partial update body for `PATCH /relays/{id}`.
#[derive(Clone, Debug, Default, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RelayPatch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub led_settings: Option<RelayLedSettings>,
}

/// State to set on a relay output.
#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum RelayOutputCommand {
    On,
    Off,
}

/// Optional settings for activating a relay output.
///
/// The default value toggles the output.
#[derive(Clone, Copy, Debug, Default, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RelayOutputActivation {
    /// State to set. `None` toggles the output.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<RelayOutputCommand>,
    /// Turn the output off again after this many milliseconds. Only applies
    /// when `state` is [`RelayOutputCommand::On`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pulse_duration: Option<u64>,
}
