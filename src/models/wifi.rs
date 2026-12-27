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
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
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

impl std::fmt::Debug for WifiSecurityConfiguration {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let kind = match self {
            Self::Open { .. } => "Open",
            Self::Wpa2Personal { .. } => "Wpa2Personal",
            Self::Wpa2Wpa3Personal { .. } => "Wpa2Wpa3Personal",
            Self::Wpa3Personal { .. } => "Wpa3Personal",
            Self::Wpa2Enterprise { .. } => "Wpa2Enterprise",
            Self::Wpa2Wpa3Enterprise { .. } => "Wpa2Wpa3Enterprise",
            Self::Wpa3Enterprise { .. } => "Wpa3Enterprise",
            Self::Unknown => "Unknown",
        };
        f.debug_struct(kind).finish_non_exhaustive()
    }
}

impl WifiSecurityConfiguration {
    /// Whether an option is set that `IOT_OPTIMIZED` broadcasts do not support.
    pub(crate) fn has_standard_only_options(&self) -> bool {
        let (pmf_mode, fast_roaming, group_rekey) = match self {
            Self::Wpa2Personal {
                pmf_mode,
                fast_roaming_enabled,
                group_rekey_interval_seconds,
                ..
            }
            | Self::Wpa2Enterprise {
                pmf_mode,
                fast_roaming_enabled,
                group_rekey_interval_seconds,
                ..
            } => (
                pmf_mode.is_some(),
                *fast_roaming_enabled,
                *group_rekey_interval_seconds,
            ),
            Self::Wpa2Wpa3Personal {
                fast_roaming_enabled,
                group_rekey_interval_seconds,
                ..
            }
            | Self::Wpa3Personal {
                fast_roaming_enabled,
                group_rekey_interval_seconds,
                ..
            }
            | Self::Wpa2Wpa3Enterprise {
                fast_roaming_enabled,
                group_rekey_interval_seconds,
                ..
            }
            | Self::Wpa3Enterprise {
                fast_roaming_enabled,
                group_rekey_interval_seconds,
                ..
            } => (false, *fast_roaming_enabled, *group_rekey_interval_seconds),
            _ => return false,
        };
        pmf_mode || fast_roaming == Some(true) || group_rekey.is_some()
    }

    pub(crate) fn supports_mac_radius(&self) -> bool {
        matches!(
            self,
            Self::Open { .. }
                | Self::Wpa2Personal { .. }
                | Self::Wpa2Wpa3Personal { .. }
                | Self::Wpa3Personal { .. }
        )
    }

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
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WifiPresharedKey {
    pub network: WifiNetworkReference,
    pub passphrase: String,
}

impl std::fmt::Debug for WifiPresharedKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WifiPresharedKey")
            .field("network", &self.network)
            .field("passphrase", &"<redacted>")
            .finish()
    }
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
#[serde(remote = "Self", rename_all = "camelCase")]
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
    /// Origin of this broadcast.
    #[serde(default)]
    pub metadata: Option<crate::models::EntityMetadata>,
    /// Restrict broadcasting to selected devices or tags.
    #[serde(default)]
    pub broadcasting_device_filter: Option<BroadcastingDeviceFilter>,
    /// Select the hotspot mode for standard broadcasts.
    #[serde(default)]
    pub hotspot_configuration: Option<WifiHotspotConfiguration>,
    /// Network references from WPA2 Personal security overviews.
    #[serde(skip)]
    pub preshared_key_network_ids: Option<Vec<WifiNetworkReference>>,
}

