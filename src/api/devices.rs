use crate::api::encode_id;
use crate::api::endpoint::{Endpoint, HttpMethod};
use crate::models::{DeviceDetails, DeviceFeature, DeviceState, DeviceStatistics, SiteDevice};
use crate::response::{DeleteResponse, EmptyResponse, MutationResponse, SiteResponse};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Query parameters shared by the paginated list endpoints.
pub(super) fn page_params(
    offset: Option<usize>,
    limit: Option<usize>,
    filter: Option<&str>,
) -> Vec<(&'static str, String)> {
    let mut params = vec![];
    if let Some(offset) = offset {
        params.push(("offset", offset.to_string()));
    }
    if let Some(limit) = limit {
        params.push(("limit", limit.to_string()));
    }
    if let Some(filter) = filter {
        params.push(("filter", filter.to_owned()));
    }
    params
}

/// Fetch all devices for a specific site with optional pagination.
/// Endpoint: GET /v1/sites/{site_id}/devices
#[derive(Debug, Clone)]
pub struct GetDevices {
    pub site_id: String,
    pub offset: Option<usize>,
    pub limit: Option<usize>,
    /// Filter expression, e.g. `state.eq('ONLINE')`.
    pub filter: Option<String>,
}

impl GetDevices {
    /// Create a new GetDevices endpoint without pagination.
    pub fn new(site_id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
            offset: None,
            limit: None,
            filter: None,
        }
    }

    /// Create a new GetDevices endpoint with pagination parameters.
    pub fn with_pagination(site_id: impl Into<String>, offset: usize, limit: usize) -> Self {
        Self {
            site_id: site_id.into(),
            offset: Some(offset),
            limit: Some(limit),
            filter: None,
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

    /// Set a filter expression, e.g. `state.eq('ONLINE')`.
    #[must_use]
    pub fn filter(mut self, filter: impl Into<String>) -> Self {
        self.filter = Some(filter.into());
        self
    }
}

impl Endpoint for GetDevices {
    const PATH: &'static str = "sites/{site_id}/devices";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = SiteResponse<SiteDevice>;

    fn build_path(&self) -> String {
        format!("sites/{}/devices", encode_id(&self.site_id))
    }

    fn query_params(&self) -> Vec<(&'static str, String)> {
        page_params(self.offset, self.limit, self.filter.as_deref())
    }
}

/// Fetch the interfaces, features, and configuration of an adopted device.
///
/// Endpoint: GET /v1/sites/{site_id}/devices/{id}
#[derive(Debug, Clone)]
pub struct GetDeviceDetails {
    pub site_id: String,
    pub id: String,
}

impl GetDeviceDetails {
    pub fn new(site_id: impl Into<String>, id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
            id: id.into(),
        }
    }
}

impl Endpoint for GetDeviceDetails {
    const PATH: &'static str = "sites/{site_id}/devices/{id}";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = DeviceDetails;

    fn build_path(&self) -> String {
        format!(
            "sites/{}/devices/{}",
            encode_id(&self.site_id),
            encode_id(&self.id)
        )
    }
}

/// Fetch current CPU, memory, load, uplink, and radio statistics for a device.
///
/// Endpoint: GET /v1/sites/{site_id}/devices/{device_id}/statistics/latest
#[derive(Debug, Clone)]
pub struct GetDeviceStatistics {
    pub site_id: String,
    pub device_id: String,
}

impl GetDeviceStatistics {
    pub fn new(site_id: impl Into<String>, device_id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
            device_id: device_id.into(),
        }
    }
}

impl Endpoint for GetDeviceStatistics {
    const PATH: &'static str = "sites/{site_id}/devices/{device_id}/statistics/latest";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = DeviceStatistics;

    fn build_path(&self) -> String {
        format!(
            "sites/{}/devices/{}/statistics/latest",
            encode_id(&self.site_id),
            encode_id(&self.device_id)
        )
    }
}

