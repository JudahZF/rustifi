use serde::Deserialize;

/// An open talkback session, from `POST /cameras/{id}/talkback-session`.
///
/// Send audio to `url`, encoded as described by the other fields.
#[derive(Clone, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TalkbackSession {
    /// Stream URL to send audio to, e.g. `rtp://192.168.1.123:7004`.
    pub url: String,
    /// Audio codec to use, e.g. `opus` or `aac`.
    pub codec: String,
    /// Sampling rate in Hz, e.g. `24000`.
    pub sampling_rate: u32,
    /// Bits per sample, e.g. `16`.
    pub bits_per_sample: u32,
}

/// Hand-written so the stream URL never ends up in logs.
impl std::fmt::Debug for TalkbackSession {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TalkbackSession")
            .field("url", &"<redacted>")
            .field("codec", &self.codec)
            .field("sampling_rate", &self.sampling_rate)
            .field("bits_per_sample", &self.bits_per_sample)
            .finish()
    }
}
