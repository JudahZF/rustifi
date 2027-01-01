use serde::Deserialize;

/// Connection state reported for every Protect device.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ProtectDeviceState {
    Connected,
    Connecting,
    Disconnected,
    #[serde(other)]
    #[default]
    Unknown,
}

/// The `modelKey` discriminator present on every Protect object.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum ModelKey {
    Camera,
    Light,
    Sensor,
    Chime,
    Viewer,
    Nvr,
    Doorlock,
    Event,
    Speaker,
    Bridge,
    Siren,
    Fob,
    Relay,
    /// Sent as `aiprocessor` in objects and `aiProcessor` in subscriptions.
    #[serde(alias = "aiprocessor")]
    AiProcessor,
    /// Sent as `aiport` in objects and `aiPort` in subscriptions.
    #[serde(alias = "aiport")]
    AiPort,
    /// Sent as `linkstation` in objects and `linkStation` in subscriptions.
    #[serde(alias = "linkstation")]
    LinkStation,
    Liveview,
    User,
    UlpUser,
    ExternalArmProfile,
    #[serde(other)]
    #[default]
    Unknown,
}

impl ModelKey {
    /// The key to send in the `modelKeys` query of `/subscribe/updates`, or
    /// `None` if that subscription does not support this model.
    pub fn subscription_key(self) -> Option<&'static str> {
        match self {
            Self::Nvr => Some("nvr"),
            Self::Camera => Some("camera"),
            Self::Chime => Some("chime"),
            Self::Light => Some("light"),
            Self::Viewer => Some("viewer"),
            Self::Speaker => Some("speaker"),
            Self::Bridge => Some("bridge"),
            Self::Sensor => Some("sensor"),
            Self::Siren => Some("siren"),
            Self::Fob => Some("fob"),
            Self::Relay => Some("relay"),
            Self::AiProcessor => Some("aiProcessor"),
            Self::AiPort => Some("aiPort"),
            Self::LinkStation => Some("linkStation"),
            Self::Event => Some("event"),
            Self::ExternalArmProfile => Some("externalArmProfile"),
            Self::Doorlock | Self::Liveview | Self::User | Self::UlpUser | Self::Unknown => None,
        }
    }
}

/// A millisecond-precision Unix timestamp, as used by Protect events.
///
/// Distinct from [`crate::models::common::Timestamp`], which holds seconds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TimestampMillis(pub i64);

impl TimestampMillis {
    pub fn as_millis(&self) -> i64 {
        self.0
    }

    pub fn as_secs(&self) -> i64 {
        self.0 / 1000
    }
}

impl std::fmt::Display for TimestampMillis {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl<'de> Deserialize<'de> for TimestampMillis {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let n = i64::deserialize(deserializer)?;
        Ok(TimestampMillis(n))
    }
}
