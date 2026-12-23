pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ProfileSuppression {
    /// The weightiest suppression that blocks the address
    #[serde(default)]
    pub reason: SuppressionReason,
    /// global: a hard bounce, which blocks the address for every brand; client: this brand only
    #[serde(default)]
    pub scope: SuppressionScope,
}

impl ProfileSuppression {
    pub fn builder() -> ProfileSuppressionBuilder {
        <ProfileSuppressionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProfileSuppressionBuilder {
    reason: Option<SuppressionReason>,
    scope: Option<SuppressionScope>,
}

impl ProfileSuppressionBuilder {
    pub fn reason(mut self, value: SuppressionReason) -> Self {
        self.reason = Some(value);
        self
    }

    pub fn scope(mut self, value: SuppressionScope) -> Self {
        self.scope = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProfileSuppression`].
    /// This method will fail if any of the following fields are not set:
    /// - [`reason`](ProfileSuppressionBuilder::reason)
    /// - [`scope`](ProfileSuppressionBuilder::scope)
    pub fn build(self) -> Result<ProfileSuppression, BuildError> {
        Ok(ProfileSuppression {
            reason: self
                .reason
                .ok_or_else(|| BuildError::missing_field("reason"))?,
            scope: self
                .scope
                .ok_or_else(|| BuildError::missing_field("scope"))?,
        })
    }
}
