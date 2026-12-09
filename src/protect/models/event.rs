use super::common::ModelKey;
use serde::{Deserialize, Deserializer};

/// Envelope for messages received on the Protect WebSocket subscriptions.
///
/// Both `/subscribe/events` and `/subscribe/devices` deliver frames shaped as
/// `{"type": "...", "item": {...}}`. Device frames also support the
/// `remove` action.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct WsMessage<T> {
    #[serde(rename = "type")]
    pub action: WsAction,
    pub item: T,
}

/// The action discriminator on a WebSocket frame.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum WsAction {
    Add,
    Update,
    Remove,
    #[serde(other)]
    #[default]
    Unknown,
}

/// A motion, smart-detection, doorbell, or connectivity event.
///
/// Delivered via the `/subscribe/events` WebSocket. Events arrive as an `add`
/// when they start and an `update` (with `end` set) when they finish.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ProtectEvent {
    pub id: String,
    #[serde(default)]
    pub model_key: ModelKey,
    #[serde(default, rename = "type")]
    pub event_type: ProtectEventType,
    /// Event start, epoch milliseconds.
    #[serde(default)]
    pub start: i64,
    /// Event end, epoch milliseconds. `None` while the event is ongoing.
    #[serde(default)]
    pub end: Option<i64>,
    /// ID of the device that produced the event.
    #[serde(default)]
    pub device: String,
    #[serde(default, deserialize_with = "deserialize_smart_detect_types")]
    pub smart_detect_types: Vec<SmartDetectType>,
}

fn deserialize_smart_detect_types<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<SmartDetectType>, D::Error> {
    Option::deserialize(deserializer).map(Option::unwrap_or_default)
}

/// The kind of a Protect event.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum ProtectEventType {
    Motion,
    SmartDetectZone,
    SmartDetectLine,
    /// Doorbell ring.
    #[serde(rename = "ring", alias = "doorbell")]
    Doorbell,
    Disconnect,
    #[serde(other)]
    #[default]
    Unknown,
}

/// Object classes recognized by smart detection.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum SmartDetectType {
    Person,
    Vehicle,
    Animal,
    Face,
    Package,
    LicensePlate,
    #[serde(other)]
    #[default]
    Unknown,
}

/// A partial device-state patch from the `/subscribe/devices` WebSocket.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeviceUpdate {
    /// ID for a single-device update. Use [`Self::device_ids`] for bulk updates.
    pub id: String,
    pub model_key: ModelKey,
    /// Changed fields. For bulk updates, this also holds the original ID array.
    pub fields: serde_json::Map<String, serde_json::Value>,
}

impl DeviceUpdate {
    /// Iterate over the affected device IDs in a single or bulk update.
    pub fn device_ids(&self) -> impl Iterator<Item = &str> {
        let single = (!self.id.is_empty()).then_some(self.id.as_str());
        let bulk = self
            .fields
            .get("id")
            .and_then(serde_json::Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(serde_json::Value::as_str);

        single.into_iter().chain(bulk)
    }
}

impl<'de> Deserialize<'de> for DeviceUpdate {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum DeviceIds {
            Single(String),
            Bulk(Vec<String>),
        }

        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Body {
            id: Option<DeviceIds>,
            #[serde(default)]
            model_key: ModelKey,
            #[serde(flatten)]
            fields: serde_json::Map<String, serde_json::Value>,
        }

        let Body {
            id,
            model_key,
            mut fields,
        } = Body::deserialize(deserializer)?;
        let id = match id {
            Some(DeviceIds::Single(id)) => id,
            Some(DeviceIds::Bulk(ids)) => {
                fields.insert("id".to_owned(), ids.into());
                String::new()
            }
            None => String::new(),
        };
        Ok(Self {
            id,
            model_key,
            fields,
        })
    }
}
