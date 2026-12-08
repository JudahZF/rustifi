//! WiFi broadcast (SSID) models.
//!
//! The types here are shared by responses and by
//! [`WifiBroadcastRequest`](crate::api::wifi::WifiBroadcastRequest). Their
//! `Unknown` variants exist only so that responses with new API values still
//! parse. Serializing an `Unknown` variant fails, so it can never reach a
//! request body.

use serde::de::Error as _;
use serde::ser::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// WiFi security type, as reported in a broadcast overview.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum WifiSecurity {
    Open,
    Wpa2Personal,
    Wpa2Wpa3Personal,
    Wpa3Personal,
    Wpa2Enterprise,
    Wpa2Wpa3Enterprise,
    Wpa3Enterprise,
    #[serde(other)]
    Unknown,
}

/// WiFi broadcast type, as reported in a broadcast overview.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum WifiBroadcastType {
    Standard,
    IotOptimized,
    #[serde(other)]
    Unknown,
}

/// A WiFi radio band. Serialized as the frequency in GHz (`2.4`, `5`, `6`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WifiFrequency {
    Ghz2_4,
    Ghz5,
    Ghz6,
    /// A band this crate does not know. Cannot be serialized.
    Unknown,
}

impl Serialize for WifiFrequency {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Ghz2_4 => serializer.serialize_f64(2.4),
            Self::Ghz5 => serializer.serialize_u8(5),
            Self::Ghz6 => serializer.serialize_u8(6),
            Self::Unknown => Err(S::Error::custom(
                "WifiFrequency::Unknown cannot be serialized",
            )),
        }
    }
}

impl<'de> Deserialize<'de> for WifiFrequency {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let ghz = f64::deserialize(deserializer)?;
        if !ghz.is_finite() {
            return Err(D::Error::custom("WiFi frequency must be a finite number"));
        }
        let band = if (ghz - 2.4).abs() < 0.05 {
            Self::Ghz2_4
        } else if (ghz - 5.0).abs() < 0.05 {
            Self::Ghz5
        } else if (ghz - 6.0).abs() < 0.05 {
            Self::Ghz6
        } else {
            Self::Unknown
        };
        Ok(band)
    }
}

/// The network (VLAN) a WiFi broadcast or preshared key puts clients on.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum WifiNetworkReference {
    /// The native (untagged) network.
    Native,
    /// A specific network, by ID.
    #[serde(rename_all = "camelCase")]
    Specific { network_id: String },
    /// A reference type this crate does not know. Cannot be serialized.
    #[serde(other, skip_serializing)]
    Unknown,
}

/// Broadcast type and the settings that only apply to that type.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum WifiBroadcastKind {
    Standard(StandardWifiSettings),
    IotOptimized,
    /// A broadcast type this crate does not know. Cannot be serialized.
    #[serde(other, skip_serializing)]
    Unknown,
}

/// Settings for a `STANDARD` broadcast.
///
/// `Default` broadcasts on 2.4 GHz and 5 GHz with every flag off.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StandardWifiSettings {
    #[serde(rename = "broadcastingFrequenciesGHz")]
    pub broadcasting_frequencies_ghz: Vec<WifiFrequency>,
    /// Advertise the device name in beacon frames.
    pub advertise_device_name: bool,
    pub arp_proxy_enabled: bool,
    pub bss_transition_enabled: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub band_steering_enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mlo_enabled: Option<bool>,
}

impl Default for StandardWifiSettings {
    fn default() -> Self {
        Self {
            broadcasting_frequencies_ghz: vec![WifiFrequency::Ghz2_4, WifiFrequency::Ghz5],
            advertise_device_name: false,
            arp_proxy_enabled: false,
            bss_transition_enabled: false,
            band_steering_enabled: None,
            mlo_enabled: None,
        }
    }
}

/// Full security configuration of a WiFi broadcast, tagged by `type`.
///
/// Fast roaming, group rekeying, and PMF are not available for
/// `IOT_OPTIMIZED` broadcasts.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum WifiSecurityConfiguration {
    /// No passphrase. `encryption: None` is plain open with no encryption.
    Open {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        encryption: Option<OpenEncryption>,
    },
    /// WPA2 with a passphrase or per-network preshared keys.
    #[serde(rename_all = "camelCase")]
    Wpa2Personal {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        passphrase: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        preshared_keys: Option<Vec<WifiPresharedKey>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pmf_mode: Option<PmfMode>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        fast_roaming_enabled: Option<bool>,
        /// 1 to 86400. `None` disables group rekeying.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        group_rekey_interval_seconds: Option<u32>,
    },
    /// WPA2/WPA3 transition mode.
    #[serde(rename_all = "camelCase")]
    Wpa2Wpa3Personal {
        passphrase: String,
        pmf_mode: PmfMode,
        sae_configuration: SaeConfiguration,
        /// Needs `fast_roaming_enabled`.
        wpa3_fast_roaming_enabled: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        fast_roaming_enabled: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        group_rekey_interval_seconds: Option<u32>,
    },
    #[serde(rename_all = "camelCase")]
    Wpa3Personal {
        passphrase: String,
        sae_configuration: SaeConfiguration,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        fast_roaming_enabled: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        group_rekey_interval_seconds: Option<u32>,
    },
    #[serde(rename_all = "camelCase")]
    Wpa2Enterprise {
        /// Change of Authorization.
        coa_enabled: bool,
        radius_configuration: WifiRadiusConfiguration,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pmf_mode: Option<PmfMode>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        fast_roaming_enabled: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        group_rekey_interval_seconds: Option<u32>,
    },
    #[serde(rename_all = "camelCase")]
    Wpa2Wpa3Enterprise {
        coa_enabled: bool,
        pmf_mode: PmfMode,
        radius_configuration: WifiRadiusConfiguration,
        wpa3_fast_roaming_enabled: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        fast_roaming_enabled: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        group_rekey_interval_seconds: Option<u32>,
    },
    #[serde(rename_all = "camelCase")]
    Wpa3Enterprise {
        coa_enabled: bool,
        radius_configuration: WifiRadiusConfiguration,
        security_mode: Wpa3EnterpriseMode,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        fast_roaming_enabled: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        group_rekey_interval_seconds: Option<u32>,
    },
    /// A security type this crate does not know. Cannot be serialized.
    #[serde(other, skip_serializing)]
    Unknown,
}

