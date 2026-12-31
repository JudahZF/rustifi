use super::common::ModelKey;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer};
use serde_json::Value;

/// Envelope for messages received on the Protect WebSocket subscriptions.
///
/// `/subscribe/events`, `/subscribe/devices`, and `/subscribe/updates` all
/// deliver frames shaped as `{"type": "...", "item": {...}}`. Events are only
/// added and updated; the other models also support the `remove` action.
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

/// A camera, sensor, light, relay, alarm hub, or access event.
///
/// Delivered via the `/subscribe/events` WebSocket, and via
/// `/subscribe/updates` when subscribed to [`ModelKey::Event`]. Events arrive as an `add`
/// when they start and an `update` (with `end` set) when they finish.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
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
    /// Details that depend on `event_type`, such as the measured sensor value.
    #[serde(default, deserialize_with = "deserialize_lenient")]
    pub metadata: Option<EventMetadata>,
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
    /// Camera motion.
    Motion,
    SmartDetectZone,
    SmartDetectLine,
    /// An object stayed in a loitering zone.
    SmartDetectLoiterZone,
    /// Smart detection based on the audio feed.
    SmartAudioDetect,
    /// Doorbell ring.
    #[serde(rename = "ring", alias = "doorbell")]
    Doorbell,
    Disconnect,
    /// A sensor metric left its configured range.
    SensorExtremeValues,
    SensorWaterLeak,
    SensorTamper,
    SensorBatteryLow,
    SensorAlarm,
    SensorVape,
    SensorOpened,
    SensorClosed,
    SensorSmokeTest,
    SensorSmokeBatteryLow,
    SensorSmokeNeedsCleaning,
    SensorSmokeFault,
    SensorCoFault,
    SensorSmokeEndOfLife,
    SensorMotion,
    SensorButtonPressed,
    LightMotion,
    RelayInputChanged,
    CameraDigitalInputChanged,
    AlarmHubMotion,
    AlarmHubEntryOpened,
    AlarmHubEntryClosed,
    AlarmHubSmoke,
    AlarmHubGlassBreak,
    AlarmHubButtonPress,
    AlarmHubTamper,
    AlarmHubDeviceTamper,
    AlarmHubRelaySwitched,
    AlarmHubBatteryLow,
    AlarmHubBatteryConnected,
    NfcCardScanned,
    FingerprintIdentified,
    #[serde(other)]
    #[default]
    Unknown,
}

/// Object and sound classes recognized by smart detection.
///
/// The `Alrm*` classes come from the audio feed
/// ([`ProtectEventType::SmartAudioDetect`]), the others from the video feed.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum SmartDetectType {
    Person,
    Vehicle,
    Animal,
    Face,
    Package,
    LicensePlate,
    /// Smoke alarm.
    AlrmSmoke,
    /// Carbon monoxide alarm.
    AlrmCmonx,
    /// Siren.
    AlrmSiren,
    /// Crying baby.
    AlrmBabyCry,
    /// Speech.
    AlrmSpeak,
    /// Barking dog.
    AlrmBark,
    /// Burglar alarm.
    AlrmBurglar,
    /// Car horn.
    AlrmCarHorn,
    /// Breaking glass.
    AlrmGlassBreak,
    #[serde(other)]
    #[default]
    Unknown,
}

/// Details of a [`ProtectEvent`]. Each event type sets only a few fields.
///
/// The API wraps most values as `{"text": ...}` or `{"number": ...}`; they are
/// unwrapped here. A value with an unexpected shape is `None`, so it never
/// hides the event itself.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct EventMetadata {
    /// The metric that left its range (`sensorExtremeValues`).
    #[serde(deserialize_with = "deserialize_wrapped")]
    pub sensor_type: Option<EventSensorType>,
    /// The measured value (`sensorExtremeValues`).
    #[serde(deserialize_with = "deserialize_wrapped")]
    pub sensor_value: Option<f64>,
    /// Range of the measured value, or the alarm hub input or tamper status.
    #[serde(deserialize_with = "deserialize_wrapped")]
    pub status: Option<EventStatus>,
    /// Where the sensor is mounted (water leak, opened, and closed events).
    #[serde(deserialize_with = "deserialize_wrapped")]
    pub sensor_mount_type: Option<EventMountType>,
    /// Remaining battery percentage (`sensorBatteryLow`).
    #[serde(deserialize_with = "deserialize_wrapped")]
    pub sensor_battery_percentage: Option<f64>,
    /// The kind of alarm (`sensorAlarm` and alarm hub events).
    #[serde(deserialize_with = "deserialize_wrapped")]
    pub alarm_type: Option<EventAlarmType>,
    /// What started the test (`sensorSmokeTest`).
    #[serde(deserialize_with = "deserialize_wrapped")]
    pub source: Option<SmokeTestSource>,
    /// The pressed button.
    #[serde(deserialize_with = "deserialize_wrapped")]
    pub button: Option<EventButton>,
    /// New state of a relay or camera digital input.
    #[serde(deserialize_with = "deserialize_wrapped")]
    pub input_state: Option<EventInputState>,
    /// The relay or camera input that changed.
    #[serde(deserialize_with = "deserialize_wrapped")]
    pub input_channel: Option<String>,
    /// Token of the camera digital input that changed.
    #[serde(deserialize_with = "deserialize_wrapped")]
    pub input_token: Option<String>,
    /// Alarm hub input pin channel.
    #[serde(deserialize_with = "deserialize_wrapped")]
    pub pin: Option<String>,
    /// ID of the alarm hub.
    #[serde(deserialize_with = "deserialize_wrapped")]
    pub device_id: Option<String>,
    /// Configured name of the alarm hub input or device.
    #[serde(deserialize_with = "deserialize_wrapped")]
    pub device_name: Option<String>,
    /// The user named by an `alarmHubDeviceTamper` event.
    #[serde(deserialize_with = "deserialize_wrapped")]
    pub user_name: Option<String>,
    /// The scanned card (`nfcCardScanned`).
    #[serde(deserialize_with = "deserialize_lenient")]
    pub nfc: Option<EventCredential>,
    /// The scanned fingerprint (`fingerprintIdentified`).
    #[serde(deserialize_with = "deserialize_lenient")]
    pub fingerprint: Option<EventCredential>,
}

