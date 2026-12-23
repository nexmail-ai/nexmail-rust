pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EspCreateCampaign {
    /// nexmail template id to build the campaign from
    #[serde(rename = "templateId")]
    #[serde(default)]
    pub template_id: String,
    /// Target provider. Omit to use the first connected ESP.
    #[serde(rename = "espProvider")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub esp_provider: Option<String>,
    /// Subject line
    #[serde(default)]
    pub subject: String,
    /// Inbox preview text
    #[serde(rename = "previewText")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview_text: Option<String>,
    /// Sender name shown to recipients
    #[serde(rename = "fromName")]
    #[serde(default)]
    pub from_name: String,
    /// Sender address; must be verified in the ESP
    #[serde(rename = "fromEmail")]
    #[serde(default)]
    pub from_email: String,
    /// Reply-to address, defaults to fromEmail
    #[serde(rename = "replyTo")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<String>,
    /// Audience ids to send to
    #[serde(rename = "includeAudienceIds")]
    #[serde(default)]
    pub include_audience_ids: Vec<String>,
    /// Audience ids to exclude
    #[serde(rename = "excludeAudienceIds")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_audience_ids: Option<Vec<String>>,
    /// Rejected when the provider does not advertise the option.
    #[serde(rename = "sendTimeOption")]
    #[serde(default)]
    pub send_time_option: EspCreateCampaignSendTimeOption,
    /// ISO 8601; required for 'scheduled' and 'throttled'
    #[serde(rename = "scheduledAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduled_at: Option<String>,
    /// Recipients released per hour for 'throttled'
    #[serde(rename = "throttlePercentage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub throttle_percentage: Option<f64>,
    /// Campaign name in the ESP, defaults to the subject
    #[serde(rename = "campaignName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub campaign_name: Option<String>,
    /// Release the campaign. Requires the esp:send scope. With sendTimeOption 'send_now' this delivers to the audience immediately and cannot be undone. Leave false to create a draft.
    #[serde(rename = "publishAfterCreate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub publish_after_create: Option<bool>,
    /// Skip recipients emailed within the ESP smart-sending window
    #[serde(rename = "useSmartSending")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub use_smart_sending: Option<bool>,
    /// How the campaign's template opens in the ESP. Defaults to 'hybrid', which Klaviyo receives as its native drag-and-drop blocks. Downgraded to 'code' only when the template has no editable region.
    #[serde(rename = "editorType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub editor_type: Option<EspCreateCampaignEditorType>,
    /// When 'auto', appends a minimal unsubscribe footer if the template has none
    #[serde(rename = "complianceFooter")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compliance_footer: Option<EspCreateCampaignComplianceFooter>,
    /// 'omnichannel' creates a multi-channel campaign (Klaviyo omnichannel) the brand can add SMS or push messages to in the ESP. Only for providers whose capabilities.campaign.supportsOmnichannel is true (else 400 OMNICHANNEL_UNSUPPORTED). Always creates a new campaign, left as a draft unless publishAfterCreate is set.
    #[serde(rename = "campaignFormat")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub campaign_format: Option<EspCreateCampaignCampaignFormat>,
    /// Omnichannel only, at most 10. Each path is its own audience and gets its own copy of the email; includeAudienceIds may then be empty. When absent, one path is built from includeAudienceIds / excludeAudienceIds. Not combinable with an A/B test (400 OMNICHANNEL_AB_UNSUPPORTED).
    #[serde(rename = "audiencePaths")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audience_paths: Option<Vec<CampaignAudiencePath>>,
}

