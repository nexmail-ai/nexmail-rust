pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AcceptedSends {
    /// One per send, in your order
    #[serde(default)]
    pub sends: Vec<AcceptedSend>,
}

impl AcceptedSends {
    pub fn builder() -> AcceptedSendsBuilder {
        <AcceptedSendsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AcceptedSendsBuilder {
    sends: Option<Vec<AcceptedSend>>,
}

impl AcceptedSendsBuilder {
    pub fn sends(mut self, value: Vec<AcceptedSend>) -> Self {
        self.sends = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AcceptedSends`].
    /// This method will fail if any of the following fields are not set:
    /// - [`sends`](AcceptedSendsBuilder::sends)
    pub fn build(self) -> Result<AcceptedSends, BuildError> {
        Ok(AcceptedSends {
            sends: self
                .sends
                .ok_or_else(|| BuildError::missing_field("sends"))?,
        })
    }
}
