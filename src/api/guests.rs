use crate::api::encode_id;
use crate::api::endpoint::{Endpoint, HttpMethod};
use crate::models::guest::{HotspotGuest, PersonalWifiPassword};
use crate::response::SiteResponse;
use serde::Deserialize;
use serde_json::Value;

/// List the guests whose Hotspot access is active, earliest sign-in first.
/// Endpoint: GET /v1/sites/{siteId}/hotspot/guests
///
/// The controller returns at most 10,000 matching guests over all pages and
/// leaves out those whose access ends soonest. Narrow the list with
/// [`filter`](Self::filter) on `authorization.expiresAt` or
/// `authorization.authorizedAt` when more match.
#[derive(Debug, Clone)]
pub struct GetHotspotGuests {
    pub site_id: String,
    pub offset: Option<usize>,
    pub limit: Option<usize>,
    pub filter: Option<String>,
}

impl GetHotspotGuests {
    /// List the guests of a site.
    pub fn new(site_id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
            offset: None,
            limit: None,
            filter: None,
        }
    }

    /// Number of guests to skip (controller default: 0).
    #[must_use]
    pub fn offset(mut self, offset: usize) -> Self {
        self.offset = Some(offset);
        self
    }

    /// Page size (controller default: 25, maximum: 200).
    #[must_use]
    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Return only matching guests, e.g. `guestDetails.roomNumber.eq('101')`.
    ///
    /// Filterable properties: `id`, `macAddress`, `authorization.authorizedAt`,
    /// `authorization.expiresAt`, `authorization.voucherId`, and
    /// `guestDetails.roomNumber`.
    #[must_use]
    pub fn filter(mut self, filter: impl Into<String>) -> Self {
        self.filter = Some(filter.into());
        self
    }
}

impl Endpoint for GetHotspotGuests {
    const PATH: &'static str = "sites/{site_id}/hotspot/guests";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = SiteResponse<HotspotGuest>;

    fn build_path(&self) -> String {
        format!("sites/{}/hotspot/guests", encode_id(&self.site_id))
    }

    fn query_params(&self) -> Vec<(&'static str, String)> {
        let mut params = vec![];
        if let Some(offset) = self.offset {
            params.push(("offset", offset.to_string()));
        }
        if let Some(limit) = self.limit {
            params.push(("limit", limit.to_string()));
        }
        if let Some(filter) = &self.filter {
            params.push(("filter", filter.clone()));
        }
        params
    }
}

/// Fetch a guest whose Hotspot access is active.
/// Endpoint: GET /v1/sites/{siteId}/hotspot/guests/{guestId}
#[derive(Debug, Clone)]
pub struct GetHotspotGuest {
    pub site_id: String,
    pub guest_id: String,
}

impl GetHotspotGuest {
    pub fn new(site_id: impl Into<String>, guest_id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
            guest_id: guest_id.into(),
        }
    }
}

impl Endpoint for GetHotspotGuest {
    const PATH: &'static str = "sites/{site_id}/hotspot/guests/{guest_id}";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = HotspotGuest;

    fn build_path(&self) -> String {
        guest_path(&self.site_id, &self.guest_id)
    }
}

/// Result of ending guest access.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct EndedGuestAccess {
    /// Number of guest devices whose access ended in this call.
    pub unauthorized_guest_device_count: u64,
}

/// End the network access of one guest's device, also when it is offline.
/// Endpoint: DELETE /v1/sites/{siteId}/hotspot/guests/{guestId}
///
/// Every active authorization of the device ends and the device is
/// disconnected. The guest stays in the Hotspot guest history.
#[derive(Debug, Clone)]
pub struct EndHotspotGuestAccess {
    pub site_id: String,
    pub guest_id: String,
}

impl EndHotspotGuestAccess {
    pub fn new(site_id: impl Into<String>, guest_id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
            guest_id: guest_id.into(),
        }
    }
}

impl Endpoint for EndHotspotGuestAccess {
    const PATH: &'static str = "sites/{site_id}/hotspot/guests/{guest_id}";
    const METHOD: HttpMethod = HttpMethod::Delete;
    type Response = EndedGuestAccess;

    fn build_path(&self) -> String {
        guest_path(&self.site_id, &self.guest_id)
    }
}

