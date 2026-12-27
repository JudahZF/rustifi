use serde::Deserialize;

/// The kind of a device asset file.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum AssetFileType {
    /// Doorbell display animations.
    Animations,
    /// A type this crate does not know yet. Only valid in responses; the
    /// console rejects requests for it.
    #[serde(other)]
    #[default]
    Unknown,
}

impl AssetFileType {
    /// The value used in the API path.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Animations => "animations",
            Self::Unknown => "unknown",
        }
    }
}

/// MIME types accepted for device asset uploads.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AssetMimeType {
    /// `image/gif`
    Gif,
    /// `image/jpeg`
    Jpeg,
    /// `image/png`
    Png,
    /// `audio/mpeg`
    Mpeg,
    /// `audio/mp4`
    Mp4,
    /// `audio/wave`
    Wave,
    /// `audio/x-caf`
    Caf,
}

impl AssetMimeType {
    /// The MIME type string, e.g. `image/png`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Gif => "image/gif",
            Self::Jpeg => "image/jpeg",
            Self::Png => "image/png",
            Self::Mpeg => "audio/mpeg",
            Self::Mp4 => "audio/mp4",
            Self::Wave => "audio/wave",
            Self::Caf => "audio/x-caf",
        }
    }
}

/// A device asset file stored on the console.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AssetFile {
    /// Unique ID of the file, including its extension.
    pub name: String,
    #[serde(default, rename = "type")]
    pub file_type: AssetFileType,
    /// Name of the file when it was uploaded.
    #[serde(default)]
    pub original_name: Option<String>,
    /// Path of the file on the console.
    #[serde(default)]
    pub path: String,
}
