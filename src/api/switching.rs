use crate::api::encode_id;
use crate::api::endpoint::{Endpoint, HttpMethod};
use crate::models::switching::{Lag, McLagDomain, SwitchStack};
use crate::response::SiteResponse;

fn page_params(
    offset: Option<usize>,
    limit: Option<usize>,
    filter: Option<&str>,
) -> Vec<(&'static str, String)> {
    [
        ("offset", offset.map(|offset| offset.to_string())),
        ("limit", limit.map(|limit| limit.to_string())),
        ("filter", filter.map(str::to_owned)),
    ]
    .into_iter()
    .filter_map(|(name, value)| Some((name, value?)))
    .collect()
}

/// Fetch a page of the LAGs on a site.
/// Endpoint: GET /v1/sites/{siteId}/switching/lags
#[derive(Debug, Clone)]
pub struct GetLags {
    pub site_id: String,
    pub offset: Option<usize>,
    pub limit: Option<usize>,
    pub filter: Option<String>,
}

impl GetLags {
    pub fn new(site_id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
            offset: None,
            limit: None,
            filter: None,
        }
    }

    pub fn with_pagination(site_id: impl Into<String>, offset: usize, limit: usize) -> Self {
        Self::new(site_id).offset(offset).limit(limit)
    }

    /// Number of items to skip. The controller defaults to 0.
    #[must_use]
    pub fn offset(mut self, offset: usize) -> Self {
        self.offset = Some(offset);
        self
    }

    /// Page size, up to 200. The controller defaults to 25.
    #[must_use]
    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Return only LAGs that match a filter expression, such as
    /// `type.eq('LOCAL')`.
    ///
    /// Filterable properties: `id`, `type`, `switchStackId`, `mcLagDomainId`,
    /// `members.deviceId`, `members.portIdxs`, and `metadata.origin`.
    #[must_use]
    pub fn filter(mut self, filter: impl Into<String>) -> Self {
        self.filter = Some(filter.into());
        self
    }
}

impl Endpoint for GetLags {
    const PATH: &'static str = "sites/{site_id}/switching/lags";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = SiteResponse<Lag>;

    fn build_path(&self) -> String {
        format!("sites/{}/switching/lags", encode_id(&self.site_id))
    }

    fn query_params(&self) -> Vec<(&'static str, String)> {
        page_params(self.offset, self.limit, self.filter.as_deref())
    }
}

/// Fetch a specific LAG by ID within a site.
/// Endpoint: GET /v1/sites/{siteId}/switching/lags/{id}
#[derive(Debug, Clone)]
pub struct GetLag {
    pub site_id: String,
    pub id: String,
}

impl GetLag {
    pub fn new(site_id: impl Into<String>, id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
            id: id.into(),
        }
    }
}

impl Endpoint for GetLag {
    const PATH: &'static str = "sites/{site_id}/switching/lags/{id}";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = Lag;

    fn build_path(&self) -> String {
        format!(
            "sites/{}/switching/lags/{}",
            encode_id(&self.site_id),
            encode_id(&self.id)
        )
    }
}

/// Fetch a page of the MC-LAG domains on a site.
/// Endpoint: GET /v1/sites/{siteId}/switching/mc-lag-domains
#[derive(Debug, Clone)]
pub struct GetMcLagDomains {
    pub site_id: String,
    pub offset: Option<usize>,
    pub limit: Option<usize>,
    pub filter: Option<String>,
}

impl GetMcLagDomains {
    pub fn new(site_id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
            offset: None,
            limit: None,
            filter: None,
        }
    }

    pub fn with_pagination(site_id: impl Into<String>, offset: usize, limit: usize) -> Self {
        Self::new(site_id).offset(offset).limit(limit)
    }

    /// Number of items to skip. The controller defaults to 0.
    #[must_use]
    pub fn offset(mut self, offset: usize) -> Self {
        self.offset = Some(offset);
        self
    }

    /// Page size, up to 200. The controller defaults to 25.
    #[must_use]
    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Return only MC-LAG domains that match a filter expression, such as
    /// `name.like('core*')`.
    ///
    /// Filterable properties: `id`, `name`, `peers.deviceId`, and
    /// `metadata.origin`.
    #[must_use]
    pub fn filter(mut self, filter: impl Into<String>) -> Self {
        self.filter = Some(filter.into());
        self
    }
}

