use crate::api::endpoint::{Endpoint, HttpMethod};
use crate::error::Result;
use crate::protect::models::relay::{Relay, RelayOutputActivation, RelayPatch};
use crate::protect::ProtectClient;
use serde_json::{json, Value};

/// Fetch all relays.
/// Endpoint: GET /proxy/protect/integration/v1/relays
#[derive(Debug, Clone, Default)]
pub struct GetRelays;

impl Endpoint for GetRelays {
    const PATH: &'static str = "relays";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = Vec<Relay>;
}

/// Fetch a single relay by ID.
/// Endpoint: GET /proxy/protect/integration/v1/relays/{id}
#[derive(Debug, Clone)]
pub struct GetRelay {
    pub relay_id: String,
}

impl GetRelay {
    pub fn new(relay_id: impl Into<String>) -> Self {
        Self {
            relay_id: relay_id.into(),
        }
    }
}

impl Endpoint for GetRelay {
    const PATH: &'static str = "relays/{id}";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = Relay;

    fn build_path(&self) -> String {
        format!("relays/{}", super::encode_id(&self.relay_id))
    }
}

/// Partially update a relay's settings.
/// Endpoint: PATCH /proxy/protect/integration/v1/relays/{id}
#[derive(Debug, Clone)]
pub struct PatchRelay {
    pub relay_id: String,
    pub patch: RelayPatch,
}

impl PatchRelay {
    pub fn new(relay_id: impl Into<String>, patch: RelayPatch) -> Self {
        Self {
            relay_id: relay_id.into(),
            patch,
        }
    }
}

impl Endpoint for PatchRelay {
    const PATH: &'static str = "relays/{id}";
    const METHOD: HttpMethod = HttpMethod::Patch;
    type Response = Relay;

    fn build_path(&self) -> String {
        format!("relays/{}", super::encode_id(&self.relay_id))
    }

    fn request_body(&self) -> Result<Option<Value>, serde_json::Error> {
        Ok(Some(serde_json::to_value(&self.patch)?))
    }
}

/// Turn a relay output on or off, or toggle it.
/// Endpoint: POST /proxy/protect/integration/v1/relays/{id}/outputs/{outputId}/activate
#[derive(Debug, Clone)]
pub struct ActivateRelayOutput {
    pub relay_id: String,
    /// Output channel, 0 or 1.
    pub output_id: u32,
    pub activation: RelayOutputActivation,
}

impl ActivateRelayOutput {
    pub fn new(
        relay_id: impl Into<String>,
        output_id: u32,
        activation: RelayOutputActivation,
    ) -> Self {
        Self {
            relay_id: relay_id.into(),
            output_id,
            activation,
        }
    }
}

impl Endpoint for ActivateRelayOutput {
    const PATH: &'static str = "relays/{id}/outputs/{outputId}/activate";
    const METHOD: HttpMethod = HttpMethod::Post;
    type Response = Option<Value>;

    fn build_path(&self) -> String {
        format!(
            "relays/{}/outputs/{}/activate",
            super::encode_id(&self.relay_id),
            self.output_id
        )
    }

    fn request_body(&self) -> Result<Option<Value>, serde_json::Error> {
        Ok(Some(match self.activation {
            RelayOutputActivation::Toggle => json!({}),
            RelayOutputActivation::On {
                pulse_duration: None,
            } => json!({ "state": "on" }),
            RelayOutputActivation::On {
                pulse_duration: Some(ms),
            } => json!({ "state": "on", "pulseDuration": ms }),
            RelayOutputActivation::Off => json!({ "state": "off" }),
        }))
    }
}

impl ProtectClient {
    /// Fetch all relays.
    pub async fn relays(&self) -> Result<Vec<Relay>> {
        self.execute(&GetRelays).await
    }

    /// Fetch a single relay by ID.
    pub async fn relay(&self, id: &str) -> Result<Relay> {
        self.execute(&GetRelay::new(id)).await
    }

    /// Partially update a relay's settings.
    pub async fn patch_relay(&self, id: &str, patch: RelayPatch) -> Result<Relay> {
        self.execute(&PatchRelay::new(id, patch)).await
    }

    /// Turn a relay output on or off, or toggle it.
    pub async fn activate_relay_output(
        &self,
        id: &str,
        output_id: u32,
        activation: RelayOutputActivation,
    ) -> Result<()> {
        self.execute(&ActivateRelayOutput::new(id, output_id, activation))
            .await?;
        Ok(())
    }
}
