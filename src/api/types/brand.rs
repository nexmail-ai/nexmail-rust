pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Brand {
    /// Brand identifier, used as {clientId} in other endpoints
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tagline: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub industry: Option<String>,
    #[serde(rename = "logoUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
    #[serde(rename = "voiceSummary")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_summary: Option<String>,
    #[serde(rename = "contentDos")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_dos: Option<String>,
    #[serde(rename = "contentDonts")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_donts: Option<String>,
    /// ISO 4217 code for the brand's currency, taken from the connected store, and USD when none is set. Prices in designs are written in it.
    #[serde(rename = "currencyCode")]
    #[serde(default)]
    pub currency_code: String,
    #[serde(rename = "defaultFromName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_from_name: Option<String>,
    #[serde(rename = "defaultFromEmail")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_from_email: Option<String>,
    #[serde(rename = "defaultReplyTo")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_reply_to: Option<String>,
    #[serde(rename = "coreValues")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub core_values: Option<Vec<String>>,
    #[serde(rename = "personalityTraits")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub personality_traits: Option<Vec<String>>,
    #[serde(rename = "visualStyleKeywords")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visual_style_keywords: Option<Vec<String>>,
    #[serde(rename = "socialLinks")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub social_links: Option<HashMap<String, Option<String>>>,
    #[serde(rename = "writingStyleGuidelines")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub writing_style_guidelines: Option<HashMap<String, serde_json::Value>>,
    #[serde(default)]
    pub colors: Vec<BrandColor>,
    #[serde(default)]
    pub fonts: Vec<BrandFont>,
    #[serde(rename = "navLinks")]
    #[serde(default)]
    pub nav_links: Vec<BrandNavLink>,
    /// Website extraction state
    #[serde(rename = "extractionStatus")]
    #[serde(default)]
    pub extraction_status: BrandExtractionStatus,
    #[serde(rename = "extractedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extracted_at: Option<DateTime<FixedOffset>>,
}

impl Brand {
    pub fn builder() -> BrandBuilder {
        <BrandBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BrandBuilder {
    id: Option<String>,
    name: Option<String>,
    website: Option<String>,
    description: Option<String>,
    tagline: Option<String>,
    industry: Option<String>,
    logo_url: Option<String>,
    locale: Option<String>,
    voice_summary: Option<String>,
    content_dos: Option<String>,
    content_donts: Option<String>,
    currency_code: Option<String>,
    default_from_name: Option<String>,
    default_from_email: Option<String>,
    default_reply_to: Option<String>,
    core_values: Option<Vec<String>>,
    personality_traits: Option<Vec<String>>,
    visual_style_keywords: Option<Vec<String>>,
    social_links: Option<HashMap<String, Option<String>>>,
    writing_style_guidelines: Option<HashMap<String, serde_json::Value>>,
    colors: Option<Vec<BrandColor>>,
    fonts: Option<Vec<BrandFont>>,
    nav_links: Option<Vec<BrandNavLink>>,
    extraction_status: Option<BrandExtractionStatus>,
    extracted_at: Option<DateTime<FixedOffset>>,
}

impl BrandBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn website(mut self, value: impl Into<String>) -> Self {
        self.website = Some(value.into());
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

    pub fn currency_code(mut self, value: impl Into<String>) -> Self {
        self.currency_code = Some(value.into());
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

    pub fn social_links(mut self, value: HashMap<String, Option<String>>) -> Self {
        self.social_links = Some(value);
        self
    }

    pub fn writing_style_guidelines(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.writing_style_guidelines = Some(value);
        self
    }

    pub fn colors(mut self, value: Vec<BrandColor>) -> Self {
        self.colors = Some(value);
        self
    }

    pub fn fonts(mut self, value: Vec<BrandFont>) -> Self {
        self.fonts = Some(value);
        self
    }

    pub fn nav_links(mut self, value: Vec<BrandNavLink>) -> Self {
        self.nav_links = Some(value);
        self
    }

    pub fn extraction_status(mut self, value: BrandExtractionStatus) -> Self {
        self.extraction_status = Some(value);
        self
    }

    pub fn extracted_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.extracted_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`Brand`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](BrandBuilder::id)
    /// - [`name`](BrandBuilder::name)
    /// - [`currency_code`](BrandBuilder::currency_code)
    /// - [`colors`](BrandBuilder::colors)
    /// - [`fonts`](BrandBuilder::fonts)
    /// - [`nav_links`](BrandBuilder::nav_links)
    /// - [`extraction_status`](BrandBuilder::extraction_status)
    pub fn build(self) -> Result<Brand, BuildError> {
        Ok(Brand {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            website: self.website,
            description: self.description,
            tagline: self.tagline,
            industry: self.industry,
            logo_url: self.logo_url,
            locale: self.locale,
            voice_summary: self.voice_summary,
            content_dos: self.content_dos,
            content_donts: self.content_donts,
            currency_code: self
                .currency_code
                .ok_or_else(|| BuildError::missing_field("currency_code"))?,
            default_from_name: self.default_from_name,
            default_from_email: self.default_from_email,
            default_reply_to: self.default_reply_to,
            core_values: self.core_values,
            personality_traits: self.personality_traits,
            visual_style_keywords: self.visual_style_keywords,
            social_links: self.social_links,
            writing_style_guidelines: self.writing_style_guidelines,
            colors: self
                .colors
                .ok_or_else(|| BuildError::missing_field("colors"))?,
            fonts: self
                .fonts
                .ok_or_else(|| BuildError::missing_field("fonts"))?,
            nav_links: self
                .nav_links
                .ok_or_else(|| BuildError::missing_field("nav_links"))?,
            extraction_status: self
                .extraction_status
                .ok_or_else(|| BuildError::missing_field("extraction_status"))?,
            extracted_at: self.extracted_at,
        })
    }
}
