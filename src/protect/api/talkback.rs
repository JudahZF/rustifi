use crate::api::endpoint::{Endpoint, HttpMethod};
use crate::error::Result;
use crate::protect::models::talkback::TalkbackSession;
use crate::protect::ProtectClient;

/// Open a talkback session on a camera.
/// Endpoint: POST /proxy/protect/integration/v1/cameras/{id}/talkback-session
#[derive(Debug, Clone)]
pub struct CreateTalkbackSession {
    pub camera_id: String,
}

impl CreateTalkbackSession {
    pub fn new(camera_id: impl Into<String>) -> Self {
        Self {
            camera_id: camera_id.into(),
        }
    }
}

impl Endpoint for CreateTalkbackSession {
    const PATH: &'static str = "cameras/{id}/talkback-session";
    const METHOD: HttpMethod = HttpMethod::Post;
    type Response = TalkbackSession;

    fn build_path(&self) -> String {
        format!(
            "cameras/{}/talkback-session",
            super::encode_id(&self.camera_id)
        )
    }
}

impl ProtectClient {
    /// Open a talkback session on a camera and get its stream URL and audio
    /// format.
    ///
    /// Fails with [`Error::Api`](crate::Error::Api) status 409 if another
    /// session is already in progress on the camera.
    pub async fn create_talkback_session(&self, camera_id: &str) -> Result<TalkbackSession> {
        self.execute(&CreateTalkbackSession::new(camera_id)).await
    }
}
