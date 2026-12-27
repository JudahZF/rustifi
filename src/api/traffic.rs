use crate::api::encode_id;
use crate::api::endpoint::{Endpoint, HttpMethod};
use crate::response::{DeleteResponse, MutationResponse, SiteResponse};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::net::{Ipv4Addr, Ipv6Addr};

/// Matching items grouped by the traffic list's type.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TrafficListItems {
    Ipv4Addresses {
        items: Vec<Ipv4Matching>,
    },
    Ipv6Addresses {
        items: Vec<Ipv6Matching>,
    },
    Ports {
        items: Vec<PortMatching>,
    },
    /// A list type returned by a newer controller.
    #[serde(other, skip_serializing)]
    Unknown,
}

/// An address, inclusive address range, or CIDR subnet in an IPv4 list.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Ipv4Matching {
    IpAddress {
        value: Ipv4Addr,
    },
    IpAddressRange {
        start: Ipv4Addr,
        stop: Ipv4Addr,
    },
    Subnet {
        value: String,
    },
    #[serde(other, skip_serializing)]
    Unknown,
}

/// An address or CIDR subnet in an IPv6 list.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Ipv6Matching {
    IpAddress {
        value: Ipv6Addr,
    },
    Subnet {
        value: String,
    },
    #[serde(other, skip_serializing)]
    Unknown,
}

/// A port number or inclusive port range in a port list.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PortMatching {
    PortNumber {
        value: u16,
    },
    PortNumberRange {
        start: u16,
        stop: u16,
    },
    #[serde(other, skip_serializing)]
    Unknown,
}

/// Traffic matching list.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct TrafficList {
    pub id: String,
    pub name: String,
    #[serde(flatten)]
    pub matching: TrafficListItems,
}

/// Fetch all traffic matching lists for a specific site.
/// Endpoint: GET /v1/sites/{siteId}/traffic-matching-lists
///
/// Use `.filter()` with `id` or `name`.
#[derive(Debug, Clone)]
pub struct GetTrafficLists {
    pub site_id: String,
}

impl GetTrafficLists {
    pub fn new(site_id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
        }
    }
}

impl Endpoint for GetTrafficLists {
    const PATH: &'static str = "sites/{site_id}/traffic-matching-lists";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = SiteResponse<TrafficList>;

    fn build_path(&self) -> String {
        format!("sites/{}/traffic-matching-lists", encode_id(&self.site_id))
    }
}

/// Fetch a specific traffic matching list by ID within a site.
/// Endpoint: GET /v1/sites/{siteId}/traffic-matching-lists/{id}
#[derive(Debug, Clone)]
pub struct GetTrafficList {
    pub site_id: String,
    pub id: String,
}

impl GetTrafficList {
    pub fn new(site_id: impl Into<String>, id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
            id: id.into(),
        }
    }
}

impl Endpoint for GetTrafficList {
    const PATH: &'static str = "sites/{site_id}/traffic-matching-lists/{id}";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = TrafficList;

    fn build_path(&self) -> String {
        format!(
            "sites/{}/traffic-matching-lists/{}",
            encode_id(&self.site_id),
            encode_id(&self.id)
        )
    }
}

/// Request body for creating or updating a traffic matching list.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct TrafficListRequest {
    pub name: String,
    #[serde(flatten)]
    pub matching: TrafficListItems,
}

impl TrafficListRequest {
    /// Create a request with the matching items for one list type.
    pub fn new(name: impl Into<String>, matching: TrafficListItems) -> Self {
        Self {
            name: name.into(),
            matching,
        }
    }
}

/// Create a new traffic matching list within a site.
/// Endpoint: POST /v1/sites/{siteId}/traffic-matching-lists
#[derive(Debug, Clone)]
pub struct CreateTrafficList {
    pub site_id: String,
    pub request: TrafficListRequest,
}

impl CreateTrafficList {
    pub fn new(site_id: impl Into<String>, request: TrafficListRequest) -> Self {
        Self {
            site_id: site_id.into(),
            request,
        }
    }
}

impl Endpoint for CreateTrafficList {
    const PATH: &'static str = "sites/{site_id}/traffic-matching-lists";
    const METHOD: HttpMethod = HttpMethod::Post;
    type Response = MutationResponse<TrafficList>;

    fn build_path(&self) -> String {
        format!("sites/{}/traffic-matching-lists", encode_id(&self.site_id))
    }

    fn request_body(&self) -> Result<Option<Value>, serde_json::Error> {
        Ok(Some(serde_json::to_value(&self.request)?))
    }
}

/// Update an existing traffic matching list within a site.
/// Endpoint: PUT /v1/sites/{siteId}/traffic-matching-lists/{id}
#[derive(Debug, Clone)]
pub struct UpdateTrafficList {
    pub site_id: String,
    pub id: String,
    pub request: TrafficListRequest,
}

impl UpdateTrafficList {
    pub fn new(
        site_id: impl Into<String>,
        id: impl Into<String>,
        request: TrafficListRequest,
    ) -> Self {
        Self {
            site_id: site_id.into(),
            id: id.into(),
            request,
        }
    }
}

impl Endpoint for UpdateTrafficList {
    const PATH: &'static str = "sites/{site_id}/traffic-matching-lists/{id}";
    const METHOD: HttpMethod = HttpMethod::Put;
    type Response = MutationResponse<TrafficList>;

    fn build_path(&self) -> String {
        format!(
            "sites/{}/traffic-matching-lists/{}",
            encode_id(&self.site_id),
            encode_id(&self.id)
        )
    }

    fn request_body(&self) -> Result<Option<Value>, serde_json::Error> {
        Ok(Some(serde_json::to_value(&self.request)?))
    }
}

/// Delete a traffic matching list within a site.
/// Endpoint: DELETE /v1/sites/{siteId}/traffic-matching-lists/{id}
#[derive(Debug, Clone)]
pub struct DeleteTrafficList {
    pub site_id: String,
    pub id: String,
}

impl DeleteTrafficList {
    pub fn new(site_id: impl Into<String>, id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
            id: id.into(),
        }
    }
}

impl Endpoint for DeleteTrafficList {
    const PATH: &'static str = "sites/{site_id}/traffic-matching-lists/{id}";
    const METHOD: HttpMethod = HttpMethod::Delete;
    type Response = DeleteResponse;

    fn build_path(&self) -> String {
        format!(
            "sites/{}/traffic-matching-lists/{}",
            encode_id(&self.site_id),
            encode_id(&self.id)
        )
    }
}
