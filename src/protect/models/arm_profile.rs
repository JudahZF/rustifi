use super::common::TimestampMillis;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// An arm profile of the local alarm manager, as returned by
/// `GET /arm-profiles`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ArmProfile {
    pub id: String,
    #[serde(default)]
    pub name: String,
    /// IDs of the automations tied to this profile.
    #[serde(default)]
    pub automations: Vec<String>,
    /// ID of the user who created the profile, if known.
    #[serde(default)]
    pub creator: Option<String>,
    #[serde(default)]
    pub schedules: Vec<ArmSchedule>,
    /// Whether everything is recorded while this profile is active.
    #[serde(default)]
    pub record_everything: bool,
    #[serde(default)]
    pub activation_delay: ArmActivationDelay,
    #[serde(default)]
    pub created_at: Option<TimestampMillis>,
    #[serde(default)]
    pub updated_at: Option<TimestampMillis>,
}

/// A time window in which an arm profile is active.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq, Hash)]
pub struct ArmSchedule {
    /// Cron expression for the start time, e.g. `0 22 * * *`.
    pub start: String,
    /// Cron expression for the end time, e.g. `0 6 * * *`.
    pub end: String,
}

impl ArmSchedule {
    /// Create a schedule from a start and an end cron expression.
    pub fn new(start: impl Into<String>, end: impl Into<String>) -> Self {
        Self {
            start: start.into(),
            end: end.into(),
        }
    }
}

/// Delay between enabling the arm alarm and the profile becoming active.
///
/// The API sends this as a number of milliseconds and accepts only the values
/// listed here.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ArmActivationDelay {
    /// No delay (`0`).
    #[default]
    None,
    /// One minute (`60000`).
    OneMinute,
    /// Five minutes (`300000`).
    FiveMinutes,
    /// Ten minutes (`600000`).
    TenMinutes,
    /// A value this crate does not know. It cannot be sent in a request.
    Unknown,
}

impl ArmActivationDelay {
    /// The delay in milliseconds, or `None` for [`Self::Unknown`].
    pub fn as_millis(self) -> Option<u64> {
        match self {
            Self::None => Some(0),
            Self::OneMinute => Some(60_000),
            Self::FiveMinutes => Some(300_000),
            Self::TenMinutes => Some(600_000),
            Self::Unknown => None,
        }
    }
}

impl Serialize for ArmActivationDelay {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self.as_millis() {
            Some(millis) => serializer.serialize_u64(millis),
            None => Err(serde::ser::Error::custom(
                "ArmActivationDelay::Unknown cannot be sent in a request",
            )),
        }
    }
}

impl<'de> Deserialize<'de> for ArmActivationDelay {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Number::deserialize(deserializer)?;
        Ok(match value.as_u64() {
            Some(0) => Self::None,
            Some(60_000) => Self::OneMinute,
            Some(300_000) => Self::FiveMinutes,
            Some(600_000) => Self::TenMinutes,
            _ => Self::Unknown,
        })
    }
}

/// Request body for `POST /arm-profiles`. Every field is required.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ArmProfileRequest {
    /// 1 to 255 characters.
    pub name: String,
    /// IDs of the automations tied to this profile.
    pub automations: Vec<String>,
    pub schedules: Vec<ArmSchedule>,
    /// Whether to record everything while this profile is active.
    pub record_everything: bool,
    pub activation_delay: ArmActivationDelay,
}

impl ArmProfileRequest {
    pub fn new(
        name: impl Into<String>,
        automations: Vec<String>,
        schedules: Vec<ArmSchedule>,
        record_everything: bool,
        activation_delay: ArmActivationDelay,
    ) -> Self {
        Self {
            name: name.into(),
            automations,
            schedules,
            record_everything,
            activation_delay,
        }
    }
}

/// Partial update body for `PATCH /arm-profiles/{id}`.
#[derive(Clone, Debug, Default, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ArmProfilePatch {
    /// 1 to 255 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub automations: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schedules: Option<Vec<ArmSchedule>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_everything: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activation_delay: Option<ArmActivationDelay>,
}
