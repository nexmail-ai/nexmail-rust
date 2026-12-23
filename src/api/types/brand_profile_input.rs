pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BrandProfileInput {
    /// Public-facing brand name
    #[serde(rename = "brandName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brand_name: Option<String>,
    /// One-paragraph description of the brand
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Short tagline
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tagline: Option<String>,
    /// Industry
    #[serde(skip_serializing_if = "Option::is_none")]
    pub industry: Option<String>,
    /// Absolute URL of the brand logo
    #[serde(rename = "logoUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo_url: Option<String>,
    /// Default sender name for campaigns
    #[serde(rename = "defaultFromName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_from_name: Option<String>,
    /// Default sender email for campaigns
    #[serde(rename = "defaultFromEmail")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_from_email: Option<String>,
    /// Default reply-to address
    #[serde(rename = "defaultReplyTo")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_reply_to: Option<String>,
    /// Contact email shown in email footers
    #[serde(rename = "contactEmail")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_email: Option<String>,
    /// BCP-47 locale used when generating copy for this brand
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
    /// Summary of the brand voice. Free text, at most 2000 characters; a longer value is rejected with 400, never truncated.
    #[serde(rename = "voiceSummary")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_summary: Option<String>,
    /// Content guidelines: things the brand always says or does. Free text, at most 2000 characters; a longer value is rejected with 400, never truncated.
    #[serde(rename = "contentDos")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_dos: Option<String>,
    /// Content restrictions: things the brand never says or does. Free text, at most 2000 characters; a longer value is rejected with 400, never truncated.
    #[serde(rename = "contentDonts")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_donts: Option<String>,
    /// Brand core values
    #[serde(rename = "coreValues")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub core_values: Option<Vec<String>>,
    /// Brand personality traits
    #[serde(rename = "personalityTraits")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub personality_traits: Option<Vec<String>>,
    /// Visual style keywords
    #[serde(rename = "visualStyleKeywords")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visual_style_keywords: Option<Vec<String>>,
    /// Social profile URLs keyed by platform, e.g. { "instagram": "https://..." }
    #[serde(rename = "socialLinks")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub social_links: Option<HashMap<String, String>>,
    /// Writing style knobs. Merged into the stored object, so keys you omit are preserved.
    #[serde(rename = "writingStyleGuidelines")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub writing_style_guidelines: Option<HashMap<String, serde_json::Value>>,
}

impl BrandProfileInput {
    pub fn builder() -> BrandProfileInputBuilder {
        <BrandProfileInputBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BrandProfileInputBuilder {
    brand_name: Option<String>,
    description: Option<String>,
    tagline: Option<String>,
    industry: Option<String>,
    logo_url: Option<String>,
    default_from_name: Option<String>,
    default_from_email: Option<String>,
    default_reply_to: Option<String>,
    contact_email: Option<String>,
    locale: Option<String>,
    voice_summary: Option<String>,
    content_dos: Option<String>,
    content_donts: Option<String>,
    core_values: Option<Vec<String>>,
    personality_traits: Option<Vec<String>>,
    visual_style_keywords: Option<Vec<String>>,
    social_links: Option<HashMap<String, String>>,
    writing_style_guidelines: Option<HashMap<String, serde_json::Value>>,
}

impl BrandProfileInputBuilder {
    pub fn brand_name(mut self, value: impl Into<String>) -> Self {
        self.brand_name = Some(value.into());
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn tagline(mut self, value: impl Into<String>) -> Self {
        self.tagline = Some(value.into());
        self
    }

    pub fn industry(mut self, value: impl Into<String>) -> Self {
        self.industry = Some(value.into());
        self
    }

    pub fn logo_url(mut self, value: impl Into<String>) -> Self {
        self.logo_url = Some(value.into());
        self
    }

    pub fn default_from_name(mut self, value: impl Into<String>) -> Self {
        self.default_from_name = Some(value.into());
        self
    }

    pub fn default_from_email(mut self, value: impl Into<String>) -> Self {
        self.default_from_email = Some(value.into());
        self
    }

    pub fn default_reply_to(mut self, value: impl Into<String>) -> Self {
        self.default_reply_to = Some(value.into());
        self
    }

    pub fn contact_email(mut self, value: impl Into<String>) -> Self {
        self.contact_email = Some(value.into());
        self
    }

    pub fn locale(mut self, value: impl Into<String>) -> Self {
        self.locale = Some(value.into());
        self
    }

    pub fn voice_summary(mut self, value: impl Into<String>) -> Self {
        self.voice_summary = Some(value.into());
        self
    }

    pub fn content_dos(mut self, value: impl Into<String>) -> Self {
        self.content_dos = Some(value.into());
        self
    }

    pub fn content_donts(mut self, value: impl Into<String>) -> Self {
        self.content_donts = Some(value.into());
        self
    }

    pub fn core_values(mut self, value: Vec<String>) -> Self {
        self.core_values = Some(value);
        self
    }

    pub fn personality_traits(mut self, value: Vec<String>) -> Self {
        self.personality_traits = Some(value);
        self
    }

    pub fn visual_style_keywords(mut self, value: Vec<String>) -> Self {
        self.visual_style_keywords = Some(value);
        self
    }

    pub fn social_links(mut self, value: HashMap<String, String>) -> Self {
        self.social_links = Some(value);
        self
    }

    pub fn writing_style_guidelines(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.writing_style_guidelines = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BrandProfileInput`].
    pub fn build(self) -> Result<BrandProfileInput, BuildError> {
        Ok(BrandProfileInput {
            brand_name: self.brand_name,
            description: self.description,
            tagline: self.tagline,
            industry: self.industry,
            logo_url: self.logo_url,
            default_from_name: self.default_from_name,
            default_from_email: self.default_from_email,
            default_reply_to: self.default_reply_to,
            contact_email: self.contact_email,
            locale: self.locale,
            voice_summary: self.voice_summary,
            content_dos: self.content_dos,
            content_donts: self.content_donts,
            core_values: self.core_values,
            personality_traits: self.personality_traits,
            visual_style_keywords: self.visual_style_keywords,
            social_links: self.social_links,
            writing_style_guidelines: self.writing_style_guidelines,
        })
    }
}
