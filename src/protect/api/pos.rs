use crate::api::endpoint::{Endpoint, HttpMethod};
use crate::error::Result;
use crate::protect::models::pos::{PosTransaction, PosTransactionResult};
use crate::protect::ProtectClient;
use serde_json::Value;

/// Record a point of sale transaction as a camera event.
/// Endpoint: POST /proxy/protect/integration/v1/pos/cameras/{id}/transactions
#[derive(Debug, Clone)]
pub struct IngestPosTransaction {
    pub camera_id: String,
    pub transaction: PosTransaction,
}

impl IngestPosTransaction {
    pub fn new(camera_id: impl Into<String>, transaction: PosTransaction) -> Self {
        Self {
            camera_id: camera_id.into(),
            transaction,
        }
    }
}

impl Endpoint for IngestPosTransaction {
    const PATH: &'static str = "pos/cameras/{id}/transactions";
    const METHOD: HttpMethod = HttpMethod::Post;
    type Response = PosTransactionResult;

    fn build_path(&self) -> String {
        format!(
            "pos/cameras/{}/transactions",
            super::encode_id(&self.camera_id)
        )
    }

    fn request_body(&self) -> Result<Option<Value>, serde_json::Error> {
        Ok(Some(serde_json::to_value(&self.transaction)?))
    }
}

impl ProtectClient {
    /// Record a point of sale transaction as a camera event, so its details
    /// can be overlaid on recorded footage.
    ///
    /// The API key needs write access to the camera. Success means the event
    /// was recorded, not that footage exists for that time.
    ///
    /// Fails with [`Error::Api`](crate::Error::Api) status 409 while a
    /// transaction with the same `external_id` is still being processed for
    /// this camera; retry shortly after.
    pub async fn ingest_pos_transaction(
        &self,
        camera_id: &str,
        transaction: PosTransaction,
    ) -> Result<PosTransactionResult> {
        self.execute(&IngestPosTransaction::new(camera_id, transaction))
            .await
    }
}
