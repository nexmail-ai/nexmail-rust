pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct Profiles {
    /// Every profile of the brand with this address, oldest first (a brand can hold one person as a store, an ESP and a nexmail row); empty when none
    #[serde(default)]
    pub profiles: Vec<ProfileDetail>,
}

impl Profiles {
    pub fn builder() -> ProfilesBuilder {
        <ProfilesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProfilesBuilder {
    profiles: Option<Vec<ProfileDetail>>,
}

impl ProfilesBuilder {
    pub fn profiles(mut self, value: Vec<ProfileDetail>) -> Self {
        self.profiles = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`Profiles`].
    /// This method will fail if any of the following fields are not set:
    /// - [`profiles`](ProfilesBuilder::profiles)
    pub fn build(self) -> Result<Profiles, BuildError> {
        Ok(Profiles {
            profiles: self
                .profiles
                .ok_or_else(|| BuildError::missing_field("profiles"))?,
        })
    }
}
