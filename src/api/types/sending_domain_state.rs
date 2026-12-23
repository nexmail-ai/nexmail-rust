pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SendingDomainState {
    /// Null until a sending domain is set up
    #[serde(rename = "sendingDomain")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sending_domain: Option<SendingDomain>,
}

impl SendingDomainState {
    pub fn builder() -> SendingDomainStateBuilder {
        <SendingDomainStateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SendingDomainStateBuilder {
    sending_domain: Option<SendingDomain>,
}

impl SendingDomainStateBuilder {
    pub fn sending_domain(mut self, value: SendingDomain) -> Self {
        self.sending_domain = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SendingDomainState`].
    pub fn build(self) -> Result<SendingDomainState, BuildError> {
        Ok(SendingDomainState {
            sending_domain: self.sending_domain,
        })
    }
}