impl WifiSecurityConfiguration {
    /// WPA2 Personal with one passphrase and default options.
    pub fn wpa2_personal(passphrase: impl Into<String>) -> Self {
        Self::Wpa2Personal {
            passphrase: Some(passphrase.into()),
            preshared_keys: None,
            pmf_mode: None,
            fast_roaming_enabled: None,
            group_rekey_interval_seconds: None,
        }
    }
}

/// Encryption for an open network.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OpenEncryption {
    EnhancedOpen,
    EnhancedOpenWithTransition,
    #[serde(other, skip_serializing)]
    Unknown,
}

/// Protected Management Frames mode.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PmfMode {
    Required,
    Optional,
    #[serde(other, skip_serializing)]
    Unknown,
}

/// WPA3 Enterprise security mode.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Wpa3EnterpriseMode {
    Default,
    #[serde(rename = "HIGH_SECURITY_192_BIT")]
    HighSecurity192Bit,
    #[serde(other, skip_serializing)]
    Unknown,
}

/// SAE (Simultaneous Authentication of Equals) settings. Both values are 1 to 60.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub struct SaeConfiguration {
    pub anticlogging_threshold_seconds: u8,
    pub sync_time_seconds: u8,
}

/// A passphrase that puts its clients on a specific network.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WifiPresharedKey {
    pub network: WifiNetworkReference,
    pub passphrase: String,
}

/// RADIUS settings for an enterprise broadcast.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WifiRadiusConfiguration {
    /// RADIUS profile ID.
    pub profile_id: String,
    pub nas_id: RadiusNasId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mac_authentication_configuration: Option<RadiusMacAuthentication>,
}

/// RADIUS NAS-Identifier source.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RadiusNasId {
    Derived {
        source: NasIdSource,
    },
    UserDefined {
        value: String,
    },
    #[serde(other, skip_serializing)]
    Unknown,
}

/// Where a derived NAS-Identifier comes from.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum NasIdSource {
    DeviceMacAddress,
    DeviceName,
    SiteName,
    Bssid,
    #[serde(other, skip_serializing)]
    Unknown,
}

/// RADIUS MAC authentication settings.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub struct RadiusMacAuthentication {
    pub mac_address_format: MacAddressFormat,
}

/// How MAC addresses are formatted in RADIUS requests.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MacAddressFormat {
    UppercaseNotSeparated,
    UppercaseDashSeparated,
    UppercaseColonSeparated,
    LowercaseNotSeparated,
    LowercaseColonSeparated,
    LowercaseDashSeparated,
    #[serde(other, skip_serializing)]
    Unknown,
}

/// Security summary in a broadcast overview.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq, Hash)]
pub struct WifiSecurityOverview {
    #[serde(rename = "type")]
    pub security_type: WifiSecurity,
}

/// WiFi broadcast (SSID) overview, as returned by the list endpoint.
///
/// `name` is the SSID.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WifiBroadcast {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub broadcast_type: WifiBroadcastType,
    pub enabled: bool,
    pub security_configuration: WifiSecurityOverview,
    #[serde(default)]
    pub network: Option<WifiNetworkReference>,
    /// Set for `STANDARD` broadcasts only.
    #[serde(default, rename = "broadcastingFrequenciesGHz")]
    pub broadcasting_frequencies_ghz: Option<Vec<WifiFrequency>>,
}

/// Full WiFi broadcast configuration, as returned by get, create, and update.
///
/// `name` is the SSID. Hotspot, mDNS, multicast, client filtering, and
/// schedule settings are not modeled.
// The bools are independent API flags, not states.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WifiBroadcastDetails {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    /// Broadcast type (`type`) and its type-specific settings.
    #[serde(flatten)]
    pub kind: WifiBroadcastKind,
    pub security_configuration: WifiSecurityConfiguration,
    #[serde(default)]
    pub network: Option<WifiNetworkReference>,
    pub hide_name: bool,
    pub client_isolation_enabled: bool,
    pub multicast_to_unicast_conversion_enabled: bool,
    /// Unscheduled Automatic Power Save Delivery.
    pub uapsd_enabled: bool,
    #[serde(rename = "channel2gLockedTo6")]
    pub channel_2g_locked_to_6: bool,
    #[serde(rename = "dtimPeriod2gLockedTo3")]
    pub dtim_period_2g_locked_to_3: bool,
}
