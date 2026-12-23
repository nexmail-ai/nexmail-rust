pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SendChannels {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub push: Option<PushTotals>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<EmailTotals>,
}

impl SendChannels {
    pub fn builder() -> SendChannelsBuilder {
        <SendChannelsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SendChannelsBuilder {
    push: Option<PushTotals>,
    email: Option<EmailTotals>,
}

impl SendChannelsBuilder {
    pub fn push(mut self, value: PushTotals) -> Self {
        self.push = Some(value);
        self
    }

    pub fn email(mut self, value: EmailTotals) -> Self {
        self.email = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SendChannels`].
    pub fn build(self) -> Result<SendChannels, BuildError> {
        Ok(SendChannels {
            push: self.push,
            email: self.email,
        })
    }
}