impl Endpoint for GetMcLagDomains {
    const PATH: &'static str = "sites/{site_id}/switching/mc-lag-domains";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = SiteResponse<McLagDomain>;

    fn build_path(&self) -> String {
        format!(
            "sites/{}/switching/mc-lag-domains",
            encode_id(&self.site_id)
        )
    }

    fn query_params(&self) -> Vec<(&'static str, String)> {
        page_params(self.offset, self.limit, self.filter.as_deref())
    }
}

/// Fetch a specific MC-LAG domain by ID within a site.
/// Endpoint: GET /v1/sites/{siteId}/switching/mc-lag-domains/{id}
#[derive(Debug, Clone)]
pub struct GetMcLagDomain {
    pub site_id: String,
    pub id: String,
}

impl GetMcLagDomain {
    pub fn new(site_id: impl Into<String>, id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
            id: id.into(),
        }
    }
}

impl Endpoint for GetMcLagDomain {
    const PATH: &'static str = "sites/{site_id}/switching/mc-lag-domains/{id}";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = McLagDomain;

    fn build_path(&self) -> String {
        format!(
            "sites/{}/switching/mc-lag-domains/{}",
            encode_id(&self.site_id),
            encode_id(&self.id)
        )
    }
}

/// Fetch a page of the switch stacks on a site.
/// Endpoint: GET /v1/sites/{siteId}/switching/switch-stacks
#[derive(Debug, Clone)]
pub struct GetSwitchStacks {
    pub site_id: String,
    pub offset: Option<usize>,
    pub limit: Option<usize>,
    pub filter: Option<String>,
}

impl GetSwitchStacks {
    pub fn new(site_id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
            offset: None,
            limit: None,
            filter: None,
        }
    }

    pub fn with_pagination(site_id: impl Into<String>, offset: usize, limit: usize) -> Self {
        Self::new(site_id).offset(offset).limit(limit)
    }

    /// Number of items to skip. The controller defaults to 0.
    #[must_use]
    pub fn offset(mut self, offset: usize) -> Self {
        self.offset = Some(offset);
        self
    }

    /// Page size, up to 200. The controller defaults to 25.
    #[must_use]
    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Return only switch stacks that match a filter expression, such as
    /// `name.like('core*')`.
    ///
    /// Filterable properties: `id`, `name`, `units.id`, `units.macAddress`, and
    /// `metadata.origin`.
    #[must_use]
    pub fn filter(mut self, filter: impl Into<String>) -> Self {
        self.filter = Some(filter.into());
        self
    }
}

impl Endpoint for GetSwitchStacks {
    const PATH: &'static str = "sites/{site_id}/switching/switch-stacks";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = SiteResponse<SwitchStack>;

    fn build_path(&self) -> String {
        format!("sites/{}/switching/switch-stacks", encode_id(&self.site_id))
    }

    fn query_params(&self) -> Vec<(&'static str, String)> {
        page_params(self.offset, self.limit, self.filter.as_deref())
    }
}

/// Fetch a specific switch stack by ID within a site.
/// Endpoint: GET /v1/sites/{siteId}/switching/switch-stacks/{id}
#[derive(Debug, Clone)]
pub struct GetSwitchStack {
    pub site_id: String,
    pub id: String,
}

impl GetSwitchStack {
    pub fn new(site_id: impl Into<String>, id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
            id: id.into(),
        }
    }
}

impl Endpoint for GetSwitchStack {
    const PATH: &'static str = "sites/{site_id}/switching/switch-stacks/{id}";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = SwitchStack;

    fn build_path(&self) -> String {
        format!(
            "sites/{}/switching/switch-stacks/{}",
            encode_id(&self.site_id),
            encode_id(&self.id)
        )
    }
}
