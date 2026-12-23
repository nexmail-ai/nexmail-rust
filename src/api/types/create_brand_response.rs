pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CreateBrandResponse {
    pub data: Brand,
    /// The plan the brand was created on, as requested.
    #[serde(default)]
    pub plan: BrandPlan,
    /// With plan white_glove_trial: the trial engagement opened for the brand. Null otherwise, and null if the brand was created but its trial could not be opened.
    #[serde(rename = "whiteGloveTrialEngagementId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub white_glove_trial_engagement_id: Option<String>,
}

impl CreateBrandResponse {
    pub fn builder() -> CreateBrandResponseBuilder {
        <CreateBrandResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateBrandResponseBuilder {
    data: Option<Brand>,
    plan: Option<BrandPlan>,
    white_glove_trial_engagement_id: Option<String>,
}

impl CreateBrandResponseBuilder {
    pub fn data(mut self, value: Brand) -> Self {
        self.data = Some(value);
        self
    }

    pub fn plan(mut self, value: BrandPlan) -> Self {
        self.plan = Some(value);
        self
    }

    pub fn white_glove_trial_engagement_id(mut self, value: impl Into<String>) -> Self {
        self.white_glove_trial_engagement_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateBrandResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](CreateBrandResponseBuilder::data)
    /// - [`plan`](CreateBrandResponseBuilder::plan)
    pub fn build(self) -> Result<CreateBrandResponse, BuildError> {
        Ok(CreateBrandResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            plan: self.plan.ok_or_else(|| BuildError::missing_field("plan"))?,
            white_glove_trial_engagement_id: self.white_glove_trial_engagement_id,
        })
    }
}
