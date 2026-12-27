use crate::api::endpoint::{Endpoint, HttpMethod};
use crate::error::Result;
use crate::protect::client::ProtectClient;
use crate::protect::models::link_station::{LinkStation, LinkStationPatch};
use serde_json::Value;

/// Fetch all link stations.
/// Endpoint: GET /proxy/protect/integration/v1/link-stations
#[derive(Debug, Clone, Default)]
pub struct GetLinkStations;

impl Endpoint for GetLinkStations {
    const PATH: &'static str = "link-stations";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = Vec<LinkStation>;
}

/// Fetch a single link station by ID.
/// Endpoint: GET /proxy/protect/integration/v1/link-stations/{id}
#[derive(Debug, Clone)]
pub struct GetLinkStation {
    pub link_station_id: String,
}

impl GetLinkStation {
    pub fn new(link_station_id: impl Into<String>) -> Self {
        Self {
            link_station_id: link_station_id.into(),
        }
    }
}

impl Endpoint for GetLinkStation {
    const PATH: &'static str = "link-stations/{id}";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = LinkStation;

    fn build_path(&self) -> String {
        format!("link-stations/{}", super::encode_id(&self.link_station_id))
    }
}

/// Partially update a link station's settings.
/// Endpoint: PATCH /proxy/protect/integration/v1/link-stations/{id}
#[derive(Debug, Clone)]
pub struct PatchLinkStation {
    pub link_station_id: String,
    pub patch: LinkStationPatch,
}

impl PatchLinkStation {
    pub fn new(link_station_id: impl Into<String>, patch: LinkStationPatch) -> Self {
        Self {
            link_station_id: link_station_id.into(),
            patch,
        }
    }
}

impl Endpoint for PatchLinkStation {
    const PATH: &'static str = "link-stations/{id}";
    const METHOD: HttpMethod = HttpMethod::Patch;
    type Response = LinkStation;

    fn build_path(&self) -> String {
        format!("link-stations/{}", super::encode_id(&self.link_station_id))
    }

    fn request_body(&self) -> std::result::Result<Option<Value>, serde_json::Error> {
        Ok(Some(serde_json::to_value(&self.patch)?))
    }
}

impl ProtectClient {
    /// Fetch all link stations.
    ///
    /// Alarm hubs are listed by the `alarm-hubs` endpoint instead.
    pub async fn link_stations(&self) -> Result<Vec<LinkStation>> {
        self.execute(&GetLinkStations).await
    }

    /// Fetch a single link station by ID.
    pub async fn link_station(&self, id: &str) -> Result<LinkStation> {
        self.execute(&GetLinkStation::new(id)).await
    }

    /// Partially update a link station's settings.
    pub async fn patch_link_station(
        &self,
        id: &str,
        patch: LinkStationPatch,
    ) -> Result<LinkStation> {
        self.execute(&PatchLinkStation::new(id, patch)).await
    }
}