impl EspCreateCampaign {
    pub fn builder() -> EspCreateCampaignBuilder {
        <EspCreateCampaignBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EspCreateCampaignBuilder {
    template_id: Option<String>,
    esp_provider: Option<String>,
    subject: Option<String>,
    preview_text: Option<String>,
    from_name: Option<String>,
    from_email: Option<String>,
    reply_to: Option<String>,
    include_audience_ids: Option<Vec<String>>,
    exclude_audience_ids: Option<Vec<String>>,
    send_time_option: Option<EspCreateCampaignSendTimeOption>,
    scheduled_at: Option<String>,
    throttle_percentage: Option<f64>,
    campaign_name: Option<String>,
    publish_after_create: Option<bool>,
    use_smart_sending: Option<bool>,
    editor_type: Option<EspCreateCampaignEditorType>,
    compliance_footer: Option<EspCreateCampaignComplianceFooter>,
    campaign_format: Option<EspCreateCampaignCampaignFormat>,
    audience_paths: Option<Vec<CampaignAudiencePath>>,
}

impl EspCreateCampaignBuilder {
    pub fn template_id(mut self, value: impl Into<String>) -> Self {
        self.template_id = Some(value.into());
        self
    }

    pub fn esp_provider(mut self, value: impl Into<String>) -> Self {
        self.esp_provider = Some(value.into());
        self
    }

    pub fn subject(mut self, value: impl Into<String>) -> Self {
        self.subject = Some(value.into());
        self
    }

    pub fn preview_text(mut self, value: impl Into<String>) -> Self {
        self.preview_text = Some(value.into());
        self
    }

    pub fn from_name(mut self, value: impl Into<String>) -> Self {
        self.from_name = Some(value.into());
        self
    }

    pub fn from_email(mut self, value: impl Into<String>) -> Self {
        self.from_email = Some(value.into());
        self
    }

    pub fn reply_to(mut self, value: impl Into<String>) -> Self {
        self.reply_to = Some(value.into());
        self
    }

    pub fn include_audience_ids(mut self, value: Vec<String>) -> Self {
        self.include_audience_ids = Some(value);
        self
    }

    pub fn exclude_audience_ids(mut self, value: Vec<String>) -> Self {
        self.exclude_audience_ids = Some(value);
        self
    }

    pub fn send_time_option(mut self, value: EspCreateCampaignSendTimeOption) -> Self {
        self.send_time_option = Some(value);
        self
    }

    pub fn scheduled_at(mut self, value: impl Into<String>) -> Self {
        self.scheduled_at = Some(value.into());
        self
    }

    pub fn throttle_percentage(mut self, value: f64) -> Self {
        self.throttle_percentage = Some(value);
        self
    }

    pub fn campaign_name(mut self, value: impl Into<String>) -> Self {
        self.campaign_name = Some(value.into());
        self
    }

    pub fn publish_after_create(mut self, value: bool) -> Self {
        self.publish_after_create = Some(value);
        self
    }

    pub fn use_smart_sending(mut self, value: bool) -> Self {
        self.use_smart_sending = Some(value);
        self
    }

    pub fn editor_type(mut self, value: EspCreateCampaignEditorType) -> Self {
        self.editor_type = Some(value);
        self
    }

    pub fn compliance_footer(mut self, value: EspCreateCampaignComplianceFooter) -> Self {
        self.compliance_footer = Some(value);
        self
    }

    pub fn campaign_format(mut self, value: EspCreateCampaignCampaignFormat) -> Self {
        self.campaign_format = Some(value);
        self
    }

    pub fn audience_paths(mut self, value: Vec<CampaignAudiencePath>) -> Self {
        self.audience_paths = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EspCreateCampaign`].
    /// This method will fail if any of the following fields are not set:
    /// - [`template_id`](EspCreateCampaignBuilder::template_id)
    /// - [`subject`](EspCreateCampaignBuilder::subject)
    /// - [`from_name`](EspCreateCampaignBuilder::from_name)
    /// - [`from_email`](EspCreateCampaignBuilder::from_email)
    /// - [`include_audience_ids`](EspCreateCampaignBuilder::include_audience_ids)
    /// - [`send_time_option`](EspCreateCampaignBuilder::send_time_option)
    pub fn build(self) -> Result<EspCreateCampaign, BuildError> {
        Ok(EspCreateCampaign {
            template_id: self
                .template_id
                .ok_or_else(|| BuildError::missing_field("template_id"))?,
            esp_provider: self.esp_provider,
            subject: self
                .subject
                .ok_or_else(|| BuildError::missing_field("subject"))?,
            preview_text: self.preview_text,
            from_name: self
                .from_name
                .ok_or_else(|| BuildError::missing_field("from_name"))?,
            from_email: self
                .from_email
                .ok_or_else(|| BuildError::missing_field("from_email"))?,
            reply_to: self.reply_to,
            include_audience_ids: self
                .include_audience_ids
                .ok_or_else(|| BuildError::missing_field("include_audience_ids"))?,
            exclude_audience_ids: self.exclude_audience_ids,
            send_time_option: self
                .send_time_option
                .ok_or_else(|| BuildError::missing_field("send_time_option"))?,
            scheduled_at: self.scheduled_at,
            throttle_percentage: self.throttle_percentage,
            campaign_name: self.campaign_name,
            publish_after_create: self.publish_after_create,
            use_smart_sending: self.use_smart_sending,
            editor_type: self.editor_type,
            compliance_footer: self.compliance_footer,
            campaign_format: self.campaign_format,
            audience_paths: self.audience_paths,
        })
    }
}
