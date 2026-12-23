pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct EstimateChannels {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub push: Option<PushEstimate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<EmailEstimate>,
}

impl EstimateChannels {
    pub fn builder() -> EstimateChannelsBuilder {
        <EstimateChannelsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EstimateChannelsBuilder {
    push: Option<PushEstimate>,
    email: Option<EmailEstimate>,
}

impl EstimateChannelsBuilder {
    pub fn push(mut self, value: PushEstimate) -> Self {
        self.push = Some(value);
        self
    }

    pub fn email(mut self, value: EmailEstimate) -> Self {
        self.email = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EstimateChannels`].
    pub fn build(self) -> Result<EstimateChannels, BuildError> {
        Ok(EstimateChannels {
            push: self.push,
            email: self.email,
        })
    }
}
