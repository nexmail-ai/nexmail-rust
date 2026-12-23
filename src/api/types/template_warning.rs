pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TemplateWarning {
    /// Stable machine-readable kind, safe to branch on.
    pub code: TemplateWarningCode,
    /// Which specific thing was affected, and what was done about it.
    #[serde(default)]
    pub detail: String,
}

impl TemplateWarning {
    pub fn builder() -> TemplateWarningBuilder {
        <TemplateWarningBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TemplateWarningBuilder {
    code: Option<TemplateWarningCode>,
    detail: Option<String>,
}

impl TemplateWarningBuilder {
    pub fn code(mut self, value: TemplateWarningCode) -> Self {
        self.code = Some(value);
        self
    }

    pub fn detail(mut self, value: impl Into<String>) -> Self {
        self.detail = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TemplateWarning`].
    /// This method will fail if any of the following fields are not set:
    /// - [`code`](TemplateWarningBuilder::code)
    /// - [`detail`](TemplateWarningBuilder::detail)
    pub fn build(self) -> Result<TemplateWarning, BuildError> {
        Ok(TemplateWarning {
            code: self.code.ok_or_else(|| BuildError::missing_field("code"))?,
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
        })
    }
}
