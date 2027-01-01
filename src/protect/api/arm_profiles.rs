//! Arm profiles of the local alarm manager.
//!
//! These endpoints work only when the console uses the local alarm manager.
//! For the external one, see [`super::external_arm_profiles`].

use crate::api::endpoint::{Endpoint, HttpMethod};
use crate::error::Result;
use crate::protect::models::arm_profile::{ArmProfile, ArmProfilePatch, ArmProfileRequest};
use crate::protect::ProtectClient;
use serde_json::{json, Value};

/// Fetch all arm profiles.
/// Endpoint: GET /proxy/protect/integration/v1/arm-profiles
#[derive(Debug, Clone, Default)]
pub struct GetArmProfiles;

impl Endpoint for GetArmProfiles {
    const PATH: &'static str = "arm-profiles";
    const METHOD: HttpMethod = HttpMethod::Get;
    type Response = Vec<ArmProfile>;
}

/// Create an arm profile.
/// Endpoint: POST /proxy/protect/integration/v1/arm-profiles
#[derive(Debug, Clone)]
pub struct CreateArmProfile {
    pub request: ArmProfileRequest,
}

impl CreateArmProfile {
    pub fn new(request: ArmProfileRequest) -> Self {
        Self { request }
    }
}

impl Endpoint for CreateArmProfile {
    const PATH: &'static str = "arm-profiles";
    const METHOD: HttpMethod = HttpMethod::Post;
    type Response = ArmProfile;

    fn request_body(&self) -> Result<Option<Value>, serde_json::Error> {
        Ok(Some(serde_json::to_value(&self.request)?))
    }
}

/// Partially update an arm profile.
/// Endpoint: PATCH /proxy/protect/integration/v1/arm-profiles/{id}
#[derive(Debug, Clone)]
pub struct PatchArmProfile {
    pub arm_profile_id: String,
    pub patch: ArmProfilePatch,
}

impl PatchArmProfile {
    pub fn new(arm_profile_id: impl Into<String>, patch: ArmProfilePatch) -> Self {
        Self {
            arm_profile_id: arm_profile_id.into(),
            patch,
        }
    }
}

impl Endpoint for PatchArmProfile {
    const PATH: &'static str = "arm-profiles/{id}";
    const METHOD: HttpMethod = HttpMethod::Patch;
    type Response = ArmProfile;

    fn build_path(&self) -> String {
        format!("arm-profiles/{}", super::encode_id(&self.arm_profile_id))
    }

    fn request_body(&self) -> Result<Option<Value>, serde_json::Error> {
        Ok(Some(serde_json::to_value(&self.patch)?))
    }
}

/// Delete an arm profile.
/// Endpoint: DELETE /proxy/protect/integration/v1/arm-profiles/{id}
#[derive(Debug, Clone)]
pub struct DeleteArmProfile {
    pub arm_profile_id: String,
}

impl DeleteArmProfile {
    pub fn new(arm_profile_id: impl Into<String>) -> Self {
        Self {
            arm_profile_id: arm_profile_id.into(),
        }
    }
}

impl Endpoint for DeleteArmProfile {
    const PATH: &'static str = "arm-profiles/{id}";
    const METHOD: HttpMethod = HttpMethod::Delete;
    type Response = Option<Value>;

    fn build_path(&self) -> String {
        format!("arm-profiles/{}", super::encode_id(&self.arm_profile_id))
    }
}

/// Select the arm profile that [`EnableArmAlarm`] uses.
/// Endpoint: PATCH /proxy/protect/integration/v1/arm-profiles/settings
#[derive(Debug, Clone)]
pub struct SetCurrentArmProfile {
    pub arm_profile_id: String,
}

impl SetCurrentArmProfile {
    pub fn new(arm_profile_id: impl Into<String>) -> Self {
        Self {
            arm_profile_id: arm_profile_id.into(),
        }
    }
}

impl Endpoint for SetCurrentArmProfile {
    const PATH: &'static str = "arm-profiles/settings";
    const METHOD: HttpMethod = HttpMethod::Patch;
    type Response = Option<Value>;

    fn request_body(&self) -> Result<Option<Value>, serde_json::Error> {
        Ok(Some(json!({ "armProfileId": self.arm_profile_id })))
    }
}

/// Enable the arm alarm with the currently selected arm profile.
/// Endpoint: POST /proxy/protect/integration/v1/arm-profiles/enable
#[derive(Debug, Clone, Default)]
pub struct EnableArmAlarm;

impl Endpoint for EnableArmAlarm {
    const PATH: &'static str = "arm-profiles/enable";
    const METHOD: HttpMethod = HttpMethod::Post;
    type Response = Option<Value>;
}

/// Disable the arm alarm.
/// Endpoint: POST /proxy/protect/integration/v1/arm-profiles/disable
#[derive(Debug, Clone, Default)]
pub struct DisableArmAlarm;

impl Endpoint for DisableArmAlarm {
    const PATH: &'static str = "arm-profiles/disable";
    const METHOD: HttpMethod = HttpMethod::Post;
    type Response = Option<Value>;
}

/// Local alarm manager. These calls fail when the console uses the external
/// alarm manager.
impl ProtectClient {
    /// Fetch all arm profiles.
    pub async fn arm_profiles(&self) -> Result<Vec<ArmProfile>> {
        self.execute(&GetArmProfiles).await
    }

    /// Create an arm profile.
    pub async fn create_arm_profile(&self, request: ArmProfileRequest) -> Result<ArmProfile> {
        self.execute(&CreateArmProfile::new(request)).await
    }

    /// Partially update an arm profile.
    pub async fn patch_arm_profile(&self, id: &str, patch: ArmProfilePatch) -> Result<ArmProfile> {
        self.execute(&PatchArmProfile::new(id, patch)).await
    }

    /// Delete an arm profile.
    pub async fn delete_arm_profile(&self, id: &str) -> Result<()> {
        self.execute(&DeleteArmProfile::new(id)).await?;
        Ok(())
    }

    /// Select the arm profile used by [`Self::enable_arm_alarm`].
    pub async fn set_current_arm_profile(&self, id: &str) -> Result<()> {
        self.execute(&SetCurrentArmProfile::new(id)).await?;
        Ok(())
    }

    /// Enable the arm alarm with the currently selected arm profile.
    pub async fn enable_arm_alarm(&self) -> Result<()> {
        self.execute(&EnableArmAlarm).await?;
        Ok(())
    }

    /// Disable the arm alarm.
    pub async fn disable_arm_alarm(&self) -> Result<()> {
        self.execute(&DisableArmAlarm).await?;
        Ok(())
    }
}
