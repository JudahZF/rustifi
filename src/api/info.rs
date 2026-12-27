use crate::api::endpoint::{Endpoint, HttpMethod};
use serde::Deserialize;

/// General information about the UniFi Network application.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ApplicationInfo {
    /// Network application version, e.g. `9.1.0`.
    pub application_version: String,
}

/// Fetch general information about the UniFi Network application.
/// Endpoint: GET /v1/info
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GetApplicationInfo;

impl GetApplicationInfo {
    pub fn new() -> Self {
        Self
    }
}

impl Endpoint for GetApplicationInfo {
    const PATH: &'static str = "info";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = ApplicationInfo;
}
