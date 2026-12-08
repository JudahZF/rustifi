use serde::{Deserialize, Deserializer};

/// Hotspot voucher for guest network access.
#[derive(Debug, Clone, PartialEq, Eq)]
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
        }

        let body = Body::deserialize(deserializer)?;
        Ok(Self {
            id: body.id,
            code: body.code,
            used: body.used.unwrap_or_else(|| body.used_at.is_some()),
            duration_minutes: body.duration_minutes,
            data_limit_mb: body.data_limit_mb,
            bandwidth_limit_down: body.bandwidth_limit_down,
            bandwidth_limit_up: body.bandwidth_limit_up,
            note: body.note,
            created_at: body.created_at,
            used_at: body.used_at,
        })
    }
}
