use crate::api::endpoint::{Endpoint, HttpMethod};
use crate::models::Site;
use crate::response::ApiResponse;

/// Fetch sites from the controller. Use `GetSites.page()` to include
/// pagination metadata, or chain `.offset()`, `.limit()` and `.filter()`.
///
/// Use `.filter()` with `id`, `internalReference`, or `name`.
#[derive(Debug, Clone, Default)]
pub struct GetSites;

impl GetSites {
    /// Start a request with the controller's default paging and no filter.
    pub fn new() -> Self {
        Self
    }
}

impl Endpoint for GetSites {
    const PATH: &'static str = "sites";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = ApiResponse<Vec<Site>>;
}
