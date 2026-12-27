use crate::api::endpoint::{Endpoint, HttpMethod};
use crate::error::Result;
use crate::protect::models::speaker::{Speaker, SpeakerPatch};
use crate::protect::ProtectClient;
use serde_json::{json, Value};

/// Fetch all speakers.
/// Endpoint: GET /proxy/protect/integration/v1/speakers
#[derive(Debug, Clone, Default)]
pub struct GetSpeakers;

impl Endpoint for GetSpeakers {
    const PATH: &'static str = "speakers";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = Vec<Speaker>;
}

/// Fetch a single speaker by ID.
/// Endpoint: GET /proxy/protect/integration/v1/speakers/{id}
#[derive(Debug, Clone)]
pub struct GetSpeaker {
    pub speaker_id: String,
}

impl GetSpeaker {
    pub fn new(speaker_id: impl Into<String>) -> Self {
        Self {
            speaker_id: speaker_id.into(),
        }
    }
}

impl Endpoint for GetSpeaker {
    const PATH: &'static str = "speakers/{id}";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = Speaker;

    fn build_path(&self) -> String {
        format!("speakers/{}", super::encode_id(&self.speaker_id))
    }
}

/// Partially update a speaker's settings.
/// Endpoint: PATCH /proxy/protect/integration/v1/speakers/{id}
#[derive(Debug, Clone)]
pub struct PatchSpeaker {
    pub speaker_id: String,
    pub patch: SpeakerPatch,
}

impl PatchSpeaker {
    pub fn new(speaker_id: impl Into<String>, patch: SpeakerPatch) -> Self {
        Self {
            speaker_id: speaker_id.into(),
            patch,
        }
    }
}

impl Endpoint for PatchSpeaker {
    const PATH: &'static str = "speakers/{id}";
    const METHOD: HttpMethod = HttpMethod::Patch;
    type Response = Speaker;

    fn build_path(&self) -> String {
        format!("speakers/{}", super::encode_id(&self.speaker_id))
    }

    fn request_body(&self) -> Result<Option<Value>, serde_json::Error> {
        Ok(Some(serde_json::to_value(&self.patch)?))
    }
}

/// Test a speaker's sound.
/// Endpoint: POST /proxy/protect/integration/v1/speakers/{id}/test-sound
#[derive(Debug, Clone)]
pub struct TestSpeakerSound {
    pub speaker_id: String,
    /// Test volume, 0 to 100. Defaults to the speaker's configured volume.
    pub volume: Option<u8>,
}

impl TestSpeakerSound {
    pub fn new(speaker_id: impl Into<String>) -> Self {
        Self {
            speaker_id: speaker_id.into(),
            volume: None,
        }
    }

    /// Set the volume.
    #[must_use]
    pub fn volume(mut self, volume: u8) -> Self {
        self.volume = Some(volume);
        self
    }
}

impl Endpoint for TestSpeakerSound {
    const PATH: &'static str = "speakers/{id}/test-sound";
    const METHOD: HttpMethod = HttpMethod::Post;
    type Response = Option<Value>;

    fn build_path(&self) -> String {
        format!("speakers/{}/test-sound", super::encode_id(&self.speaker_id))
    }

    fn request_body(&self) -> Result<Option<Value>, serde_json::Error> {
        Ok(Some(match self.volume {
            Some(volume) => json!({ "volume": volume }),
            None => json!({}),
        }))
    }
}

/// Stop a siren playing on a speaker.
/// Endpoint: POST /proxy/protect/integration/v1/speakers/{id}/stop-siren
#[derive(Debug, Clone)]
pub struct StopSpeakerSiren {
    pub speaker_id: String,
}

impl StopSpeakerSiren {
    pub fn new(speaker_id: impl Into<String>) -> Self {
        Self {
            speaker_id: speaker_id.into(),
        }
    }
}

impl Endpoint for StopSpeakerSiren {
    const PATH: &'static str = "speakers/{id}/stop-siren";
    const METHOD: HttpMethod = HttpMethod::Post;
    type Response = Option<Value>;

    fn build_path(&self) -> String {
        format!("speakers/{}/stop-siren", super::encode_id(&self.speaker_id))
    }
}

impl ProtectClient {
    /// Fetch all speakers.
    pub async fn speakers(&self) -> Result<Vec<Speaker>> {
        self.execute(&GetSpeakers).await
    }

    /// Fetch a single speaker by ID.
    pub async fn speaker(&self, id: &str) -> Result<Speaker> {
        self.execute(&GetSpeaker::new(id)).await
    }

    /// Partially update a speaker's settings.
    pub async fn patch_speaker(&self, id: &str, patch: SpeakerPatch) -> Result<Speaker> {
        self.execute(&PatchSpeaker::new(id, patch)).await
    }

    /// Test a speaker's sound, at its configured volume unless `volume`
    /// (0 to 100) is set.
    pub async fn test_speaker_sound(&self, id: &str, volume: Option<u8>) -> Result<()> {
        let mut endpoint = TestSpeakerSound::new(id);
        endpoint.volume = volume;
        self.execute(&endpoint).await?;
        Ok(())
    }

    /// Stop a siren playing on a speaker.
    pub async fn stop_speaker_siren(&self, id: &str) -> Result<()> {
        self.execute(&StopSpeakerSiren::new(id)).await?;
        Ok(())
    }
}
