use crate::api::encode_id;
use crate::api::endpoint::{Endpoint, HttpMethod};
use crate::models::client::ClientConnection;
use crate::models::Client;
use crate::response::SiteResponse;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Fetch all clients for a specific site with optional pagination.
/// Use [`GetClientConnections`] for VPN, Teleport, MAC and guest details.
/// Endpoint: GET /v1/sites/{site_id}/clients
///
/// Use `.filter()` with `id`, `type`, `macAddress`, `ipAddress`, `connectedAt`,
/// `access.type`, or `access.authorized`.
#[derive(Debug, Clone)]
pub struct GetClients {
    pub site_id: String,
    pub offset: Option<usize>,
    pub limit: Option<usize>,
}

impl GetClients {
    /// Create a new GetClients endpoint without pagination.
    pub fn new(site_id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
            offset: None,
            limit: None,
        }
    }

    /// Create a new GetClients endpoint with pagination parameters.
    pub fn with_pagination(site_id: impl Into<String>, offset: usize, limit: usize) -> Self {
        Self {
            site_id: site_id.into(),
            offset: Some(offset),
            limit: Some(limit),
        }
    }

    /// Set the offset for pagination.
    #[must_use]
    pub fn offset(mut self, offset: usize) -> Self {
        self.offset = Some(offset);
        self
    }

    /// Set the limit for pagination.
    #[must_use]
    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }
}

impl Endpoint for GetClients {
    const PATH: &'static str = "sites/{site_id}/clients";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = SiteResponse<Client>;

    fn build_path(&self) -> String {
        format!("sites/{}/clients", encode_id(&self.site_id))
    }

    fn query_params(&self) -> Vec<(&'static str, String)> {
        crate::api::devices::page_params(self.offset, self.limit, None)
    }
}

/// Fetch a specific client by ID within a site.
/// Use [`GetClientConnection`] to include guest authorization details.
/// Endpoint: GET /v1/sites/{site_id}/clients/{id}
#[derive(Debug, Clone)]
pub struct GetClient {
    pub site_id: String,
    pub id: String,
}

impl GetClient {
    pub fn new(site_id: impl Into<String>, id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
            id: id.into(),
        }
    }
}

impl Endpoint for GetClient {
    const PATH: &'static str = "sites/{site_id}/clients/{id}";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = Client;

    fn build_path(&self) -> String {
        format!(
            "sites/{}/clients/{}",
            encode_id(&self.site_id),
            encode_id(&self.id)
        )
    }
}

/// List connection records with MAC addresses and guest access status.
#[derive(Debug, Clone)]
pub struct GetClientConnections(GetClients);

impl GetClientConnections {
    /// List local, VPN and Teleport clients on a site.
    pub fn new(site_id: impl Into<String>) -> Self {
        Self(GetClients::new(site_id))
    }
}

impl Endpoint for GetClientConnections {
    const PATH: &'static str = "sites/{site_id}/clients";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = SiteResponse<ClientConnection>;

    fn build_path(&self) -> String {
        self.0.build_path()
    }
}

/// Fetch a connection including its guest authorization, when present.
#[derive(Debug, Clone)]
pub struct GetClientConnection(GetClient);

impl GetClientConnection {
    /// Fetch a single client connection within a site.
    pub fn new(site_id: impl Into<String>, id: impl Into<String>) -> Self {
        Self(GetClient::new(site_id, id))
    }
}

impl Endpoint for GetClientConnection {
    const PATH: &'static str = "sites/{site_id}/clients/{id}";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = ClientConnection;

    fn build_path(&self) -> String {
        self.0.build_path()
    }
}

/// Guest access action to perform on a client.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "action", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ClientAction {
    /// Grant guest network access with optional limits.
    AuthorizeGuestAccess(GuestAccessLimits),
    /// Revoke guest network access.
    UnauthorizeGuestAccess,
}

/// Limits for a guest authorization. Use the default to omit all overrides.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GuestAccessLimits {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_limit_minutes: Option<u64>,
    #[serde(
        rename = "dataUsageLimitMBytes",
        skip_serializing_if = "Option::is_none"
    )]
    pub data_usage_limit_mbytes: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rx_rate_limit_kbps: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tx_rate_limit_kbps: Option<u64>,
}

