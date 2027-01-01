use crate::api::endpoint::{Endpoint, HttpMethod};
use crate::error::Result;
use crate::protect::client::ProtectClient;
use crate::protect::models::ulp_user::UlpUser;

/// Fetch all UniFi Identity users.
/// Endpoint: GET /proxy/protect/integration/v1/ulp-users
#[derive(Debug, Clone, Default)]
pub struct GetUlpUsers;

impl Endpoint for GetUlpUsers {
    const PATH: &'static str = "ulp-users";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = Vec<UlpUser>;
}

/// Fetch a single UniFi Identity user by ID.
/// Endpoint: GET /proxy/protect/integration/v1/ulp-users/{id}
#[derive(Debug, Clone)]
pub struct GetUlpUser {
    pub ulp_user_id: String,
}

impl GetUlpUser {
    pub fn new(ulp_user_id: impl Into<String>) -> Self {
        Self {
            ulp_user_id: ulp_user_id.into(),
        }
    }
}

impl Endpoint for GetUlpUser {
    const PATH: &'static str = "ulp-users/{id}";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = UlpUser;

    fn build_path(&self) -> String {
        format!("ulp-users/{}", super::encode_id(&self.ulp_user_id))
    }
}

impl ProtectClient {
    /// Fetch all UniFi Identity users.
    ///
    /// Lists users with enrolled credentials (NFC cards, fingerprints).
    pub async fn ulp_users(&self) -> Result<Vec<UlpUser>> {
        self.execute(&GetUlpUsers).await
    }

    /// Fetch a single UniFi Identity user by ID.
    pub async fn ulp_user(&self, id: &str) -> Result<UlpUser> {
        self.execute(&GetUlpUser::new(id)).await
    }
}
