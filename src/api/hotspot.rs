use crate::api::encode_id;
use crate::api::endpoint::{Endpoint, HttpMethod};
use crate::models::voucher::Voucher;
use crate::response::{MutationResponse, SiteResponse};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Fetch all vouchers for a specific site.
/// Endpoint: GET /v1/sites/{siteId}/hotspot/vouchers
#[derive(Debug, Clone)]
pub struct GetVouchers {
    pub site_id: String,
    pub offset: Option<usize>,
    pub limit: Option<usize>,
}

impl GetVouchers {
    pub fn new(site_id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
            offset: None,
            limit: None,
        }
    }

    pub fn with_pagination(site_id: impl Into<String>, offset: usize, limit: usize) -> Self {
        Self {
            site_id: site_id.into(),
            offset: Some(offset),
            limit: Some(limit),
        }
    }

    #[must_use]
    pub fn offset(mut self, offset: usize) -> Self {
        self.offset = Some(offset);
        self
    }

    #[must_use]
    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }
}

impl Endpoint for GetVouchers {
    const PATH: &'static str = "sites/{site_id}/hotspot/vouchers";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = SiteResponse<Voucher>;

    fn build_path(&self) -> String {
        format!("sites/{}/hotspot/vouchers", encode_id(&self.site_id))
    }

    fn query_params(&self) -> Vec<(&'static str, String)> {
        let mut params = vec![];
        if let Some(offset) = self.offset {
            params.push(("offset", offset.to_string()));
        }
        if let Some(limit) = self.limit {
            params.push(("limit", limit.to_string()));
        }
        params
    }
}

/// Fetch a specific voucher by ID within a site.
/// Endpoint: GET /v1/sites/{siteId}/hotspot/vouchers/{id}
#[derive(Debug, Clone)]
pub struct GetVoucher {
    pub site_id: String,
    pub id: String,
}

impl GetVoucher {
    pub fn new(site_id: impl Into<String>, id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
            id: id.into(),
        }
    }
}

impl Endpoint for GetVoucher {
    const PATH: &'static str = "sites/{site_id}/hotspot/vouchers/{id}";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = Voucher;

    fn build_path(&self) -> String {
        format!(
            "sites/{}/hotspot/vouchers/{}",
            encode_id(&self.site_id),
            encode_id(&self.id)
        )
    }
}

/// Request body for generating vouchers.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GenerateVouchersRequest {
    pub count: u32,
    #[serde(rename = "timeLimitMinutes")]
    pub duration_minutes: u32,
    #[serde(
        rename = "dataUsageLimitMBytes",
        skip_serializing_if = "Option::is_none"
    )]
    pub data_limit_mb: Option<u64>,
    #[serde(rename = "rxRateLimitKbps", skip_serializing_if = "Option::is_none")]
    pub bandwidth_limit_down: Option<u64>,
    #[serde(rename = "txRateLimitKbps", skip_serializing_if = "Option::is_none")]
    pub bandwidth_limit_up: Option<u64>,
    #[serde(rename = "name")]
    pub note: String,
}

impl GenerateVouchersRequest {
    /// Generate vouchers with a name and a time limit in minutes.
    pub fn new(count: u32, name: impl Into<String>, minutes: u32) -> Self {
        Self {
            count,
            duration_minutes: minutes,
            data_limit_mb: None,
            bandwidth_limit_down: None,
            bandwidth_limit_up: None,
            note: name.into(),
        }
    }

    /// Set the duration in minutes for the vouchers.
    #[must_use]
    pub fn duration_minutes(mut self, minutes: u32) -> Self {
        self.duration_minutes = minutes;
        self
    }

    /// Set the data limit in MB for the vouchers.
    #[must_use]
    pub fn data_limit_mb(mut self, mb: u64) -> Self {
        self.data_limit_mb = Some(mb);
        self
    }

    /// Set the download bandwidth limit for the vouchers.
    #[must_use]
    pub fn bandwidth_limit_down(mut self, kbps: u64) -> Self {
        self.bandwidth_limit_down = Some(kbps);
        self
    }

    /// Set the upload bandwidth limit for the vouchers.
    #[must_use]
    pub fn bandwidth_limit_up(mut self, kbps: u64) -> Self {
        self.bandwidth_limit_up = Some(kbps);
        self
    }

    /// Set the voucher name shown as a note in the controller.
    #[must_use]
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = note.into();
        self
    }
}

/// Response containing generated vouchers.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GeneratedVouchers {
    pub vouchers: Vec<Voucher>,
}

/// Generate new vouchers for a site.
/// Endpoint: POST /v1/sites/{siteId}/hotspot/vouchers
#[derive(Debug, Clone)]
pub struct GenerateVouchers {
    pub site_id: String,
    pub request: GenerateVouchersRequest,
}

impl GenerateVouchers {
    pub fn new(site_id: impl Into<String>, request: GenerateVouchersRequest) -> Self {
        Self {
            site_id: site_id.into(),
            request,
        }
    }
}

impl Endpoint for GenerateVouchers {
    const PATH: &'static str = "sites/{site_id}/hotspot/vouchers";
    const METHOD: HttpMethod = HttpMethod::Post;
    type Response = MutationResponse<GeneratedVouchers>;

    fn build_path(&self) -> String {
        format!("sites/{}/hotspot/vouchers", encode_id(&self.site_id))
    }

