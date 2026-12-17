pub use crate::prelude::*;

/// Default values the component pre-selects.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PayInSessionDefaults {
    /// The bank account type the component pre-selects. It must be one of
    /// `ach.allowedAccountTypes`. If you leave it out, the component selects
    /// the first allowed account type. Not available for `auth` or
    /// `autopay`.
    #[serde(rename = "achAccountType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ach_account_type: Option<PayInSessionDefaultsAchAccountType>,
}

impl PayInSessionDefaults {
    pub fn builder() -> PayInSessionDefaultsBuilder {
        <PayInSessionDefaultsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PayInSessionDefaultsBuilder {
    ach_account_type: Option<PayInSessionDefaultsAchAccountType>,
}

impl PayInSessionDefaultsBuilder {
    pub fn ach_account_type(mut self, value: PayInSessionDefaultsAchAccountType) -> Self {
        self.ach_account_type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PayInSessionDefaults`].
    pub fn build(self) -> Result<PayInSessionDefaults, BuildError> {
        Ok(PayInSessionDefaults {
            ach_account_type: self.ach_account_type,
        })
    }
}
