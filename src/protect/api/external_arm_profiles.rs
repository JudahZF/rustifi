//! Arm profiles of the external alarm manager.
//!
//! These endpoints work only when the console uses the external alarm manager.
//! For the local one, see [`super::arm_profiles`].

use crate::api::endpoint::{Endpoint, HttpMethod};
use crate::error::Result;
use crate::protect::models::external_arm_profile::{
    ExternalArmProfile, ExternalArmProfilePatch, ExternalArmProfileRequest,
};
use crate::protect::ProtectClient;
use serde_json::Value;

/// Fetch all external arm profiles.
/// Endpoint: GET /proxy/protect/integration/v1/external/arm-profiles
#[derive(Debug, Clone, Default)]
pub struct GetExternalArmProfiles;

impl Endpoint for GetExternalArmProfiles {
    const PATH: &'static str = "external/arm-profiles";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = Vec<ExternalArmProfile>;
}

/// Create an external arm profile.
/// Endpoint: POST /proxy/protect/integration/v1/external/arm-profiles
#[derive(Debug, Clone)]
pub struct CreateExternalArmProfile {
    pub request: ExternalArmProfileRequest,
}

impl CreateExternalArmProfile {
    pub fn new(request: ExternalArmProfileRequest) -> Self {
        Self { request }
    }
}

impl Endpoint for CreateExternalArmProfile {
    const PATH: &'static str = "external/arm-profiles";
    const METHOD: HttpMethod = HttpMethod::Post;
    type Response = ExternalArmProfile;

    fn request_body(&self) -> Result<Option<Value>, serde_json::Error> {
        Ok(Some(serde_json::to_value(&self.request)?))
    }
}

/// Fetch a single external arm profile by ID.
/// Endpoint: GET /proxy/protect/integration/v1/external/arm-profiles/{id}
#[derive(Debug, Clone)]
pub struct GetExternalArmProfile {
    pub arm_profile_id: String,
}

impl GetExternalArmProfile {
    pub fn new(arm_profile_id: impl Into<String>) -> Self {
        Self {
            arm_profile_id: arm_profile_id.into(),
        }
    }
}

impl Endpoint for GetExternalArmProfile {
    const PATH: &'static str = "external/arm-profiles/{id}";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = ExternalArmProfile;

    fn build_path(&self) -> String {
        format!(
            "external/arm-profiles/{}",
            super::encode_id(&self.arm_profile_id)
        )
    }
}

/// Partially update an external arm profile.
/// Endpoint: PATCH /proxy/protect/integration/v1/external/arm-profiles/{id}
#[derive(Debug, Clone)]
pub struct PatchExternalArmProfile {
    pub arm_profile_id: String,
    pub patch: ExternalArmProfilePatch,
}

impl PatchExternalArmProfile {
    pub fn new(arm_profile_id: impl Into<String>, patch: ExternalArmProfilePatch) -> Self {
        Self {
            arm_profile_id: arm_profile_id.into(),
            patch,
        }
    }
}

impl Endpoint for PatchExternalArmProfile {
    const PATH: &'static str = "external/arm-profiles/{id}";
    const METHOD: HttpMethod = HttpMethod::Patch;
    type Response = ExternalArmProfile;

    fn build_path(&self) -> String {
        format!(
            "external/arm-profiles/{}",
            super::encode_id(&self.arm_profile_id)
        )
    }

    fn request_body(&self) -> Result<Option<Value>, serde_json::Error> {
        Ok(Some(serde_json::to_value(&self.patch)?))
    }
}

/// Delete an external arm profile.
/// Endpoint: DELETE /proxy/protect/integration/v1/external/arm-profiles/{id}
#[derive(Debug, Clone)]
pub struct DeleteExternalArmProfile {
    pub arm_profile_id: String,
}

impl DeleteExternalArmProfile {
    pub fn new(arm_profile_id: impl Into<String>) -> Self {
        Self {
            arm_profile_id: arm_profile_id.into(),
        }
    }
}

