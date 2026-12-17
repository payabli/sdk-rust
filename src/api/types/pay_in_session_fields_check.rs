pub use crate::prelude::*;

/// The check fields. Applies to `pay` when `methods` includes `check`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PayInSessionFieldsCheck {
    #[serde(rename = "holderName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holder_name: Option<PayInSessionFieldRequirement>,
}

impl PayInSessionFieldsCheck {
    pub fn builder() -> PayInSessionFieldsCheckBuilder {
        <PayInSessionFieldsCheckBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PayInSessionFieldsCheckBuilder {
    holder_name: Option<PayInSessionFieldRequirement>,
}

impl PayInSessionFieldsCheckBuilder {
    pub fn holder_name(mut self, value: PayInSessionFieldRequirement) -> Self {
        self.holder_name = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PayInSessionFieldsCheck`].
    pub fn build(self) -> Result<PayInSessionFieldsCheck, BuildError> {
        Ok(PayInSessionFieldsCheck {
            holder_name: self.holder_name,
        })
    }
}