/// Pending device awaiting adoption.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PendingDevice {
    #[serde(rename = "macAddress", alias = "mac")]
    pub mac: String,
    #[serde(default)]
    pub adoption_target_site_ids: Vec<String>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub ip_address: Option<String>,
    #[serde(default)]
    pub state: DeviceState,
    /// Whether this Network version supports the device.
    #[serde(default)]
    pub supported: Option<bool>,
    #[serde(default)]
    pub firmware_version: Option<String>,
    /// Whether a firmware update is available.
    #[serde(default)]
    pub firmware_updatable: Option<bool>,
    #[serde(default)]
    pub features: Vec<DeviceFeature>,
}

/// Fetch pending devices awaiting adoption across the console, with optional pagination.
#[derive(Debug, Clone, Default)]
pub struct GetPendingDevices {
    pub offset: Option<usize>,
    pub limit: Option<usize>,
    /// Filter expression, e.g. `supported.eq(true)`.
    pub filter: Option<String>,
}

impl GetPendingDevices {
    /// Create an endpoint that uses the controller's default page.
    pub fn new() -> Self {
        Self::default()
    }

    /// Create an endpoint with an explicit page offset and size.
    pub fn with_pagination(offset: usize, limit: usize) -> Self {
        Self {
            offset: Some(offset),
            limit: Some(limit),
            filter: None,
        }
    }

    /// Set the page offset.
    #[must_use]
    pub fn offset(mut self, offset: usize) -> Self {
        self.offset = Some(offset);
        self
    }

    /// Set the page size.
    #[must_use]
    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Set a filter expression, e.g. `supported.eq(true)`.
    #[must_use]
    pub fn filter(mut self, filter: impl Into<String>) -> Self {
        self.filter = Some(filter.into());
        self
    }
}

impl Endpoint for GetPendingDevices {
    const PATH: &'static str = "pending-devices";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = SiteResponse<PendingDevice>;

    fn query_params(&self) -> Vec<(&'static str, String)> {
        page_params(self.offset, self.limit, self.filter.as_deref())
    }
}

/// Request body for adopting a device.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AdoptDeviceRequest {
    #[serde(rename = "macAddress")]
    pub mac: String,
    pub ignore_device_limit: bool,
}

impl AdoptDeviceRequest {
    pub fn new(mac: impl Into<String>) -> Self {
        Self {
            mac: mac.into(),
            ignore_device_limit: false,
        }
    }

    #[must_use]
    pub fn ignore_device_limit(mut self, ignore: bool) -> Self {
        self.ignore_device_limit = ignore;
        self
    }
}

/// Adopt a pending device.
/// Endpoint: POST /v1/sites/{siteId}/devices
#[derive(Debug, Clone)]
pub struct AdoptDevice {
    pub site_id: String,
    pub request: AdoptDeviceRequest,
}

impl AdoptDevice {
    pub fn new(site_id: impl Into<String>, request: AdoptDeviceRequest) -> Self {
        Self {
            site_id: site_id.into(),
            request,
        }
    }
}

impl Endpoint for AdoptDevice {
    const PATH: &'static str = "sites/{site_id}/devices";
    const METHOD: HttpMethod = HttpMethod::Post;
    type Response = MutationResponse<DeviceDetails>;

    fn build_path(&self) -> String {
        format!("sites/{}/devices", encode_id(&self.site_id))
    }

    fn request_body(&self) -> Result<Option<Value>, serde_json::Error> {
        Ok(Some(serde_json::to_value(&self.request)?))
    }
}

/// Remove (unadopt) an adopted device from a site.
///
/// If the device is online, it is reset to factory defaults.
///
/// Endpoint: DELETE /v1/sites/{siteId}/devices/{deviceId}
#[derive(Debug, Clone)]
pub struct RemoveDevice {
    pub site_id: String,
    pub device_id: String,
}

