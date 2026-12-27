use serde::{Deserialize, Serialize};

/// An arm profile of the external alarm manager, as returned by
/// `GET /external/arm-profiles`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct ExternalArmProfile {
    pub id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub alarm_ids: Vec<String>,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub state: ExternalArmState,
    #[serde(default)]
    pub state_set_at: Option<String>,
    /// When a transitional state (e.g. `arming`) moves on to the next one.
    #[serde(default)]
    pub state_promotion_due_at: Option<String>,
    #[serde(default)]
    pub schedule: Option<ExternalArmSchedule>,
    #[serde(default)]
    pub updated_at: Option<String>,
    #[serde(default)]
    pub created_by: Option<String>,
    #[serde(default)]
    pub updated_by: Option<String>,
    #[serde(default)]
    pub active_breach_id: Option<i64>,
    #[serde(default)]
    pub has_pin: Option<bool>,
    #[serde(default)]
    pub arms_without_pin: Option<bool>,
    #[serde(default)]
    pub skips_pin_lockout: Option<bool>,
    /// Delay in seconds.
    #[serde(default)]
    pub activation_delay: Option<i64>,
    /// Delay in seconds.
    #[serde(default)]
    pub deactivation_delay: Option<i64>,
}

/// Arm state of an [`ExternalArmProfile`].
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum ExternalArmState {
    Breached,
    Breaching,
    Armed,
    Disarmed,
    Arming,
    #[serde(other)]
    #[default]
    Unknown,
}

/// Weekly schedule of an external arm profile. Days left as `None` have no
/// schedule. A request needs at least one day.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct ExternalArmSchedule {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sun: Option<ExternalArmDay>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mon: Option<ExternalArmDay>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tue: Option<ExternalArmDay>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wed: Option<ExternalArmDay>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thu: Option<ExternalArmDay>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fri: Option<ExternalArmDay>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sat: Option<ExternalArmDay>,
}

/// Schedule of a single day.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ExternalArmDay {
    /// Armed during the given intervals. A request needs at least one.
    Intervals { entries: Vec<ExternalArmInterval> },
    /// Armed for the whole day.
    AllDay,
    /// A schedule type this crate does not know. It cannot be sent in a
    /// request.
    #[serde(other, skip_serializing)]
    Unknown,
}

/// A time interval within one day.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, Hash)]
pub struct ExternalArmInterval {
    pub start: ExternalArmTime,
    /// Use [`ExternalArmTime::END_OF_DAY`] or 23:59 for the end of the day.
    /// The console returns the end of the day as 23:59.
    pub end: ExternalArmTime,
}

impl ExternalArmInterval {
    pub fn new(start: ExternalArmTime, end: ExternalArmTime) -> Self {
        Self { start, end }
    }
}

/// A time of day.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ExternalArmTime {
    /// 0 to 23, or 24 in [`Self::END_OF_DAY`].
    pub hour: u8,
    /// 0 to 59.
    pub minute: u8,
}

impl ExternalArmTime {
    /// 24:00, valid only as the end of an interval.
    pub const END_OF_DAY: Self = Self {
        hour: 24,
        minute: 0,
    };

    pub fn new(hour: u8, minute: u8) -> Self {
        Self { hour, minute }
    }
}

/// A PIN code. `Debug` output is redacted so the code never ends up in logs.
#[derive(Clone, Serialize, PartialEq, Eq)]
#[serde(transparent)]
pub struct ExternalArmPinCode(String);

impl ExternalArmPinCode {
    pub fn new(code: impl Into<String>) -> Self {
        Self(code.into())
    }

    /// The PIN in plain text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for ExternalArmPinCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("<redacted>")
    }
}

impl From<&str> for ExternalArmPinCode {
    fn from(code: &str) -> Self {
        Self::new(code)
    }
}

impl From<String> for ExternalArmPinCode {
    fn from(code: String) -> Self {
        Self(code)
    }
}

/// A named PIN that arms and disarms an external arm profile.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct ExternalArmPin {
    /// 1 to 100 characters, unique within the profile (ignoring case).
    pub title: String,
    /// Exactly 4 digits, unique within the profile.
    pub code: ExternalArmPinCode,
}

