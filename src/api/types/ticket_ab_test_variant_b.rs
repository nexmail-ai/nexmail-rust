pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TicketAbTestVariantB {
    /// B's subject line. Set only on a `subject_line` test.
    #[serde(rename = "subjectLine")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject_line: Option<String>,
    /// B's preview text. Set only on a `subject_line` test, and null when B keeps A's.
    #[serde(rename = "previewText")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview_text: Option<String>,
    /// How B differs, on a `hero` or `full_design` test. Null on an inbox test.
    #[serde(rename = "designDirection")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub design_direction: Option<String>,
}

impl TicketAbTestVariantB {
    pub fn builder() -> TicketAbTestVariantBBuilder {
        <TicketAbTestVariantBBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TicketAbTestVariantBBuilder {
    subject_line: Option<String>,
    preview_text: Option<String>,
    design_direction: Option<String>,
}

impl TicketAbTestVariantBBuilder {
    pub fn subject_line(mut self, value: impl Into<String>) -> Self {
        self.subject_line = Some(value.into());
        self
    }

    pub fn preview_text(mut self, value: impl Into<String>) -> Self {
        self.preview_text = Some(value.into());
        self
    }

    pub fn design_direction(mut self, value: impl Into<String>) -> Self {
        self.design_direction = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TicketAbTestVariantB`].
    pub fn build(self) -> Result<TicketAbTestVariantB, BuildError> {
        Ok(TicketAbTestVariantB {
            subject_line: self.subject_line,
            preview_text: self.preview_text,
            design_direction: self.design_direction,
        })
    }
}
