pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct OnsiteSubscribe {
    /// The brand's publishable key (pk_...). Required here or as the k query parameter; a form that posts application/json must use the query parameter, which its CORS preflight carries.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub k: Option<String>,
    /// The list to join. It must be open to signup forms (list settings); otherwise nothing happens, with the same 202.
    #[serde(rename = "listId")]
    #[serde(default)]
    pub list_id: String,
    /// Checked for syntax only; 400 when it cannot be an address
    #[serde(default)]
    pub email: String,
    /// Stored as E.164 where it can be made out. No SMS consent is recorded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    /// Filled only when the profile has none
    #[serde(rename = "firstName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    /// Filled only when the profile has none
    #[serde(rename = "lastName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// Custom profile properties: at most 20 keys and 4 KB, text of at most 500 characters, numbers, booleans or lists of at most 20 texts. A key the profile already has keeps its value; reserved keys (email, phone, names, $-prefixed) are ignored. New keys join the property catalog with source form.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub properties: Option<HashMap<String, serde_json::Value>>,
    /// The snippet's anonymous id (nexmail.anonymousId()); this browser's activity is joined to the person
    #[serde(rename = "anonymousId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anonymous_id: Option<String>,
    /// The page the form is on; stored on the consent record without its query
    #[serde(rename = "pageUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_url: Option<String>,
    /// The consent wording shown next to the form
    #[serde(rename = "consentText")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub consent_text: Option<String>,
    /// Honeypot: a form field hidden from people. Anything in it marks the post as automated, and it is dropped with the same 202.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hp: Option<String>,
    /// Cloudflare Turnstile response token, required when the brand set up Turnstile on its key (the snippet sends it as turnstileToken). A missing or failed token is dropped with the same 202.
    #[serde(rename = "turnstileToken")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turnstile_token: Option<String>,
    /// The same token under the field name Turnstile puts in a form (cf-turnstile-response); turnstileToken wins when both are sent.
    #[serde(rename = "cf-turnstile-response")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cf_turnstile_response: Option<String>,
}

impl OnsiteSubscribe {
    pub fn builder() -> OnsiteSubscribeBuilder {
        <OnsiteSubscribeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct OnsiteSubscribeBuilder {
    k: Option<String>,
    list_id: Option<String>,
    email: Option<String>,
    phone: Option<String>,
    first_name: Option<String>,
    last_name: Option<String>,
    properties: Option<HashMap<String, serde_json::Value>>,
    anonymous_id: Option<String>,
    page_url: Option<String>,
    consent_text: Option<String>,
    hp: Option<String>,
    turnstile_token: Option<String>,
    cf_turnstile_response: Option<String>,
}

impl OnsiteSubscribeBuilder {
    pub fn k(mut self, value: impl Into<String>) -> Self {
        self.k = Some(value.into());
        self
    }

    pub fn list_id(mut self, value: impl Into<String>) -> Self {
        self.list_id = Some(value.into());
        self
    }

    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    pub fn phone(mut self, value: impl Into<String>) -> Self {
        self.phone = Some(value.into());
        self
    }

    pub fn first_name(mut self, value: impl Into<String>) -> Self {
        self.first_name = Some(value.into());
        self
    }

    pub fn last_name(mut self, value: impl Into<String>) -> Self {
        self.last_name = Some(value.into());
        self
    }

    pub fn properties(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.properties = Some(value);
        self
    }

    pub fn anonymous_id(mut self, value: impl Into<String>) -> Self {
        self.anonymous_id = Some(value.into());
        self
    }

    pub fn page_url(mut self, value: impl Into<String>) -> Self {
        self.page_url = Some(value.into());
        self
    }

    pub fn consent_text(mut self, value: impl Into<String>) -> Self {
        self.consent_text = Some(value.into());
        self
    }

    pub fn hp(mut self, value: impl Into<String>) -> Self {
        self.hp = Some(value.into());
        self
    }

    pub fn turnstile_token(mut self, value: impl Into<String>) -> Self {
        self.turnstile_token = Some(value.into());
        self
    }

    pub fn cf_turnstile_response(mut self, value: impl Into<String>) -> Self {
        self.cf_turnstile_response = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`OnsiteSubscribe`].
    /// This method will fail if any of the following fields are not set:
    /// - [`list_id`](OnsiteSubscribeBuilder::list_id)
    /// - [`email`](OnsiteSubscribeBuilder::email)
    pub fn build(self) -> Result<OnsiteSubscribe, BuildError> {
        Ok(OnsiteSubscribe {
            k: self.k,
            list_id: self
                .list_id
                .ok_or_else(|| BuildError::missing_field("list_id"))?,
            email: self
                .email
                .ok_or_else(|| BuildError::missing_field("email"))?,
            phone: self.phone,
            first_name: self.first_name,
            last_name: self.last_name,
            properties: self.properties,
            anonymous_id: self.anonymous_id,
            page_url: self.page_url,
            consent_text: self.consent_text,
            hp: self.hp,
            turnstile_token: self.turnstile_token,
            cf_turnstile_response: self.cf_turnstile_response,
        })
    }
}
