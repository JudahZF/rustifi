use crate::api::encode_id;
use crate::api::endpoint::{Endpoint, HttpMethod};
use crate::models::EntityMetadata;
use crate::response::{DeleteResponse, MutationResponse, SiteResponse};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// Record or forwarding rule to configure in a DNS policy request.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(
    tag = "type",
    rename_all = "SCREAMING_SNAKE_CASE",
    rename_all_fields = "camelCase"
)]
pub enum DnsRecord {
    ARecord {
        ipv4_address: Ipv4Addr,
        ttl_seconds: u32,
    },
    AaaaRecord {
        ipv6_address: Ipv6Addr,
        ttl_seconds: u32,
    },
    CnameRecord {
        target_domain: String,
        ttl_seconds: u32,
    },
    ForwardDomain {
        ip_address: IpAddr,
    },
    MxRecord {
        mail_server_domain: String,
        priority: u16,
    },
    SrvRecord {
        port: u16,
        priority: u16,
        protocol: String,
        server_domain: String,
        service: String,
        weight: u16,
    },
    TxtRecord {
        text: String,
    },
}

/// DNS policy.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct DnsPolicy {
    pub id: String,
    pub enabled: bool,
    pub metadata: EntityMetadata,
    #[serde(flatten)]
    pub record: DnsPolicyRecord,
}

/// Record or forwarding rule returned by the controller.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(
    tag = "type",
    rename_all = "SCREAMING_SNAKE_CASE",
    rename_all_fields = "camelCase"
)]
pub enum DnsPolicyRecord {
    ARecord {
        domain: String,
        ipv4_address: Ipv4Addr,
        ttl_seconds: u32,
    },
    AaaaRecord {
        domain: String,
        ipv6_address: Ipv6Addr,
        ttl_seconds: u32,
    },
    CnameRecord {
        domain: String,
        target_domain: String,
        ttl_seconds: u32,
    },
    ForwardDomain {
        domain: String,
        ip_address: IpAddr,
    },
    MxRecord {
        domain: String,
        mail_server_domain: String,
        priority: u16,
    },
    SrvRecord {
        domain: String,
        port: u16,
        priority: u16,
        protocol: String,
        server_domain: String,
        service: String,
        weight: u16,
    },
    TxtRecord {
        domain: String,
        text: String,
    },
    #[serde(other)]
    Unknown,
}

/// Fetch all DNS policies for a specific site.
/// Endpoint: GET /v1/sites/{siteId}/dns/policies
///
/// Use `.filter()` with `type`, `id`, `enabled`, `domain`, `ipv4Address`,
/// `ipv6Address`, `targetDomain`, `mailServerDomain`, `text`, `serverDomain`,
/// `ipAddress`, `ttlSeconds`, `priority`, `service`, `protocol`, `port`, or `weight`.
#[derive(Debug, Clone)]
pub struct GetDnsPolicies {
    pub site_id: String,
}

impl GetDnsPolicies {
    pub fn new(site_id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
        }
    }
}

impl Endpoint for GetDnsPolicies {
    const PATH: &'static str = "sites/{site_id}/dns/policies";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = SiteResponse<DnsPolicy>;

    fn build_path(&self) -> String {
        format!("sites/{}/dns/policies", encode_id(&self.site_id))
    }
}

/// Fetch a specific DNS policy by ID within a site.
/// Endpoint: GET /v1/sites/{siteId}/dns/policies/{id}
#[derive(Debug, Clone)]
pub struct GetDnsPolicy {
    pub site_id: String,
    pub id: String,
}

impl GetDnsPolicy {
    pub fn new(site_id: impl Into<String>, id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
            id: id.into(),
        }
    }
}

impl Endpoint for GetDnsPolicy {
    const PATH: &'static str = "sites/{site_id}/dns/policies/{id}";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = DnsPolicy;

    fn build_path(&self) -> String {
        format!(
            "sites/{}/dns/policies/{}",
            encode_id(&self.site_id),
            encode_id(&self.id)
        )
    }
}

/// Request body for creating or updating a DNS policy.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct DnsPolicyRequest {
    pub domain: String,
    pub enabled: bool,
    #[serde(flatten)]
    pub record: DnsRecord,
}

impl DnsPolicyRequest {
    pub fn new(domain: impl Into<String>, record: DnsRecord) -> Self {
        Self {
            domain: domain.into(),
            enabled: true,
            record,
        }
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

/// Create a new DNS policy within a site.
/// Endpoint: POST /v1/sites/{siteId}/dns/policies
#[derive(Debug, Clone)]
pub struct CreateDnsPolicy {
    pub site_id: String,
    pub request: DnsPolicyRequest,
}

impl CreateDnsPolicy {
    pub fn new(site_id: impl Into<String>, request: DnsPolicyRequest) -> Self {
        Self {
            site_id: site_id.into(),
            request,
        }
    }
}

impl Endpoint for CreateDnsPolicy {
    const PATH: &'static str = "sites/{site_id}/dns/policies";
    const METHOD: HttpMethod = HttpMethod::Post;
    type Response = MutationResponse<DnsPolicy>;

    fn build_path(&self) -> String {
        format!("sites/{}/dns/policies", encode_id(&self.site_id))
    }

    fn request_body(&self) -> Result<Option<Value>, serde_json::Error> {
        Ok(Some(serde_json::to_value(&self.request)?))
    }
}

/// Update an existing DNS policy within a site.
/// Endpoint: PUT /v1/sites/{siteId}/dns/policies/{id}
#[derive(Debug, Clone)]
pub struct UpdateDnsPolicy {
    pub site_id: String,
    pub id: String,
    pub request: DnsPolicyRequest,
}

impl UpdateDnsPolicy {
    pub fn new(
        site_id: impl Into<String>,
        id: impl Into<String>,
        request: DnsPolicyRequest,
    ) -> Self {
        Self {
            site_id: site_id.into(),
            id: id.into(),
            request,
        }
    }
}

impl Endpoint for UpdateDnsPolicy {
    const PATH: &'static str = "sites/{site_id}/dns/policies/{id}";
    const METHOD: HttpMethod = HttpMethod::Put;
    type Response = MutationResponse<DnsPolicy>;

    fn build_path(&self) -> String {
        format!(
            "sites/{}/dns/policies/{}",
            encode_id(&self.site_id),
            encode_id(&self.id)
        )
    }

    fn request_body(&self) -> Result<Option<Value>, serde_json::Error> {
        Ok(Some(serde_json::to_value(&self.request)?))
    }
}

/// Delete a DNS policy within a site.
/// Endpoint: DELETE /v1/sites/{siteId}/dns/policies/{id}
#[derive(Debug, Clone)]
pub struct DeleteDnsPolicy {
    pub site_id: String,
    pub id: String,
}

impl DeleteDnsPolicy {
    pub fn new(site_id: impl Into<String>, id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
            id: id.into(),
        }
    }
}

impl Endpoint for DeleteDnsPolicy {
    const PATH: &'static str = "sites/{site_id}/dns/policies/{id}";
    const METHOD: HttpMethod = HttpMethod::Delete;
    type Response = DeleteResponse;

    fn build_path(&self) -> String {
        format!(
            "sites/{}/dns/policies/{}",
            encode_id(&self.site_id),
            encode_id(&self.id)
        )
    }
}
