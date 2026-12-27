use crate::api::endpoint::{Endpoint, HttpMethod};
use crate::error::Result;
use crate::protect::client::ProtectClient;
use crate::protect::models::bridge::{Bridge, BridgePatch};
use serde_json::Value;

/// Fetch all bridges.
/// Endpoint: GET /proxy/protect/integration/v1/bridges
#[derive(Debug, Clone, Default)]
pub struct GetBridges;

impl Endpoint for GetBridges {
    const PATH: &'static str = "bridges";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = Vec<Bridge>;
}

/// Fetch a single bridge by ID.
/// Endpoint: GET /proxy/protect/integration/v1/bridges/{id}
#[derive(Debug, Clone)]
pub struct GetBridge {
    pub bridge_id: String,
}

impl GetBridge {
    pub fn new(bridge_id: impl Into<String>) -> Self {
        Self {
            bridge_id: bridge_id.into(),
        }
    }
}

impl Endpoint for GetBridge {
    const PATH: &'static str = "bridges/{id}";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = Bridge;

    fn build_path(&self) -> String {
        format!("bridges/{}", super::encode_id(&self.bridge_id))
    }
}

/// Partially update a bridge's settings.
/// Endpoint: PATCH /proxy/protect/integration/v1/bridges/{id}
#[derive(Debug, Clone)]
pub struct PatchBridge {
    pub bridge_id: String,
    pub patch: BridgePatch,
}

impl PatchBridge {
    pub fn new(bridge_id: impl Into<String>, patch: BridgePatch) -> Self {
        Self {
            bridge_id: bridge_id.into(),
            patch,
        }
    }
}

impl Endpoint for PatchBridge {
    const PATH: &'static str = "bridges/{id}";
    const METHOD: HttpMethod = HttpMethod::Patch;
    type Response = Bridge;

    fn build_path(&self) -> String {
        format!("bridges/{}", super::encode_id(&self.bridge_id))
    }

    fn request_body(&self) -> std::result::Result<Option<Value>, serde_json::Error> {
        Ok(Some(serde_json::to_value(&self.patch)?))
    }
}

impl ProtectClient {
    /// Fetch all bridges.
    pub async fn bridges(&self) -> Result<Vec<Bridge>> {
        self.execute(&GetBridges).await
    }

    /// Fetch a single bridge by ID.
    pub async fn bridge(&self, id: &str) -> Result<Bridge> {
        self.execute(&GetBridge::new(id)).await
    }

    /// Partially update a bridge's settings.
    pub async fn patch_bridge(&self, id: &str, patch: BridgePatch) -> Result<Bridge> {
        self.execute(&PatchBridge::new(id, patch)).await
    }
}
