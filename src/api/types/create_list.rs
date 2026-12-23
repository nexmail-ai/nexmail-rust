pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateList {
    /// Unique per brand, case-insensitive. A live list with this name is returned as it is.
    #[serde(default)]
    pub name: String,
    /// Confirm signups by email (double opt-in). Default false. Only applied when the list is created.
    #[serde(rename = "doubleOptIn")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub double_opt_in: Option<bool>,
    /// Let browser signup with the publishable key add people to the list. Default true. Only applied when the list is created.
    #[serde(rename = "openToForms")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_to_forms: Option<bool>,
}

impl CreateList {
    pub fn builder() -> CreateListBuilder {
        <CreateListBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateListBuilder {
    name: Option<String>,
    double_opt_in: Option<bool>,
    open_to_forms: Option<bool>,
}

impl CreateListBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn double_opt_in(mut self, value: bool) -> Self {
        self.double_opt_in = Some(value);
        self
    }

    pub fn open_to_forms(mut self, value: bool) -> Self {
        self.open_to_forms = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateList`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](CreateListBuilder::name)
    pub fn build(self) -> Result<CreateList, BuildError> {
        Ok(CreateList {
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            double_opt_in: self.double_opt_in,
            open_to_forms: self.open_to_forms,
        })
    }
}
