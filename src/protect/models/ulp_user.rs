use super::common::ModelKey;
use serde::Deserialize;

/// A UniFi Identity user as returned by `GET /ulp-users` and
/// `GET /ulp-users/{id}`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UlpUser {
    pub id: String,
    #[serde(default)]
    pub model_key: ModelKey,
    #[serde(default)]
    pub first_name: String,
    #[serde(default)]
    pub last_name: String,
    #[serde(default)]
    pub full_name: String,
    /// Empty when no email is set in UniFi Identity.
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub status: UlpUserStatus,
}

/// Whether a UniFi Identity user is active.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum UlpUserStatus {
    Active,
    Deactivated,
    #[serde(other)]
    #[default]
    Unknown,
}
