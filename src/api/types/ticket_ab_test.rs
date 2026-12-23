pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TicketAbTest {
    /// What differs between the two versions. `subject_line` ships one design with two inbox lines; `hero` and `full_design` ship two designs.
    #[serde(default)]
    pub axis: TicketAbTestAxis,
    /// What the test is expected to settle, in one line.
    #[serde(default)]
    pub hypothesis: String,
    #[serde(rename = "variantB")]
    #[serde(default)]
    pub variant_b: TicketAbTestVariantB,
    /// How the test turned out. Null until the send has gone out and your platform has figures for it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<TicketAbTestResult>,
}

impl TicketAbTest {
    pub fn builder() -> TicketAbTestBuilder {
        <TicketAbTestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TicketAbTestBuilder {
    axis: Option<TicketAbTestAxis>,
    hypothesis: Option<String>,
    variant_b: Option<TicketAbTestVariantB>,
    result: Option<TicketAbTestResult>,
}

impl TicketAbTestBuilder {
    pub fn axis(mut self, value: TicketAbTestAxis) -> Self {
        self.axis = Some(value);
        self
    }

    pub fn hypothesis(mut self, value: impl Into<String>) -> Self {
        self.hypothesis = Some(value.into());
        self
    }

    pub fn variant_b(mut self, value: TicketAbTestVariantB) -> Self {
        self.variant_b = Some(value);
        self
    }

    pub fn result(mut self, value: TicketAbTestResult) -> Self {
        self.result = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TicketAbTest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`axis`](TicketAbTestBuilder::axis)
    /// - [`hypothesis`](TicketAbTestBuilder::hypothesis)
    /// - [`variant_b`](TicketAbTestBuilder::variant_b)
    pub fn build(self) -> Result<TicketAbTest, BuildError> {
        Ok(TicketAbTest {
            axis: self.axis.ok_or_else(|| BuildError::missing_field("axis"))?,
            hypothesis: self
                .hypothesis
                .ok_or_else(|| BuildError::missing_field("hypothesis"))?,
            variant_b: self
                .variant_b
                .ok_or_else(|| BuildError::missing_field("variant_b"))?,
            result: self.result,
        })
    }
}
