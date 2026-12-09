use serde::{de::Error as _, Deserialize};
use serde_json::Value;

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct ApiResponse<T> {
    pub data: T,
    #[serde(default)]
    pub meta: Option<ResponseMeta>,
    #[serde(default)]
    pub errors: Option<Vec<ApiError>>,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct ResponseMeta {
    pub rc: String,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct ApiError {
    pub code: String,
    pub message: String,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct PaginatedResponse<T> {
    pub data: Vec<T>,
    pub meta: PaginationMeta,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct PaginationMeta {
    pub total_count: usize,
    pub first: usize,
    pub last: usize,
}

/// Response format for site-scoped endpoints in the new API.
/// Pagination fields are at the top level (not nested in meta).
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SiteResponse<T> {
    pub data: Vec<T>,
    #[serde(default)]
    pub offset: usize,
    #[serde(default)]
    pub limit: usize,
    #[serde(default)]
    pub count: usize,
    #[serde(default)]
    pub total_count: usize,
}

impl<T> SiteResponse<T> {
    /// Check if there are more pages available.
    pub fn has_more(&self) -> bool {
        self.next_offset().is_some()
    }

    /// Get the next offset, advancing by the number of items received.
    pub fn next_offset(&self) -> Option<usize> {
        if self.data.is_empty() {
            return None;
        }

        self.offset
            .checked_add(self.data.len())
            .filter(|&offset| offset < self.total_count)
    }
}

pub type ListResponse<T> = ApiResponse<Vec<T>>;
pub type SingleResponse<T> = ApiResponse<T>;

/// Response for create/update operations that return the created or updated entity.
/// Accepts a bare entity or an object whose only field is `data`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MutationResponse<T> {
    pub data: T,
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for MutationResponse<T> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let entity = match Value::deserialize(deserializer)? {
            Value::Object(mut fields) if fields.len() == 1 => {
                fields.remove("data").unwrap_or(Value::Object(fields))
            }
            value => value,
        };
        let data = T::deserialize(entity).map_err(D::Error::custom)?;
        Ok(Self { data })
    }
}

/// Response for delete operations.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", from = "Option<DeleteResponseBody>")]
pub struct DeleteResponse {
    pub http_status_code: Option<u16>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DeleteResponseBody {
    http_status_code: Option<u16>,
}

impl From<Option<DeleteResponseBody>> for DeleteResponse {
    fn from(body: Option<DeleteResponseBody>) -> Self {
        Self {
            http_status_code: body.and_then(|body| body.http_status_code),
        }
    }
}

/// Empty response for operations that don't return data.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(from = "Option<EmptyResponseBody>")]
pub struct EmptyResponse {}

#[derive(Deserialize)]
struct EmptyResponseBody {}

impl From<Option<EmptyResponseBody>> for EmptyResponse {
    fn from(_: Option<EmptyResponseBody>) -> Self {
        Self {}
    }
}

/// Response for action operations that return a status.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ActionResponse {
    #[serde(default)]
    pub success: bool,
    #[serde(default)]
    pub message: Option<String>,
}
