pub use crate::prelude::*;

/// The bank account fields. Applies to `pay` and `tokenize` when `methods` includes `ach`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PayInSessionFieldsAch {
    #[serde(rename = "holderName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holder_name: Option<PayInSessionFieldRequirement>,
}

impl PayInSessionFieldsAch {
    pub fn builder() -> PayInSessionFieldsAchBuilder {
        <PayInSessionFieldsAchBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PayInSessionFieldsAchBuilder {
    holder_name: Option<PayInSessionFieldRequirement>,
}

impl PayInSessionFieldsAchBuilder {
    pub fn holder_name(mut self, value: PayInSessionFieldRequirement) -> Self {
        self.holder_name = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PayInSessionFieldsAch`].
    pub fn build(self) -> Result<PayInSessionFieldsAch, BuildError> {
        Ok(PayInSessionFieldsAch {
            holder_name: self.holder_name,
        })
    }
}