impl GuestAccessLimits {
    /// Limit the duration of the authorization in minutes.
    #[must_use]
    pub fn time_limit_minutes(mut self, limit: u64) -> Self {
        self.time_limit_minutes = Some(limit);
        self
    }

    /// Limit total data usage in megabytes.
    #[must_use]
    pub fn data_usage_limit_mbytes(mut self, limit: u64) -> Self {
        self.data_usage_limit_mbytes = Some(limit);
        self
    }

    /// Limit the download rate in kilobits per second.
    #[must_use]
    pub fn rx_rate_limit_kbps(mut self, limit: u64) -> Self {
        self.rx_rate_limit_kbps = Some(limit);
        self
    }

    /// Limit the upload rate in kilobits per second.
    #[must_use]
    pub fn tx_rate_limit_kbps(mut self, limit: u64) -> Self {
        self.tx_rate_limit_kbps = Some(limit);
        self
    }
}

/// Result of granting or revoking guest network access.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(
    tag = "action",
    rename_all = "SCREAMING_SNAKE_CASE",
    rename_all_fields = "camelCase"
)]
pub enum ClientActionResponse {
    AuthorizeGuestAccess {
        granted_authorization: GuestAuthorization,
        #[serde(default)]
        revoked_authorization: Option<GuestAuthorization>,
    },
    UnauthorizeGuestAccess {
        revoked_authorization: GuestAuthorization,
    },
    #[serde(other)]
    Unknown,
}

/// How the client obtained its guest authorization.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum GuestAuthorizationMethod {
    Voucher,
    Api,
    Other,
    #[serde(other)]
    Unknown,
}

/// Details of a granted or revoked guest authorization.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GuestAuthorization {
    pub authorization_method: GuestAuthorizationMethod,
    pub authorized_at: String,
    pub expires_at: String,
    #[serde(default, rename = "dataUsageLimitMBytes")]
    pub data_usage_limit_mbytes: Option<i64>,
    #[serde(default)]
    pub rx_rate_limit_kbps: Option<i64>,
    #[serde(default)]
    pub tx_rate_limit_kbps: Option<i64>,
    #[serde(default)]
    pub voucher_id: Option<String>,
    #[serde(default)]
    pub usage: Option<GuestAuthorizationUsage>,
}

/// Traffic and duration recorded for a guest authorization.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GuestAuthorizationUsage {
    pub bytes: i64,
    pub duration_sec: i64,
    pub rx_bytes: i64,
    pub tx_bytes: i64,
}

/// Grant or revoke guest network access on a client.
/// Endpoint: POST /v1/sites/{siteId}/clients/{clientId}/actions
#[derive(Debug, Clone)]
pub struct ExecuteClientAction {
    pub site_id: String,
    pub client_id: String,
    pub action: ClientAction,
}

impl ExecuteClientAction {
    pub fn new(
        site_id: impl Into<String>,
        client_id: impl Into<String>,
        action: ClientAction,
    ) -> Self {
        Self {
            site_id: site_id.into(),
            client_id: client_id.into(),
            action,
        }
    }

    /// Create an action that grants guest access to a client.
    pub fn authorize_guest_access(
        site_id: impl Into<String>,
        client_id: impl Into<String>,
        limits: GuestAccessLimits,
    ) -> Self {
        Self::new(
            site_id,
            client_id,
            ClientAction::AuthorizeGuestAccess(limits),
        )
    }

    /// Create an action that revokes guest access from a client.
    pub fn unauthorize_guest_access(
        site_id: impl Into<String>,
        client_id: impl Into<String>,
    ) -> Self {
        Self::new(site_id, client_id, ClientAction::UnauthorizeGuestAccess)
    }
}

impl Endpoint for ExecuteClientAction {
    const PATH: &'static str = "sites/{site_id}/clients/{client_id}/actions";
    const METHOD: HttpMethod = HttpMethod::Post;
    type Response = ClientActionResponse;

    fn build_path(&self) -> String {
        format!(
            "sites/{}/clients/{}/actions",
            encode_id(&self.site_id),
            encode_id(&self.client_id)
        )
    }

    fn request_body(&self) -> Result<Option<Value>, serde_json::Error> {
        Ok(Some(serde_json::to_value(self.action)?))
    }
}