/// Full WiFi broadcast configuration, as returned by get, create, and update.
///
/// `name` is the SSID. Standard-only options are absent on IoT broadcasts.
// The bools are independent API flags, not states.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(remote = "Self", rename_all = "camelCase")]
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
    /// Origin of this broadcast.
    #[serde(default)]
    pub metadata: Option<crate::models::EntityMetadata>,
    /// Set the basic rates for 2.4 and 5 GHz.
    #[serde(rename = "basicDataRateKbpsByFrequencyGHz", default)]
    pub basic_data_rate_kbps_by_frequency_ghz: Option<WifiBasicDataRates>,
    /// Schedule periods when broadcasting is disabled.
    #[serde(default)]
    pub blackout_schedule_configuration: Option<WifiBlackoutSchedule>,
    /// Restrict broadcasting to selected devices or tags.
    #[serde(default)]
    pub broadcasting_device_filter: Option<BroadcastingDeviceFilter>,
    /// Filter clients by MAC address.
    #[serde(default)]
    pub client_filtering_policy: Option<WifiClientFilteringPolicy>,
    /// Configure mDNS filtering.
    #[serde(default)]
    pub mdns_proxy_configuration: Option<WifiMdnsProxyConfiguration>,
    /// Filter multicast traffic.
    #[serde(default)]
    pub multicast_filtering_policy: Option<WifiMulticastFilteringPolicy>,
    /// Configure failover DNS for standard broadcasts.
    #[serde(default)]
    pub dns_assistance_configuration: Option<WifiDnsAssistance>,
    /// Override per-band DTIM periods for standard broadcasts.
    #[serde(rename = "dtimPeriodByFrequencyGHzOverride", default)]
    pub dtim_period_by_frequency_ghz_override: Option<WifiDtimPeriods>,
    /// Set roaming thresholds for standard broadcasts.
    #[serde(default)]
    pub handoff_suggestions_configuration: Option<WifiHandoffSuggestions>,
    /// Select the hotspot mode for standard broadcasts.
    #[serde(default)]
    pub hotspot_configuration: Option<WifiHotspotConfiguration>,
    /// Configure RADIUS MAC authentication on open or personal broadcasts.
    #[serde(skip)]
    pub non_enterprise_radius_configuration: Option<WifiNonEnterpriseRadiusConfiguration>,
}

// Retain WifiSecurityOverview's Copy implementation and the existing public
// security enum constructors while exposing additional nested response fields.
impl<'de> Deserialize<'de> for WifiBroadcast {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let mut broadcast = Self::deserialize(&value).map_err(D::Error::custom)?;
        broadcast.preshared_key_network_ids =
            Option::deserialize(&value["securityConfiguration"]["presharedKeyNetworkIds"])
                .map_err(D::Error::custom)?;
        Ok(broadcast)
    }
}

impl<'de> Deserialize<'de> for WifiBroadcastDetails {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let mut details = Self::deserialize(&value).map_err(D::Error::custom)?;
        if details.security_configuration.supports_mac_radius() {
            details.non_enterprise_radius_configuration =
                Option::deserialize(&value["securityConfiguration"]["radiusConfiguration"])
                    .map_err(D::Error::custom)?;
        }
        Ok(details)
    }
}

/// RADIUS for an open or personal broadcast. MAC authentication is mandatory.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WifiNonEnterpriseRadiusConfiguration {
    /// RADIUS profile identifier.
    pub profile_id: String,
    /// Source of the NAS-Identifier.
    pub nas_id: RadiusNasId,
    /// MAC authentication settings.
    pub mac_authentication_configuration: RadiusMacAuthentication,
}

/// Scope of a WiFi broadcast or mDNS rule.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(
    tag = "type",
    rename_all = "SCREAMING_SNAKE_CASE",
    rename_all_fields = "camelCase"
)]
pub enum BroadcastingDeviceFilter {
    Devices {
        device_ids: Vec<String>,
    },
    DeviceTags {
        device_tag_ids: Vec<String>,
    },
    #[serde(other, skip_serializing)]
    Unknown,
}

/// Minimum basic rates in kbps on the 2.4 and 5 GHz bands.
#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
pub struct WifiBasicDataRates {
    /// 1000, 2000, 5500, 6000, 9000, 11000, 12000 or 24000 kbps.
    #[serde(rename = "2.4", deserialize_with = "basic_rate")]
    pub ghz_2_4: u32,
    /// 6000, 9000, 12000 or 24000 kbps.
    #[serde(rename = "5", deserialize_with = "basic_rate")]
    pub ghz_5: u32,
}

// The API types these as integers but enumerates strings. Always send numbers.
fn basic_rate<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u32, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Rate {
        Number(u32),
        Text(String),
    }
    match Rate::deserialize(deserializer)? {
        Rate::Number(value) => Ok(value),
        Rate::Text(value) => value.parse().map_err(D::Error::custom),
    }
}

/// Per-band delivery traffic indication message periods.
#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
pub struct WifiDtimPeriods {
    /// Must be 3 when the 2.4 GHz DTIM period is locked.
    #[serde(rename = "2.4")]
    pub ghz_2_4: u8,
    /// 5 GHz DTIM period.
    #[serde(rename = "5")]
    pub ghz_5: u8,
    /// 6 GHz DTIM period.
    #[serde(rename = "6")]
    pub ghz_6: u8,
}

/// Signal thresholds in dBm for suggesting that a client roam.
#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct WifiHandoffSuggestions {
    /// From -80 to -60 dBm.
    #[serde(
        default,
        rename = "band5GHzRssiThreshold",
        skip_serializing_if = "Option::is_none"
    )]
    pub band_5_ghz_rssi_threshold: Option<i8>,
    /// From -90 to -70 dBm.
    #[serde(
        default,
        rename = "band6GHzRssiThreshold",
        skip_serializing_if = "Option::is_none"
    )]
    pub band_6_ghz_rssi_threshold: Option<i8>,
}

