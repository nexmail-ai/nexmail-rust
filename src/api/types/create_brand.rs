pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CreateBrand {
    /// Brand name
    #[serde(default)]
    pub name: String,
    /// What the brand is created on. Required. white_glove_trial: not billed, on a timed Base trial (the whole service, no card, for the organization's trial length; refused for a Shopify-billed organization). white_glove: the Base plan, the managed service, billed on its add-on. figma_only: the Figma plugin add-on. An add-on plan is charged to the payment method on file; with none on file the brand waits on the billing page in the app until one is added.
    #[serde(default)]
    pub plan: BrandPlan,
    /// Accepted for older clients and ignored: what the trial works on is set in the brand setup.
    #[serde(rename = "trialBrief")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trial_brief: Option<String>,
    /// Brand website. Required if scrapeWebsite is true.
    #[serde(rename = "websiteUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub website_url: Option<String>,
    /// Run AI brand extraction against websiteUrl (colors, fonts, logo, voice, nav links). Runs asynchronously; poll GET /brands/{clientId}/extraction for progress. Defaults to true when websiteUrl is supplied.
    #[serde(rename = "scrapeWebsite")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scrape_website: Option<bool>,
    /// Brand profile fields to set immediately. Applied after creation, so anything you supply here wins over a concurrent extraction only if extraction has not finished yet -- supply these with scrapeWebsite false for deterministic results.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile: Option<BrandProfileInput>,
}

impl CreateBrand {
    pub fn builder() -> CreateBrandBuilder {
        <CreateBrandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateBrandBuilder {
    name: Option<String>,
    plan: Option<BrandPlan>,
    trial_brief: Option<String>,
    website_url: Option<String>,
    scrape_website: Option<bool>,
    profile: Option<BrandProfileInput>,
}

impl CreateBrandBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn plan(mut self, value: BrandPlan) -> Self {
        self.plan = Some(value);
        self
    }

    pub fn trial_brief(mut self, value: impl Into<String>) -> Self {
        self.trial_brief = Some(value.into());
        self
    }

    pub fn website_url(mut self, value: impl Into<String>) -> Self {
        self.website_url = Some(value.into());
        self
    }

    pub fn scrape_website(mut self, value: bool) -> Self {
        self.scrape_website = Some(value);
        self
    }

    pub fn profile(mut self, value: BrandProfileInput) -> Self {
        self.profile = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateBrand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](CreateBrandBuilder::name)
    /// - [`plan`](CreateBrandBuilder::plan)
    pub fn build(self) -> Result<CreateBrand, BuildError> {
        Ok(CreateBrand {
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            plan: self.plan.ok_or_else(|| BuildError::missing_field("plan"))?,
            trial_brief: self.trial_brief,
            website_url: self.website_url,
            scrape_website: self.scrape_website,
            profile: self.profile,
        })
    }
}
