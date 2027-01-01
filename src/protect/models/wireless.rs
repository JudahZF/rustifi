use serde::Deserialize;

/// Wireless link state shared by battery-powered and Bluetooth Protect devices.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WirelessConnectionState {
    #[serde(default)]
    pub signal_state: Option<SignalState>,
    #[serde(default)]
    pub battery_status: Option<WirelessBatteryStatus>,
    /// ID of the bridge this device is connected through.
    #[serde(default)]
    pub bridge: Option<String>,
}

/// Bluetooth signal readings.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SignalState {
    /// Signal strength as a percentage.
    #[serde(default)]
    pub signal_quality: Option<f64>,
    /// Signal strength in dBm.
    #[serde(default)]
    pub signal_strength: Option<f64>,
}

/// Battery state of a wireless device.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WirelessBatteryStatus {
    /// Charge level from 0 to 100 (%).
    #[serde(default)]
    pub percentage: Option<f64>,
    #[serde(default)]
    pub is_low: Option<bool>,
}
