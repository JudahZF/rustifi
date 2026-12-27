use crate::api::endpoint::{Endpoint, HttpMethod};
use crate::error::Result;
use crate::protect::models::siren::{Siren, SirenDuration, SirenPatch};
use crate::protect::ProtectClient;
use serde_json::{json, Value};

/// Fetch all sirens.
/// Endpoint: GET /proxy/protect/integration/v1/sirens
#[derive(Debug, Clone, Default)]
pub struct GetSirens;

impl Endpoint for GetSirens {
    const PATH: &'static str = "sirens";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = Vec<Siren>;
}

/// Fetch a single siren by ID.
/// Endpoint: GET /proxy/protect/integration/v1/sirens/{id}
#[derive(Debug, Clone)]
pub struct GetSiren {
    pub siren_id: String,
}

impl GetSiren {
    pub fn new(siren_id: impl Into<String>) -> Self {
        Self {
            siren_id: siren_id.into(),
        }
    }
}

impl Endpoint for GetSiren {
    const PATH: &'static str = "sirens/{id}";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = Siren;

    fn build_path(&self) -> String {
        format!("sirens/{}", super::encode_id(&self.siren_id))
    }
}

/// Partially update a siren's settings.
/// Endpoint: PATCH /proxy/protect/integration/v1/sirens/{id}
#[derive(Debug, Clone)]
pub struct PatchSiren {
    pub siren_id: String,
    pub patch: SirenPatch,
}

impl PatchSiren {
    pub fn new(siren_id: impl Into<String>, patch: SirenPatch) -> Self {
        Self {
            siren_id: siren_id.into(),
            patch,
        }
    }
}

impl Endpoint for PatchSiren {
    const PATH: &'static str = "sirens/{id}";
    const METHOD: HttpMethod = HttpMethod::Patch;
    type Response = Siren;

    fn build_path(&self) -> String {
        format!("sirens/{}", super::encode_id(&self.siren_id))
    }

    fn request_body(&self) -> Result<Option<Value>, serde_json::Error> {
        Ok(Some(serde_json::to_value(&self.patch)?))
    }
}

/// Sound a siren.
/// Endpoint: POST /proxy/protect/integration/v1/sirens/{id}/play
#[derive(Debug, Clone)]
pub struct PlaySiren {
    pub siren_id: String,
    /// How long to sound the siren. The API defaults to 5 seconds.
    pub duration: Option<SirenDuration>,
}

impl PlaySiren {
    pub fn new(siren_id: impl Into<String>) -> Self {
        Self {
            siren_id: siren_id.into(),
            duration: None,
        }
    }

    /// Set the duration.
    #[must_use]
    pub fn duration(mut self, duration: SirenDuration) -> Self {
        self.duration = Some(duration);
        self
    }
}

impl Endpoint for PlaySiren {
    const PATH: &'static str = "sirens/{id}/play";
    const METHOD: HttpMethod = HttpMethod::Post;
    type Response = Option<Value>;

    fn build_path(&self) -> String {
        format!("sirens/{}/play", super::encode_id(&self.siren_id))
    }

    fn request_body(&self) -> Result<Option<Value>, serde_json::Error> {
        Ok(Some(match self.duration {
            Some(duration) => json!({ "duration": duration }),
            None => json!({}),
        }))
    }
}

/// Stop an active siren.
/// Endpoint: POST /proxy/protect/integration/v1/sirens/{id}/stop
#[derive(Debug, Clone)]
pub struct StopSiren {
    pub siren_id: String,
}

impl StopSiren {
    pub fn new(siren_id: impl Into<String>) -> Self {
        Self {
            siren_id: siren_id.into(),
        }
    }
}

impl Endpoint for StopSiren {
    const PATH: &'static str = "sirens/{id}/stop";
    const METHOD: HttpMethod = HttpMethod::Post;
    type Response = Option<Value>;

    fn build_path(&self) -> String {
        format!("sirens/{}/stop", super::encode_id(&self.siren_id))
    }
}

/// Test a siren's sound for 5 seconds.
/// Endpoint: POST /proxy/protect/integration/v1/sirens/{id}/test-sound
#[derive(Debug, Clone)]
pub struct TestSirenSound {
    pub siren_id: String,
    /// Test volume, 1 to 100. Defaults to the siren's configured volume.
    pub volume: Option<u8>,
}

impl TestSirenSound {
    pub fn new(siren_id: impl Into<String>) -> Self {
        Self {
            siren_id: siren_id.into(),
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

impl Endpoint for TestSirenSound {
    const PATH: &'static str = "sirens/{id}/test-sound";
    const METHOD: HttpMethod = HttpMethod::Post;
    type Response = Option<Value>;

    fn build_path(&self) -> String {
        format!("sirens/{}/test-sound", super::encode_id(&self.siren_id))
    }

    fn request_body(&self) -> Result<Option<Value>, serde_json::Error> {
        Ok(Some(match self.volume {
            Some(volume) => json!({ "volume": volume }),
            None => json!({}),
        }))
    }
}

impl ProtectClient {
    /// Fetch all sirens.
    pub async fn sirens(&self) -> Result<Vec<Siren>> {
        self.execute(&GetSirens).await
    }

    /// Fetch a single siren by ID.
    pub async fn siren(&self, id: &str) -> Result<Siren> {
        self.execute(&GetSiren::new(id)).await
    }

    /// Partially update a siren's settings.
    pub async fn patch_siren(&self, id: &str, patch: SirenPatch) -> Result<Siren> {
        self.execute(&PatchSiren::new(id, patch)).await
    }

    /// Sound a siren, for 5 seconds unless `duration` is set.
    pub async fn play_siren(&self, id: &str, duration: Option<SirenDuration>) -> Result<()> {
        let mut endpoint = PlaySiren::new(id);
        endpoint.duration = duration;
        self.execute(&endpoint).await?;
        Ok(())
    }

    /// Stop an active siren.
    pub async fn stop_siren(&self, id: &str) -> Result<()> {
        self.execute(&StopSiren::new(id)).await?;
        Ok(())
    }

    /// Test a siren's sound for 5 seconds, at its configured volume unless
    /// `volume` (1 to 100) is set.
    pub async fn test_siren_sound(&self, id: &str, volume: Option<u8>) -> Result<()> {
        let mut endpoint = TestSirenSound::new(id);
        endpoint.volume = volume;
        self.execute(&endpoint).await?;
        Ok(())
    }
}
