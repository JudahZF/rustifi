use serde::{Deserialize, Deserializer};
use std::fmt;

/// Hotspot voucher for guest network access. `Debug` output redacts the code.
#[derive(Clone, PartialEq, Eq)]
pub struct Voucher {
    /// Unique voucher identifier.
    pub id: String,

    /// Human-readable voucher code for guest entry.
    pub code: String,

    /// Whether the voucher has been redeemed.
    pub used: bool,

    /// Access duration in minutes once activated.
    pub duration_minutes: Option<u32>,

    /// Data usage limit in megabytes.
    pub data_limit_mb: Option<u64>,

    /// Download bandwidth limit in kbps.
    pub bandwidth_limit_down: Option<u64>,

    /// Upload bandwidth limit in kbps.
    pub bandwidth_limit_up: Option<u64>,

    /// Optional admin note for the voucher.
    pub note: Option<String>,

    /// ISO 8601 timestamp when the voucher was created.
    pub created_at: Option<String>,

    /// ISO 8601 timestamp when the voucher was redeemed.
    pub used_at: Option<String>,

    /// How many different guests can use the voucher. `None` means no limit.
    pub authorized_guest_limit: Option<u64>,

    /// How many guests have used the voucher.
    pub authorized_guest_count: u64,

    /// Whether the voucher has expired and no longer grants access.
    pub expired: bool,

    /// ISO 8601 timestamp when the voucher expires and its guests lose access.
    pub expires_at: Option<String>,
}

/// Hand-written so the voucher code never ends up in logs.
impl fmt::Debug for Voucher {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Voucher")
            .field("id", &self.id)
            .field("code", &"<redacted>")
            .field("used", &self.used)
            .field("duration_minutes", &self.duration_minutes)
            .field("data_limit_mb", &self.data_limit_mb)
            .field("bandwidth_limit_down", &self.bandwidth_limit_down)
            .field("bandwidth_limit_up", &self.bandwidth_limit_up)
            .field("note", &self.note)
            .field("created_at", &self.created_at)
            .field("used_at", &self.used_at)
            .field("authorized_guest_limit", &self.authorized_guest_limit)
            .field("authorized_guest_count", &self.authorized_guest_count)
            .field("expired", &self.expired)
            .field("expires_at", &self.expires_at)
            .finish()
    }
}

impl<'de> Deserialize<'de> for Voucher {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Body {
            id: String,
            code: String,
            used: Option<bool>,
            #[serde(rename = "timeLimitMinutes", alias = "durationMinutes")]
            duration_minutes: Option<u32>,
            #[serde(rename = "dataUsageLimitMBytes", alias = "dataLimitMb")]
            data_limit_mb: Option<u64>,
            #[serde(rename = "rxRateLimitKbps", alias = "bandwidthLimitDown")]
            bandwidth_limit_down: Option<u64>,
            #[serde(rename = "txRateLimitKbps", alias = "bandwidthLimitUp")]
            bandwidth_limit_up: Option<u64>,
            #[serde(rename = "name", alias = "note")]
            note: Option<String>,
            created_at: Option<String>,
            #[serde(rename = "activatedAt", alias = "usedAt")]
            used_at: Option<String>,
            authorized_guest_limit: Option<u64>,
            authorized_guest_count: Option<u64>,
            expired: Option<bool>,
            expires_at: Option<String>,
        }

        let body = Body::deserialize(deserializer)?;
        Ok(Self {
            id: body.id,
            code: body.code,
            used: body.used.unwrap_or_else(|| {
                body.used_at.is_some() || body.authorized_guest_count.is_some_and(|n| n > 0)
            }),
            duration_minutes: body.duration_minutes,
            data_limit_mb: body.data_limit_mb,
            bandwidth_limit_down: body.bandwidth_limit_down,
            bandwidth_limit_up: body.bandwidth_limit_up,
            note: body.note,
            created_at: body.created_at,
            used_at: body.used_at,
            authorized_guest_limit: body.authorized_guest_limit,
            authorized_guest_count: body.authorized_guest_count.unwrap_or_default(),
            expired: body.expired.unwrap_or_default(),
            expires_at: body.expires_at,
        })
    }
}