/// End network access for **every** guest device that matches a filter.
/// Endpoint: DELETE /v1/sites/{siteId}/hotspot/guests
///
/// Each call ends up to 500 devices. Repeat it until
/// [`unauthorized_guest_device_count`](EndedGuestAccess::unauthorized_guest_device_count)
/// is 0. A failed call is safe to repeat.
///
/// To end the guests of a voucher, call this before deleting the voucher: once
/// it is deleted, its guests no longer match `authorization.voucherId`.
#[derive(Debug, Clone)]
pub struct EndHotspotGuestAccessByFilter {
    pub site_id: String,
    pub filter: String,
}

impl EndHotspotGuestAccessByFilter {
    /// `filter` selects the guests, e.g. `guestDetails.roomNumber.eq('101')`
    /// or `macAddress.eq('aa:bb:cc:dd:ee:ff')` (lowercase with colons). It
    /// takes the same properties as [`GetHotspotGuests::filter`], so list the
    /// guests first to preview the match.
    pub fn new(site_id: impl Into<String>, filter: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
            filter: filter.into(),
        }
    }
}

impl Endpoint for EndHotspotGuestAccessByFilter {
    const PATH: &'static str = "sites/{site_id}/hotspot/guests";
    const METHOD: HttpMethod = HttpMethod::Delete;
    type Response = EndedGuestAccess;

    fn build_path(&self) -> String {
        format!("sites/{}/hotspot/guests", encode_id(&self.site_id))
    }

    fn query_params(&self) -> Vec<(&'static str, String)> {
        vec![("filter", self.filter.clone())]
    }

    /// Bulk deletes never send a blank filter: the API does not define what
    /// it would match.
    fn request_body(&self) -> Result<Option<Value>, serde_json::Error> {
        if self.filter.trim().is_empty() {
            return Err(serde::ser::Error::custom("a bulk delete needs a filter"));
        }
        Ok(None)
    }
}

/// Give a guest a new generated personal WiFi password, also when the guest
/// has none yet.
/// Endpoint: POST /v1/sites/{siteId}/hotspot/guests/{guestId}/personal-wifi-password
///
/// Within seconds the old password no longer lets a device join. The
/// controller answers 409 when personal WiFi passwords are off, their WiFi
/// cannot be used, or the site has reached its limit of active passwords.
#[derive(Debug, Clone)]
pub struct IssuePersonalWifiPassword {
    pub site_id: String,
    pub guest_id: String,
}

impl IssuePersonalWifiPassword {
    pub fn new(site_id: impl Into<String>, guest_id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
            guest_id: guest_id.into(),
        }
    }
}

impl Endpoint for IssuePersonalWifiPassword {
    const PATH: &'static str = "sites/{site_id}/hotspot/guests/{guest_id}/personal-wifi-password";
    const METHOD: HttpMethod = HttpMethod::Post;
    type Response = PersonalWifiPassword;

    fn build_path(&self) -> String {
        password_path(&self.site_id, &self.guest_id)
    }
}

/// Remove a guest's personal WiFi password.
/// Endpoint: DELETE /v1/sites/{siteId}/hotspot/guests/{guestId}/personal-wifi-password
///
/// The guest's Hotspot access stays, and while it lasts the guest can get a
/// new password on the Hotspot portal. To stop that, use
/// [`EndHotspotGuestAccess`]. The response body is empty.
#[derive(Debug, Clone)]
pub struct RevokePersonalWifiPassword {
    pub site_id: String,
    pub guest_id: String,
}

impl RevokePersonalWifiPassword {
    pub fn new(site_id: impl Into<String>, guest_id: impl Into<String>) -> Self {
        Self {
            site_id: site_id.into(),
            guest_id: guest_id.into(),
        }
    }
}

impl Endpoint for RevokePersonalWifiPassword {
    const PATH: &'static str = "sites/{site_id}/hotspot/guests/{guest_id}/personal-wifi-password";
    const METHOD: HttpMethod = HttpMethod::Delete;
    type Response = Option<Value>;

    fn build_path(&self) -> String {
        password_path(&self.site_id, &self.guest_id)
    }
}

fn guest_path(site_id: &str, guest_id: &str) -> String {
    format!(
        "sites/{}/hotspot/guests/{}",
        encode_id(site_id),
        encode_id(guest_id)
    )
}

fn password_path(site_id: &str, guest_id: &str) -> String {
    format!("{}/personal-wifi-password", guest_path(site_id, guest_id))
}
