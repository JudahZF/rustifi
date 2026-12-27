use crate::api::endpoint::{Endpoint, HttpMethod};
use crate::error::Result;
use crate::protect::client::ProtectClient;
use crate::protect::models::fob::{Fob, FobPatch};
use serde_json::Value;

/// Fetch all fobs.
/// Endpoint: GET /proxy/protect/integration/v1/fobs
#[derive(Debug, Clone, Default)]
pub struct GetFobs;

impl Endpoint for GetFobs {
    const PATH: &'static str = "fobs";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = Vec<Fob>;
}

/// Fetch a single fob by ID.
/// Endpoint: GET /proxy/protect/integration/v1/fobs/{id}
#[derive(Debug, Clone)]
pub struct GetFob {
    pub fob_id: String,
}

impl GetFob {
    pub fn new(fob_id: impl Into<String>) -> Self {
        Self {
            fob_id: fob_id.into(),
        }
    }
}

impl Endpoint for GetFob {
    const PATH: &'static str = "fobs/{id}";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = Fob;

    fn build_path(&self) -> String {
        format!("fobs/{}", super::encode_id(&self.fob_id))
    }
}

/// Partially update a fob's settings.
/// Endpoint: PATCH /proxy/protect/integration/v1/fobs/{id}
#[derive(Debug, Clone)]
pub struct PatchFob {
    pub fob_id: String,
    pub patch: FobPatch,
}

impl PatchFob {
    pub fn new(fob_id: impl Into<String>, patch: FobPatch) -> Self {
        Self {
            fob_id: fob_id.into(),
            patch,
        }
    }
}

impl Endpoint for PatchFob {
    const PATH: &'static str = "fobs/{id}";
    const METHOD: HttpMethod = HttpMethod::Patch;
    type Response = Fob;

    fn build_path(&self) -> String {
        format!("fobs/{}", super::encode_id(&self.fob_id))
    }

    fn request_body(&self) -> std::result::Result<Option<Value>, serde_json::Error> {
        Ok(Some(serde_json::to_value(&self.patch)?))
    }
}

impl ProtectClient {
    /// Fetch all fobs.
    pub async fn fobs(&self) -> Result<Vec<Fob>> {
        self.execute(&GetFobs).await
    }

    /// Fetch a single fob by ID.
    pub async fn fob(&self, id: &str) -> Result<Fob> {
        self.execute(&GetFob::new(id)).await
    }

    /// Partially update a fob's settings.
    pub async fn patch_fob(&self, id: &str, patch: FobPatch) -> Result<Fob> {
        self.execute(&PatchFob::new(id, patch)).await
    }
}
