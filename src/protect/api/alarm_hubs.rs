use crate::api::endpoint::{Endpoint, HttpMethod};
use crate::error::Result;
use crate::protect::models::alarm_hub::{AlarmHubOutputTrigger, AlarmHubPatch};
use crate::protect::models::link_station::LinkStation;
use crate::protect::ProtectClient;
use serde_json::Value;

/// Fetch all alarm hubs.
/// Endpoint: GET /proxy/protect/integration/v1/alarm-hubs
#[derive(Debug, Clone, Default)]
pub struct GetAlarmHubs;

impl Endpoint for GetAlarmHubs {
    const PATH: &'static str = "alarm-hubs";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = Vec<LinkStation>;
}

/// Fetch a single alarm hub by ID.
/// Endpoint: GET /proxy/protect/integration/v1/alarm-hubs/{id}
#[derive(Debug, Clone)]
pub struct GetAlarmHub {
    pub alarm_hub_id: String,
}

impl GetAlarmHub {
    pub fn new(alarm_hub_id: impl Into<String>) -> Self {
        Self {
            alarm_hub_id: alarm_hub_id.into(),
        }
    }
}

impl Endpoint for GetAlarmHub {
    const PATH: &'static str = "alarm-hubs/{id}";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = LinkStation;

    fn build_path(&self) -> String {
        format!("alarm-hubs/{}", super::encode_id(&self.alarm_hub_id))
    }
}

/// Partially update an alarm hub's settings.
/// Endpoint: PATCH /proxy/protect/integration/v1/alarm-hubs/{id}
#[derive(Debug, Clone)]
pub struct PatchAlarmHub {
    pub alarm_hub_id: String,
    pub patch: AlarmHubPatch,
}

impl PatchAlarmHub {
    pub fn new(alarm_hub_id: impl Into<String>, patch: AlarmHubPatch) -> Self {
        Self {
            alarm_hub_id: alarm_hub_id.into(),
            patch,
        }
    }
}

impl Endpoint for PatchAlarmHub {
    const PATH: &'static str = "alarm-hubs/{id}";
    const METHOD: HttpMethod = HttpMethod::Patch;
    type Response = LinkStation;

    fn build_path(&self) -> String {
        format!("alarm-hubs/{}", super::encode_id(&self.alarm_hub_id))
    }

    fn request_body(&self) -> Result<Option<Value>, serde_json::Error> {
        Ok(Some(serde_json::to_value(&self.patch)?))
    }
}

/// Turn an alarm hub output on or off, or toggle it.
/// Endpoint: POST /proxy/protect/integration/v1/alarm-hubs/{id}/outputs/{outputId}/trigger
#[derive(Debug, Clone)]
pub struct TriggerAlarmHubOutput {
    pub alarm_hub_id: String,
    /// Output channel, 0 or 1.
    pub output_id: u32,
    pub trigger: AlarmHubOutputTrigger,
}

impl TriggerAlarmHubOutput {
    pub fn new(
        alarm_hub_id: impl Into<String>,
        output_id: u32,
        trigger: AlarmHubOutputTrigger,
    ) -> Self {
        Self {
            alarm_hub_id: alarm_hub_id.into(),
            output_id,
            trigger,
        }
    }
}

impl Endpoint for TriggerAlarmHubOutput {
    const PATH: &'static str = "alarm-hubs/{id}/outputs/{outputId}/trigger";
    const METHOD: HttpMethod = HttpMethod::Post;
    type Response = Option<Value>;

    fn build_path(&self) -> String {
        format!(
            "alarm-hubs/{}/outputs/{}/trigger",
            super::encode_id(&self.alarm_hub_id),
            self.output_id
        )
    }

    fn request_body(&self) -> Result<Option<Value>, serde_json::Error> {
        Ok(Some(serde_json::to_value(self.trigger)?))
    }
}

impl ProtectClient {
    /// Fetch all alarm hubs.
    pub async fn alarm_hubs(&self) -> Result<Vec<LinkStation>> {
        self.execute(&GetAlarmHubs).await
    }

    /// Fetch a single alarm hub by ID.
    pub async fn alarm_hub(&self, id: &str) -> Result<LinkStation> {
        self.execute(&GetAlarmHub::new(id)).await
    }

    /// Partially update an alarm hub's settings.
    pub async fn patch_alarm_hub(&self, id: &str, patch: AlarmHubPatch) -> Result<LinkStation> {
        self.execute(&PatchAlarmHub::new(id, patch)).await
    }

    /// Turn an alarm hub output on or off. The default `trigger` toggles it.
    pub async fn trigger_alarm_hub_output(
        &self,
        id: &str,
        output_id: u32,
        trigger: AlarmHubOutputTrigger,
    ) -> Result<()> {
        self.execute(&TriggerAlarmHubOutput::new(id, output_id, trigger))
            .await?;
        Ok(())
    }
}
