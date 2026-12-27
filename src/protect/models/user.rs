use super::common::ModelKey;
use serde::Deserialize;

/// A Protect user as returned by `GET /users` and `GET /users/{id}`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub id: String,
    #[serde(default)]
    pub model_key: ModelKey,
    /// Full name.
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub first_name: Option<String>,
    #[serde(default)]
    pub last_name: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    /// ID of the matching UniFi Identity user
    /// ([`UlpUser::id`](super::ulp_user::UlpUser::id)).
    #[serde(default)]
    pub ucore_user_id: Option<String>,
}
