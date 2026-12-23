pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TemplateResponse {
    pub data: Template,
}

impl TemplateResponse {
    pub fn builder() -> TemplateResponseBuilder {
        <TemplateResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TemplateResponseBuilder {
    data: Option<Template>,
}

impl TemplateResponseBuilder {
    pub fn data(mut self, value: Template) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TemplateResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](TemplateResponseBuilder::data)
    pub fn build(self) -> Result<TemplateResponse, BuildError> {
        Ok(TemplateResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
