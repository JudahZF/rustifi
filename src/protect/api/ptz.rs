use crate::api::endpoint::{Endpoint, HttpMethod};
use crate::error::Result;
use crate::protect::ProtectClient;

/// Preset slot of a PTZ camera's home position.
pub const HOME_PRESET_SLOT: i32 = -1;

/// Move a PTZ camera to a preset.
/// Endpoint: POST /proxy/protect/integration/v1/cameras/{id}/ptz/goto/{slot}
#[derive(Debug, Clone)]
pub struct GotoPtzPreset {
    pub camera_id: String,
    /// [`HOME_PRESET_SLOT`] for the home position, zero or more for the others.
    pub slot: i32,
}

impl GotoPtzPreset {
    pub fn new(camera_id: impl Into<String>, slot: i32) -> Self {
        Self {
            camera_id: camera_id.into(),
            slot,
        }
    }
}

impl Endpoint for GotoPtzPreset {
    const PATH: &'static str = "cameras/{id}/ptz/goto/{slot}";
    const METHOD: HttpMethod = HttpMethod::Post;
    type Response = Option<serde_json::Value>;

    fn build_path(&self) -> String {
        format!(
            "cameras/{}/ptz/goto/{}",
            super::encode_id(&self.camera_id),
            self.slot
        )
    }
}

/// Start a PTZ patrol on a camera.
/// Endpoint: POST /proxy/protect/integration/v1/cameras/{id}/ptz/patrol/start/{slot}
#[derive(Debug, Clone)]
pub struct StartPtzPatrol {
    pub camera_id: String,
    /// Patrol slot, 0-4.
    pub slot: u8,
}

impl StartPtzPatrol {
    pub fn new(camera_id: impl Into<String>, slot: u8) -> Self {
        Self {
            camera_id: camera_id.into(),
            slot,
        }
    }
}

impl Endpoint for StartPtzPatrol {
    const PATH: &'static str = "cameras/{id}/ptz/patrol/start/{slot}";
    const METHOD: HttpMethod = HttpMethod::Post;
    type Response = Option<serde_json::Value>;

    fn build_path(&self) -> String {
        format!(
            "cameras/{}/ptz/patrol/start/{}",
            super::encode_id(&self.camera_id),
            self.slot
        )
    }
}

/// Stop the active PTZ patrol on a camera.
/// Endpoint: POST /proxy/protect/integration/v1/cameras/{id}/ptz/patrol/stop
#[derive(Debug, Clone)]
pub struct StopPtzPatrol {
    pub camera_id: String,
}

impl StopPtzPatrol {
    pub fn new(camera_id: impl Into<String>) -> Self {
        Self {
            camera_id: camera_id.into(),
        }
    }
}

impl Endpoint for StopPtzPatrol {
    const PATH: &'static str = "cameras/{id}/ptz/patrol/stop";
    const METHOD: HttpMethod = HttpMethod::Post;
    type Response = Option<serde_json::Value>;

    fn build_path(&self) -> String {
        format!(
            "cameras/{}/ptz/patrol/stop",
            super::encode_id(&self.camera_id)
        )
    }
}

impl ProtectClient {
    /// Move a PTZ camera to a preset: [`HOME_PRESET_SLOT`] for the home
    /// position, zero or more for the others.
    pub async fn goto_ptz_preset(&self, camera_id: &str, slot: i32) -> Result<()> {
        self.execute(&GotoPtzPreset::new(camera_id, slot)).await?;
        Ok(())
    }

    /// Start the PTZ patrol in the given slot (0-4).
    pub async fn start_ptz_patrol(&self, camera_id: &str, slot: u8) -> Result<()> {
        self.execute(&StartPtzPatrol::new(camera_id, slot)).await?;
        Ok(())
    }

    /// Stop the active PTZ patrol on a camera.
    pub async fn stop_ptz_patrol(&self, camera_id: &str) -> Result<()> {
        self.execute(&StopPtzPatrol::new(camera_id)).await?;
        Ok(())
    }
}