impl Endpoint for DeleteExternalArmProfile {
    const PATH: &'static str = "external/arm-profiles/{id}";
    const METHOD: HttpMethod = HttpMethod::Delete;
    type Response = Option<Value>;

    fn build_path(&self) -> String {
        format!(
            "external/arm-profiles/{}",
            super::encode_id(&self.arm_profile_id)
        )
    }
}

/// Arm an external arm profile.
/// Endpoint: POST /proxy/protect/integration/v1/external/arm-profiles/{id}/actions/arm
#[derive(Debug, Clone)]
pub struct ArmExternalArmProfile {
    pub arm_profile_id: String,
}

impl ArmExternalArmProfile {
    pub fn new(arm_profile_id: impl Into<String>) -> Self {
        Self {
            arm_profile_id: arm_profile_id.into(),
        }
    }
}

impl Endpoint for ArmExternalArmProfile {
    const PATH: &'static str = "external/arm-profiles/{id}/actions/arm";
    const METHOD: HttpMethod = HttpMethod::Post;
    type Response = ExternalArmProfile;

    fn build_path(&self) -> String {
        format!(
            "external/arm-profiles/{}/actions/arm",
            super::encode_id(&self.arm_profile_id)
        )
    }
}

/// Disarm an external arm profile.
/// Endpoint: POST /proxy/protect/integration/v1/external/arm-profiles/{id}/actions/disarm
#[derive(Debug, Clone)]
pub struct DisarmExternalArmProfile {
    pub arm_profile_id: String,
}

impl DisarmExternalArmProfile {
    pub fn new(arm_profile_id: impl Into<String>) -> Self {
        Self {
            arm_profile_id: arm_profile_id.into(),
        }
    }
}

impl Endpoint for DisarmExternalArmProfile {
    const PATH: &'static str = "external/arm-profiles/{id}/actions/disarm";
    const METHOD: HttpMethod = HttpMethod::Post;
    type Response = ExternalArmProfile;

    fn build_path(&self) -> String {
        format!(
            "external/arm-profiles/{}/actions/disarm",
            super::encode_id(&self.arm_profile_id)
        )
    }
}

/// External alarm manager. These calls fail when the console uses the local
/// alarm manager.
impl ProtectClient {
    /// Fetch all external arm profiles.
    pub async fn external_arm_profiles(&self) -> Result<Vec<ExternalArmProfile>> {
        self.execute(&GetExternalArmProfiles).await
    }

    /// Fetch a single external arm profile by ID.
    pub async fn external_arm_profile(&self, id: &str) -> Result<ExternalArmProfile> {
        self.execute(&GetExternalArmProfile::new(id)).await
    }

    /// Create an external arm profile.
    pub async fn create_external_arm_profile(
        &self,
        request: ExternalArmProfileRequest,
    ) -> Result<ExternalArmProfile> {
        self.execute(&CreateExternalArmProfile::new(request)).await
    }

    /// Partially update an external arm profile.
    pub async fn patch_external_arm_profile(
        &self,
        id: &str,
        patch: ExternalArmProfilePatch,
    ) -> Result<ExternalArmProfile> {
        self.execute(&PatchExternalArmProfile::new(id, patch)).await
    }

    /// Delete an external arm profile.
    pub async fn delete_external_arm_profile(&self, id: &str) -> Result<()> {
        self.execute(&DeleteExternalArmProfile::new(id)).await?;
        Ok(())
    }

    /// Arm an external arm profile and return its new state.
    pub async fn arm_external_arm_profile(&self, id: &str) -> Result<ExternalArmProfile> {
        self.execute(&ArmExternalArmProfile::new(id)).await
    }

    /// Disarm an external arm profile and return its new state.
    pub async fn disarm_external_arm_profile(&self, id: &str) -> Result<ExternalArmProfile> {
        self.execute(&DisarmExternalArmProfile::new(id)).await
    }
}
