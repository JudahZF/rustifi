use super::common::{ModelKey, ProtectDeviceState};
use crate::models::common::MacAddress;
use serde::{Deserialize, Serialize};

/// A Protect viewer (ViewPort) as returned by `GET /viewers` and `GET /viewers/{id}`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Viewer {
    pub id: String,
    #[serde(default)]
    pub model_key: ModelKey,
    #[serde(default)]
    pub state: ProtectDeviceState,
    /// Device name, empty if the console reports null.
    #[serde(default, deserialize_with = "super::de::null_to_default")]
    pub name: String,
    /// Model name reported by Protect.
    #[serde(default, rename = "type")]
    pub type_field: Option<String>,
    /// Stable device GUID, when known.
    #[serde(default)]
    pub guid: Option<String>,
    #[serde(default)]
    pub mac: Option<MacAddress>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub firmware_version: Option<String>,
    /// ID of the liveview currently shown on this viewer.
    #[serde(default)]
    pub liveview: Option<String>,
    /// Maximum number of simultaneous streams.
    #[serde(default)]
    pub stream_limit: Option<u64>,
}

/// Partial update body for `PATCH /viewers/{id}`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ViewerPatch {
    pub name: Option<String>,
    /// Liveview ID to display.
    pub liveview: Option<String>,
    /// Send `liveview: null` when no replacement ID is supplied.
    pub clear_liveview: bool,
}

impl Serialize for ViewerPatch {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        // Keep the public Option<String> field source-compatible with existing assignments.
        #[derive(Serialize)]
        struct Body<'a> {
            #[serde(skip_serializing_if = "Option::is_none")]
            name: Option<&'a str>,
            #[allow(clippy::option_option)]
            #[serde(skip_serializing_if = "Option::is_none")]
            liveview: Option<Option<&'a str>>,
        }
        Body {
            name: self.name.as_deref(),
            liveview: self
                .liveview
                .as_deref()
                .map(Some)
                .or_else(|| self.clear_liveview.then_some(None)),
        }
        .serialize(serializer)
    }
}
