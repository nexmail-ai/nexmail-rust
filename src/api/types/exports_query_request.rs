pub use crate::prelude::*;

/// Query parameters for exports
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ExportsQueryRequest {
    /// Repeat the parameter for each template: ?templateId=a&templateId=b
    #[serde(rename = "templateId")]
    #[serde(default)]
    pub template_id: Vec<Option<String>>,
}

impl ExportsQueryRequest {
    pub fn builder() -> ExportsQueryRequestBuilder {
        <ExportsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ExportsQueryRequestBuilder {
    template_id: Option<Vec<Option<String>>>,
}

impl ExportsQueryRequestBuilder {
    pub fn template_id(mut self, value: Vec<Option<String>>) -> Self {
        self.template_id = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ExportsQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`template_id`](ExportsQueryRequestBuilder::template_id)
    pub fn build(self) -> Result<ExportsQueryRequest, BuildError> {
        Ok(ExportsQueryRequest {
            template_id: self
                .template_id
                .ok_or_else(|| BuildError::missing_field("template_id"))?,
        })
    }
}
