use crate::api::endpoint::{Endpoint, HttpMethod};
use crate::error::Result;
use crate::protect::client::ProtectClient;
use crate::protect::models::user::User;

/// Fetch all Protect users.
/// Endpoint: GET /proxy/protect/integration/v1/users
#[derive(Debug, Clone, Default)]
pub struct GetUsers;

impl Endpoint for GetUsers {
    const PATH: &'static str = "users";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = Vec<User>;
}

/// Fetch a single Protect user by ID.
/// Endpoint: GET /proxy/protect/integration/v1/users/{id}
#[derive(Debug, Clone)]
pub struct GetUser {
    pub user_id: String,
}

impl GetUser {
    pub fn new(user_id: impl Into<String>) -> Self {
        Self {
            user_id: user_id.into(),
        }
    }
}

impl Endpoint for GetUser {
    const PATH: &'static str = "users/{id}";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = User;

    fn build_path(&self) -> String {
        format!("users/{}", super::encode_id(&self.user_id))
    }
}

impl ProtectClient {
    /// Fetch all Protect users.
    ///
    /// The console returns only the users this API key may see.
    pub async fn users(&self) -> Result<Vec<User>> {
        self.execute(&GetUsers).await
    }

    /// Fetch a single Protect user by ID.
    pub async fn user(&self, id: &str) -> Result<User> {
        self.execute(&GetUser::new(id)).await
    }
}