/// Read a value with an unexpected shape as `None` instead of failing.
fn deserialize_lenient<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeOwned,
{
    Ok(serde_json::from_value(Value::deserialize(deserializer)?).ok())
}

/// Unwrap `{"text": value}`, `{"number": value}`, or a bare value.
fn deserialize_wrapped<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeOwned,
{
    let value = match Value::deserialize(deserializer)? {
        Value::Object(mut object) => object.remove("text").or_else(|| object.remove("number")),
        value => Some(value),
    };
    Ok(value.and_then(|value| serde_json::from_value(value).ok()))
}

/// The UniFi Identity user behind an NFC or fingerprint scan.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct EventCredential {
    /// ID of the UniFi Identity user, or `None` if the credential was not
    /// recognized.
    #[serde(default)]
    pub ulp_id: Option<String>,
}

/// The metric reported by a `sensorExtremeValues` event.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum EventSensorType {
    Temperature,
    Light,
    Humidity,
    /// Air quality index.
    Aqi,
    Vape,
    /// Total volatile organic compounds.
    Tvoc,
    /// Particulate matter up to 1.0 µm.
    Pm1p0,
    /// Particulate matter up to 2.5 µm.
    Pm2p5,
    /// Particulate matter up to 4.0 µm.
    Pm4p0,
    /// Particulate matter up to 10 µm.
    Pm10p0,
    /// Nitrogen oxides.
    Nox,
    /// Carbon dioxide.
    Co2,
    /// Volatile organic compounds.
    Voc,
    #[serde(other)]
    #[default]
    Unknown,
}

/// The `status` of an event.
///
/// Sensor events report a range, `alarmHubDeviceTamper` reports `tampered` or
/// `restored`, and other alarm hub events report free text.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum EventStatus {
    Neutral,
    Low,
    Safe,
    High,
    /// The console itself reported `unknown`.
    Unknown,
    Tampered,
    Restored,
    /// Any other status text, unchanged.
    #[serde(untagged)]
    Other(String),
}

/// Where the sensor behind an event is mounted.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum EventMountType {
    Door,
    Window,
    Garage,
    Leak,
    None,
    #[serde(other)]
    #[default]
    Unknown,
}

/// The kind of alarm behind a sensor or alarm hub event.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum EventAlarmType {
    Smoke,
    /// Carbon monoxide.
    #[serde(rename = "CO")]
    Co,
    GlassBreak,
    SensorButtonPress,
    Tamper,
    /// The input is short-circuited.
    Short,
    /// The input wire is cut.
    Cut,
    #[serde(other)]
    #[default]
    Unknown,
}

/// The button behind a button-press event.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum EventButton {
    Function,
    AlarmHubButton,
    Arm,
    Disarm,
    Night,
    Panic,
    Left,
    Right,
    Input1,
    Input2,
    Main,
    #[serde(other)]
    #[default]
    Unknown,
}

/// State of a relay or camera digital input.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum EventInputState {
    CircuitClosed,
    CircuitOpen,
    #[serde(other)]
    #[default]
    Unknown,
}

/// What started a smoke sensor test.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum SmokeTestSource {
    Remote,
    Local,
    #[serde(other)]
    #[default]
    Unknown,
}

/// The `item` of a `/subscribe/updates` message, chosen by its `modelKey`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum ModelUpdate {
    /// An event was created or updated. Event removals are not sent.
    Event(Box<ProtectEvent>),
    /// An external arm profile was created, updated, or removed. The changed
    /// profile properties are in [`DeviceUpdate::fields`].
    ExternalArmProfile(DeviceUpdate),
    /// One or more devices were created, updated, or removed. Models this
    /// crate does not know yet also end up here.
    Device(DeviceUpdate),
}

impl ModelUpdate {
    /// The model key of the changed object.
    pub fn model_key(&self) -> ModelKey {
        match self {
            Self::Event(event) => event.model_key,
            Self::ExternalArmProfile(update) | Self::Device(update) => update.model_key,
        }
    }
}

impl<'de> Deserialize<'de> for ModelUpdate {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let item = Value::deserialize(deserializer)?;
        let model_key = item
            .get("modelKey")
            .and_then(|key| ModelKey::deserialize(key).ok())
            .unwrap_or_default();
        match model_key {
            ModelKey::Event => serde_json::from_value(item).map(Self::Event),
            ModelKey::ExternalArmProfile => {
                serde_json::from_value(item).map(Self::ExternalArmProfile)
            }
            _ => serde_json::from_value(item).map(Self::Device),
        }
        .map_err(serde::de::Error::custom)
    }
}

/// A device change from the `/subscribe/devices` or `/subscribe/updates`
/// WebSocket.
///
/// `add` messages carry the full object, `update` messages the changed fields,
/// and `remove` messages only the ID and model key.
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
