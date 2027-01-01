use crate::api::clients::GuestAuthorization;
use crate::models::common::MacAddress;
use serde::Deserialize;
use std::fmt;

/// A guest whose Hotspot access is active. Each entry is one guest
/// authorization.
/// Endpoint: GET /v1/sites/{siteId}/hotspot/guests
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct HotspotGuest {
    /// ID of the guest authorization.
    pub id: String,

    /// MAC address of the guest's device, in lowercase.
    pub mac_address: MacAddress,

    /// How, when, and with which limits the guest was authorized.
    pub authorization: GuestAuthorization,

    /// What the guest entered on the Hotspot portal. `None` when nothing was
    /// entered.
    #[serde(default)]
    pub guest_details: Option<HotspotGuestDetails>,

    /// The guest's own WiFi password, when personal WiFi passwords are on.
    #[serde(default)]
    pub personal_wifi_password: Option<PersonalWifiPassword>,
}

/// What a guest entered on the Hotspot portal.
///
/// The name and email address are only sent to admin API keys, and only when
/// the site's guest data consent allows sharing them.
#[derive(Debug, Clone, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct HotspotGuestDetails {
    #[serde(default)]
    pub first_name: Option<String>,

    #[serde(default)]
    pub last_name: Option<String>,

    #[serde(default)]
    pub email: Option<String>,

    #[serde(default)]
    pub room_number: Option<String>,
}

/// A guest's personal WiFi password. `Debug` output redacts the password.
#[derive(Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PersonalWifiPassword {
    /// Name of the WiFi the password joins.
    pub ssid: String,

    /// Whether the guest chose the password on the Hotspot portal.
    pub chosen_by_guest: bool,

    /// The password. `None` for read-only API keys and for a password the
    /// guest chose.
    #[serde(default)]
    pub password: Option<String>,
}

/// Hand-written so the password never ends up in logs.
impl fmt::Debug for PersonalWifiPassword {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PersonalWifiPassword")
            .field("ssid", &self.ssid)
            .field("chosen_by_guest", &self.chosen_by_guest)
            .field("password", &self.password.as_ref().map(|_| "<redacted>"))
            .finish()
    }
}