impl RemoveDevice {
    pub fn new(site_id: impl Into<String>, device_id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
            device_id: device_id.into(),
        }
    }
}

impl Endpoint for RemoveDevice {
    const PATH: &'static str = "sites/{site_id}/devices/{device_id}";
    const METHOD: HttpMethod = HttpMethod::Delete;
    type Response = DeleteResponse;

    fn build_path(&self) -> String {
        format!(
            "sites/{}/devices/{}",
            encode_id(&self.site_id),
            encode_id(&self.device_id)
        )
    }
}

/// Device action types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DeviceAction {
    /// Restart the device.
    Restart,
}

/// Request body for device actions.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct DeviceActionRequest {
    action: DeviceAction,
}

/// Restart an adopted device.
/// Endpoint: POST /v1/sites/{siteId}/devices/{id}/actions
#[derive(Debug, Clone)]
pub struct ExecuteDeviceAction {
    pub site_id: String,
    pub device_id: String,
    pub action: DeviceAction,
}

impl ExecuteDeviceAction {
    pub fn new(
        site_id: impl Into<String>,
        device_id: impl Into<String>,
        action: DeviceAction,
    ) -> Self {
        Self {
            site_id: site_id.into(),
            device_id: device_id.into(),
            action,
        }
    }

    /// Create a restart action for a device.
    pub fn restart(site_id: impl Into<String>, device_id: impl Into<String>) -> Self {
        Self::new(site_id, device_id, DeviceAction::Restart)
    }
}

impl Endpoint for ExecuteDeviceAction {
    const PATH: &'static str = "sites/{site_id}/devices/{device_id}/actions";
    const METHOD: HttpMethod = HttpMethod::Post;
    type Response = EmptyResponse;

    fn build_path(&self) -> String {
        format!(
            "sites/{}/devices/{}/actions",
            encode_id(&self.site_id),
            encode_id(&self.device_id)
        )
    }

    fn request_body(&self) -> Result<Option<Value>, serde_json::Error> {
        Ok(Some(serde_json::to_value(DeviceActionRequest {
            action: self.action,
        })?))
    }
}

/// Port action types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PortAction {
    /// Power cycle the port (PoE restart).
    PowerCycle,
}

/// Request body for port actions.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct PortActionRequest {
    action: PortAction,
}

/// Execute an action on a device port.
/// Endpoint: POST /v1/sites/{siteId}/devices/{id}/interfaces/ports/{portIdx}/actions
#[derive(Debug, Clone)]
pub struct ExecutePortAction {
    pub site_id: String,
    pub device_id: String,
    pub port_idx: u32,
    pub action: PortAction,
}

impl ExecutePortAction {
    pub fn new(
        site_id: impl Into<String>,
        device_id: impl Into<String>,
        port_idx: u32,
        action: PortAction,
    ) -> Self {
        Self {
            site_id: site_id.into(),
            device_id: device_id.into(),
            port_idx,
            action,
        }
    }

    /// Create a power cycle action for a port.
    pub fn power_cycle(
        site_id: impl Into<String>,
        device_id: impl Into<String>,
        port_idx: u32,
    ) -> Self {
        Self::new(site_id, device_id, port_idx, PortAction::PowerCycle)
    }
}

impl Endpoint for ExecutePortAction {
    const PATH: &'static str =
        "sites/{site_id}/devices/{device_id}/interfaces/ports/{port_idx}/actions";
    const METHOD: HttpMethod = HttpMethod::Post;
    type Response = EmptyResponse;

    fn build_path(&self) -> String {
        format!(
            "sites/{}/devices/{}/interfaces/ports/{}/actions",
            encode_id(&self.site_id),
            encode_id(&self.device_id),
            self.port_idx
        )
    }

    fn request_body(&self) -> Result<Option<Value>, serde_json::Error> {
        Ok(Some(serde_json::to_value(PortActionRequest {
            action: self.action,
        })?))
    }
}