    fn request_body(&self) -> Result<Option<Value>, serde_json::Error> {
        Ok(Some(serde_json::to_value(&self.request)?))
    }
}

/// Number of vouchers the controller deleted.
#[derive(Debug, Clone, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DeletedVouchers {
    #[serde(default)]
    pub vouchers_deleted: u64,
}

/// Delete a voucher within a site.
/// Endpoint: DELETE /v1/sites/{siteId}/hotspot/vouchers/{id}
#[derive(Debug, Clone)]
pub struct DeleteVoucher {
    pub site_id: String,
    pub id: String,
}

impl DeleteVoucher {
    pub fn new(site_id: impl Into<String>, id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
            id: id.into(),
        }
    }
}

impl Endpoint for DeleteVoucher {
    const PATH: &'static str = "sites/{site_id}/hotspot/vouchers/{id}";
    const METHOD: HttpMethod = HttpMethod::Delete;
    type Response = DeletedVouchers;

    fn build_path(&self) -> String {
        format!(
            "sites/{}/hotspot/vouchers/{}",
            encode_id(&self.site_id),
            encode_id(&self.id)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_vouchers_build_path() {
        let endpoint = GetVouchers::new("site-123");
        assert_eq!(endpoint.build_path(), "sites/site-123/hotspot/vouchers");
    }

    #[test]
    fn test_get_vouchers_path_and_method() {
        assert_eq!(GetVouchers::PATH, "sites/{site_id}/hotspot/vouchers");
        assert!(matches!(GetVouchers::METHOD, HttpMethod::Get));
    }

    #[test]
    fn test_get_vouchers_no_pagination() {
        let endpoint = GetVouchers::new("site-123");
        let params = endpoint.query_params();
        assert!(params.is_empty());
    }

    #[test]
    fn test_get_vouchers_with_pagination() {
        let endpoint = GetVouchers::with_pagination("site-123", 10, 25);
        let params = endpoint.query_params();
        assert_eq!(params.len(), 2);
        assert!(params.contains(&("offset", "10".to_string())));
        assert!(params.contains(&("limit", "25".to_string())));
    }

    #[test]
    fn test_get_vouchers_offset_only() {
        let endpoint = GetVouchers::new("site-123").offset(5);
        let params = endpoint.query_params();
        assert_eq!(params.len(), 1);
        assert!(params.contains(&("offset", "5".to_string())));
    }

    #[test]
    fn test_get_vouchers_limit_only() {
        let endpoint = GetVouchers::new("site-123").limit(50);
        let params = endpoint.query_params();
        assert_eq!(params.len(), 1);
        assert!(params.contains(&("limit", "50".to_string())));
    }

    #[test]
    fn test_get_voucher_build_path() {
        let endpoint = GetVoucher::new("site-123", "voucher-456");
        assert_eq!(
            endpoint.build_path(),
            "sites/site-123/hotspot/vouchers/voucher-456"
        );
    }

    #[test]
    fn test_get_voucher_path_and_method() {
        assert_eq!(GetVoucher::PATH, "sites/{site_id}/hotspot/vouchers/{id}");
        assert!(matches!(GetVoucher::METHOD, HttpMethod::Get));
    }

    #[test]
    fn test_generate_vouchers_build_path() {
        let request = GenerateVouchersRequest::new(5, "Test vouchers", 60);
        let endpoint = GenerateVouchers::new("site-123", request);
        assert_eq!(endpoint.build_path(), "sites/site-123/hotspot/vouchers");
    }

    #[test]
    fn test_generate_vouchers_path_and_method() {
        assert_eq!(GenerateVouchers::PATH, "sites/{site_id}/hotspot/vouchers");
        assert!(matches!(GenerateVouchers::METHOD, HttpMethod::Post));
    }

    #[test]
    fn test_generate_vouchers_request_body_full() {
        let request = GenerateVouchersRequest::new(10, "Test vouchers", 60)
            .data_limit_mb(1024)
            .bandwidth_limit_down(10000)
            .bandwidth_limit_up(5000);
        let endpoint = GenerateVouchers::new("site-123", request);
        let body = endpoint.request_body().unwrap().unwrap();

        assert_eq!(body["count"], 10);
        assert_eq!(body["timeLimitMinutes"], 60);
        assert_eq!(body["dataUsageLimitMBytes"], 1024);
        assert_eq!(body["rxRateLimitKbps"], 10000);
        assert_eq!(body["txRateLimitKbps"], 5000);
        assert_eq!(body["name"], "Test vouchers");
    }

    #[test]
    fn voucher_deletion_defaults_to_zero_when_count_is_missing() {
        let response: DeletedVouchers = serde_json::from_str("{}").unwrap();
        assert_eq!(
            response,
            DeletedVouchers {
                vouchers_deleted: 0
            }
        );
    }

    #[test]
    fn test_delete_voucher_build_path() {
        let endpoint = DeleteVoucher::new("site-123", "voucher-789");
        assert_eq!(
            endpoint.build_path(),
            "sites/site-123/hotspot/vouchers/voucher-789"
        );
    }

    #[test]
    fn test_delete_voucher_path_and_method() {
        assert_eq!(DeleteVoucher::PATH, "sites/{site_id}/hotspot/vouchers/{id}");
        assert!(matches!(DeleteVoucher::METHOD, HttpMethod::Delete));
    }
}
