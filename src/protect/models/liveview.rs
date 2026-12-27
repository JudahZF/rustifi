use super::common::ModelKey;
use serde::{Deserialize, Serialize, Serializer};

/// A Protect live view, as returned by the `/liveviews` endpoints and sent to
/// create or patch one.
///
/// The spec requires every field in the request bodies too, so to change a
/// live view, fetch it, edit the fields and send the whole object back.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Liveview {
    pub id: String,
    /// Always sent as `liveview`, whatever value is set here.
    #[serde(default, serialize_with = "serialize_model_key")]
    pub model_key: ModelKey,
    pub name: String,
    /// Whether this is the default live view for all viewers.
    pub is_default: bool,
    /// Whether this live view is available system-wide to all users.
    pub is_global: bool,
    /// ID of the user who owns this live view.
    pub owner: String,
    /// Number of slots (1-26), which also determines the layout.
    pub layout: u8,
    /// Cameras and cycling settings for each slot.
    pub slots: Vec<LiveviewSlot>,
}

impl Liveview {
    /// A live view that is neither the default nor global.
    ///
    /// The spec also requires an `id` when creating a live view. Use the
    /// returned object's `id` afterwards, as the console may assign its own.
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        owner: impl Into<String>,
        layout: u8,
        slots: Vec<LiveviewSlot>,
    ) -> Self {
        Self {
            id: id.into(),
            model_key: ModelKey::Liveview,
            name: name.into(),
            is_default: false,
            is_global: false,
            owner: owner.into(),
            layout,
            slots,
        }
    }

    /// Set whether this is the default live view for all viewers.
    #[must_use]
    pub fn is_default(mut self, is_default: bool) -> Self {
        self.is_default = is_default;
        self
    }

    /// Set whether this live view is available system-wide to all users.
    #[must_use]
    pub fn is_global(mut self, is_global: bool) -> Self {
        self.is_global = is_global;
        self
    }
}

/// The spec fixes `modelKey` to this constant.
#[allow(clippy::trivially_copy_pass_by_ref)] // Signature required by serde.
fn serialize_model_key<S: Serializer>(_: &ModelKey, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str("liveview")
}

/// The cameras shown in one slot of a live view, and how to cycle them.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LiveviewSlot {
    /// IDs of the cameras shown in this slot.
    pub cameras: Vec<String>,
    pub cycle_mode: LiveviewCycleMode,
    /// Seconds to show each camera before switching to the next.
    pub cycle_interval: f64,
}

impl LiveviewSlot {
    pub fn new(cameras: Vec<String>, cycle_mode: LiveviewCycleMode, cycle_interval: f64) -> Self {
        Self {
            cameras,
            cycle_mode,
            cycle_interval,
        }
    }
}

/// What makes a live view slot switch to its next camera.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum LiveviewCycleMode {
    /// Motion events.
    Motion,
    /// A strict time interval.
    Time,
    /// A value this crate does not know. It cannot be sent in requests.
    #[serde(other, skip_serializing)]
    #[default]
    Unknown,
}
