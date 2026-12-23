pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct OmnichannelDraftListResponse {
    #[serde(default)]
    pub drafts: Vec<OmnichannelDraft>,
}

impl OmnichannelDraftListResponse {
    pub fn builder() -> OmnichannelDraftListResponseBuilder {
        <OmnichannelDraftListResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct OmnichannelDraftListResponseBuilder {
    drafts: Option<Vec<OmnichannelDraft>>,
}

impl OmnichannelDraftListResponseBuilder {
    pub fn drafts(mut self, value: Vec<OmnichannelDraft>) -> Self {
        self.drafts = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`OmnichannelDraftListResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`drafts`](OmnichannelDraftListResponseBuilder::drafts)
    pub fn build(self) -> Result<OmnichannelDraftListResponse, BuildError> {
        Ok(OmnichannelDraftListResponse {
            drafts: self
                .drafts
                .ok_or_else(|| BuildError::missing_field("drafts"))?,
        })
    }
}
