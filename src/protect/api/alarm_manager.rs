use crate::api::endpoint::{Endpoint, HttpMethod};
use crate::error::Result;
use crate::protect::ProtectClient;
use serde_json::Value;

/// Send a webhook to the alarm manager to trigger configured alarms.
/// Endpoint: POST /proxy/protect/integration/v1/alarm-manager/webhook/{id}
#[derive(Debug, Clone)]
pub struct TriggerAlarmWebhook {
    /// User-defined string. Only alarms configured with the same ID trigger.
    pub trigger_id: String,
}

impl TriggerAlarmWebhook {
    pub fn new(trigger_id: impl Into<String>) -> Self {
        Self {
            trigger_id: trigger_id.into(),
        }
    }
}

impl Endpoint for TriggerAlarmWebhook {
    const PATH: &'static str = "alarm-manager/webhook/{id}";
    const METHOD: HttpMethod = HttpMethod::Post;
    type Response = Option<Value>;

    fn build_path(&self) -> String {
        format!(
            "alarm-manager/webhook/{}",
            super::encode_id(&self.trigger_id)
        )
    }
}

impl ProtectClient {
    /// Trigger the alarms configured with the given user-defined webhook ID.
    pub async fn trigger_alarm_webhook(&self, trigger_id: &str) -> Result<()> {
        self.execute(&TriggerAlarmWebhook::new(trigger_id)).await?;
        Ok(())
    }
}