/// Hotspot mode of a standard broadcast.
#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum WifiHotspotConfiguration {
    CaptivePortal,
    Passpoint,
    #[serde(other, skip_serializing)]
    Unknown,
}

/// Automatic or manual failover DNS servers.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(tag = "mode", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum WifiDnsAssistance {
    Auto,
    Manual {
        servers: Vec<String>,
    },
    #[serde(other, skip_serializing)]
    Unknown,
}

/// Weekly periods during which the SSID is disabled.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct WifiBlackoutSchedule {
    /// Configuration for each affected day.
    pub days: Vec<WifiBlackoutDay>,
}

/// One day of a WiFi blackout schedule.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(
    tag = "type",
    rename_all = "SCREAMING_SNAKE_CASE",
    rename_all_fields = "camelCase"
)]
pub enum WifiBlackoutDay {
    AllDay {
        day: WifiWeekday,
    },
    TimeRange {
        day: WifiWeekday,
        time_ranges: Vec<WifiTimeRange>,
    },
    #[serde(other, skip_serializing)]
    Unknown,
}

/// Day of the week in a blackout schedule.
#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "UPPERCASE")]
pub enum WifiWeekday {
    Sun,
    Mon,
    Tue,
    Wed,
    Thu,
    Fri,
    Sat,
    #[serde(other, skip_serializing)]
    Unknown,
}

/// A blackout interval in local 24-hour time.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WifiTimeRange {
    /// Beginning of the interval (`HH:mm`).
    pub start_time: String,
    /// End of the interval (`HH:mm`).
    pub end_time: String,
}

/// Policy applied to client MAC addresses.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(
    tag = "action",
    rename_all = "SCREAMING_SNAKE_CASE",
    rename_all_fields = "camelCase"
)]
pub enum WifiClientFilteringPolicy {
    Allow {
        mac_address_filter: Vec<String>,
    },
    Block {
        mac_address_filter: Vec<String>,
    },
    #[serde(other, skip_serializing)]
    Unknown,
}

/// Filter multicast traffic by source MAC address.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(
    tag = "action",
    rename_all = "SCREAMING_SNAKE_CASE",
    rename_all_fields = "camelCase"
)]
pub enum WifiMulticastFilteringPolicy {
    Allow {
        source_mac_address_filter: Vec<String>,
    },
    Block,
    #[serde(other, skip_serializing)]
    Unknown,
}

/// Automatic or policy-based mDNS filtering.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(tag = "mode", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum WifiMdnsProxyConfiguration {
    Auto,
    Custom {
        policies: Vec<WifiMdnsPolicy>,
    },
    #[serde(other, skip_serializing)]
    Unknown,
}

/// mDNS policy optionally scoped to devices or device tags.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(
    tag = "action",
    rename_all = "SCREAMING_SNAKE_CASE",
    rename_all_fields = "camelCase"
)]
pub enum WifiMdnsPolicy {
    Allow {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        device_filter: Option<BroadcastingDeviceFilter>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        bridging_network_ids: Option<Vec<String>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        service_filter: Option<Vec<WifiMdnsService>>,
    },
    Block {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        device_filter: Option<BroadcastingDeviceFilter>,
    },
    #[serde(other, skip_serializing)]
    Unknown,
}

/// Custom or controller-provided mDNS service.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(
    tag = "type",
    rename_all = "SCREAMING_SNAKE_CASE",
    rename_all_fields = "camelCase"
)]
pub enum WifiMdnsService {
    Custom {
        name: String,
        type_domain: String,
    },
    Predefined {
        name: WifiMdnsServiceName,
    },
    #[serde(other, skip_serializing)]
    Unknown,
}

/// Controller-provided services that can be allowed by an mDNS policy.
#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum WifiMdnsServiceName {
    AmazonDevices,
    AndroidTvRemote,
    AppleAirDrop,
    AppleAirPlay,
    AppleFileSharing,
    AppleIchat,
    AppleItunes,
    Aqara,
    Bose,
    DnsServiceDiscovery,
    FtpServers,
    GoogleChromecast,
    Homekit,
    MatterNetwork,
    PhilipsHue,
    Printers,
    Roku,
    Scanners,
    Shelly,
    Sonos,
    SpotifyConnect,
    SshServers,
    TimeCapsule,
    WebServers,
    WindowsFileSharingSamba,
    #[serde(other, skip_serializing)]
    Unknown,
}