impl ExternalArmPin {
    pub fn new(title: impl Into<String>, code: impl Into<ExternalArmPinCode>) -> Self {
        Self {
            title: title.into(),
            code: code.into(),
        }
    }
}

/// Request body for `POST /external/arm-profiles`.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct ExternalArmProfileRequest {
    /// At least 1 character.
    pub title: String,
    /// Delay in seconds, 0 to 3600.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activation_delay: Option<u32>,
    /// Delay in seconds, 0 to 3600.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deactivation_delay: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schedule: Option<ExternalArmSchedule>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alarm_ids: Option<Vec<String>>,
    /// Deprecated by UniFi in favor of `pin_codes`. 4 to 6 digits; becomes a
    /// single PIN titled "PIN 1". Cannot be sent with `pin_codes`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pin_code: Option<ExternalArmPinCode>,
    /// PINs that arm and disarm the profile, at most 50. Cannot be sent with
    /// `pin_code`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pin_codes: Option<Vec<ExternalArmPin>>,
}

impl ExternalArmProfileRequest {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            activation_delay: None,
            deactivation_delay: None,
            schedule: None,
            alarm_ids: None,
            pin_code: None,
            pin_codes: None,
        }
    }

    /// Set the activation delay in seconds (0 to 3600).
    #[must_use]
    pub fn activation_delay(mut self, seconds: u32) -> Self {
        self.activation_delay = Some(seconds);
        self
    }

    /// Set the deactivation delay in seconds (0 to 3600).
    #[must_use]
    pub fn deactivation_delay(mut self, seconds: u32) -> Self {
        self.deactivation_delay = Some(seconds);
        self
    }

    /// Set the weekly schedule. It needs at least one day.
    #[must_use]
    pub fn schedule(mut self, schedule: ExternalArmSchedule) -> Self {
        self.schedule = Some(schedule);
        self
    }

    /// Set the alarms tied to the profile.
    #[must_use]
    pub fn alarm_ids(mut self, alarm_ids: Vec<String>) -> Self {
        self.alarm_ids = Some(alarm_ids);
        self
    }

    /// Set a single PIN of 4 to 6 digits, replacing any `pin_codes`.
    ///
    /// UniFi deprecated this field; prefer [`Self::pin_codes`].
    #[must_use]
    pub fn pin_code(mut self, code: impl Into<ExternalArmPinCode>) -> Self {
        self.pin_code = Some(code.into());
        self.pin_codes = None;
        self
    }

    /// Set the PINs (at most 50), replacing any `pin_code`.
    #[must_use]
    pub fn pin_codes(mut self, pins: Vec<ExternalArmPin>) -> Self {
        self.pin_codes = Some(pins);
        self.pin_code = None;
        self
    }
}

/// Partial update body for `PATCH /external/arm-profiles/{id}`.
///
/// `None` leaves a field unchanged. For the nullable fields, `Some(None)`
/// sends `null`, which clears the current value. At least one field must be
/// set.
#[derive(Clone, Debug, Default, Serialize, PartialEq, Eq)]
#[allow(clippy::option_option)] // omitted and null mean different things here
pub struct ExternalArmProfilePatch {
    /// At least 1 character. A title cannot be cleared.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Delay in seconds, 0 to 3600.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activation_delay: Option<Option<u32>>,
    /// Delay in seconds, 0 to 3600.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deactivation_delay: Option<Option<u32>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schedule: Option<Option<ExternalArmSchedule>>,
    /// `null` and an empty list both clear the associations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alarm_ids: Option<Option<Vec<String>>>,
    /// Deprecated by UniFi in favor of `pin_codes`. 4 to 6 digits; works only
    /// on a profile with at most one PIN. Cannot be sent with `pin_codes`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pin_code: Option<Option<ExternalArmPinCode>>,
    /// Replaces every PIN of the profile, in order, at most 50. `null` and an
    /// empty list both clear the PINs. Cannot be sent with `pin_code`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pin_codes: Option<Option<Vec<ExternalArmPin>>>,
}
