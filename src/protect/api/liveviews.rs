use crate::api::endpoint::{Endpoint, HttpMethod};
use crate::error::Result;
use crate::protect::models::liveview::Liveview;
use crate::protect::ProtectClient;
use serde_json::Value;

/// Fetch all live views.
/// Endpoint: GET /proxy/protect/integration/v1/liveviews
#[derive(Debug, Clone, Default)]
pub struct GetLiveviews;

impl Endpoint for GetLiveviews {
    const PATH: &'static str = "liveviews";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = Vec<Liveview>;
}

/// Fetch a single live view by ID.
/// Endpoint: GET /proxy/protect/integration/v1/liveviews/{id}
#[derive(Debug, Clone)]
pub struct GetLiveview {
    pub liveview_id: String,
}

impl GetLiveview {
    pub fn new(liveview_id: impl Into<String>) -> Self {
        Self {
            liveview_id: liveview_id.into(),
        }
    }
}

impl Endpoint for GetLiveview {
    const PATH: &'static str = "liveviews/{id}";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = Liveview;

    fn build_path(&self) -> String {
        format!("liveviews/{}", super::encode_id(&self.liveview_id))
    }
}

/// Create a live view.
/// Endpoint: POST /proxy/protect/integration/v1/liveviews
#[derive(Debug, Clone)]
pub struct CreateLiveview {
    pub liveview: Liveview,
}

impl CreateLiveview {
    pub fn new(liveview: Liveview) -> Self {
        Self { liveview }
    }
}

impl Endpoint for CreateLiveview {
    const PATH: &'static str = "liveviews";
    const METHOD: HttpMethod = HttpMethod::Post;
    type Response = Liveview;

    fn request_body(&self) -> Result<Option<Value>, serde_json::Error> {
        Ok(Some(serde_json::to_value(&self.liveview)?))
    }
}

/// Update a live view. The spec requires the complete object in the body.
/// Endpoint: PATCH /proxy/protect/integration/v1/liveviews/{id}
#[derive(Debug, Clone)]
pub struct PatchLiveview {
    pub liveview_id: String,
    pub liveview: Liveview,
}

impl PatchLiveview {
    pub fn new(liveview_id: impl Into<String>, liveview: Liveview) -> Self {
        Self {
            liveview_id: liveview_id.into(),
            liveview,
        }
    }
}

impl Endpoint for PatchLiveview {
    const PATH: &'static str = "liveviews/{id}";
    const METHOD: HttpMethod = HttpMethod::Patch;
    type Response = Liveview;

    fn build_path(&self) -> String {
        format!("liveviews/{}", super::encode_id(&self.liveview_id))
    }

    fn request_body(&self) -> Result<Option<Value>, serde_json::Error> {
        Ok(Some(serde_json::to_value(&self.liveview)?))
    }
}

impl ProtectClient {
    /// Fetch all live views.
    pub async fn liveviews(&self) -> Result<Vec<Liveview>> {
        self.execute(&GetLiveviews).await
    }

    /// Fetch a single live view by ID.
    pub async fn liveview(&self, id: &str) -> Result<Liveview> {
        self.execute(&GetLiveview::new(id)).await
    }

    /// Create a live view.
    pub async fn create_liveview(&self, liveview: Liveview) -> Result<Liveview> {
        self.execute(&CreateLiveview::new(liveview)).await
    }

    /// Update a live view.
    ///
    /// The spec requires the complete object, so fetch it with
    /// [`liveview`](Self::liveview), edit it and pass it here.
    pub async fn patch_liveview(&self, id: &str, liveview: Liveview) -> Result<Liveview> {
        self.execute(&PatchLiveview::new(id, liveview)).await
    }
}
