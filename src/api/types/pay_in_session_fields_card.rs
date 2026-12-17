pub use crate::prelude::*;

/// The card fields. Applies to `pay`, `auth`, and `tokenize` when `methods` includes `card`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PayInSessionFieldsCard {
    #[serde(rename = "holderName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holder_name: Option<PayInSessionFieldRequirement>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cvv: Option<PayInSessionFieldRequirement>,
    #[serde(rename = "postalCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<PayInSessionFieldRequirement>,
}

impl PayInSessionFieldsCard {
    pub fn builder() -> PayInSessionFieldsCardBuilder {
        <PayInSessionFieldsCardBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PayInSessionFieldsCardBuilder {
    holder_name: Option<PayInSessionFieldRequirement>,
    cvv: Option<PayInSessionFieldRequirement>,
    postal_code: Option<PayInSessionFieldRequirement>,
}

impl PayInSessionFieldsCardBuilder {
    pub fn holder_name(mut self, value: PayInSessionFieldRequirement) -> Self {
        self.holder_name = Some(value);
        self
    }

    pub fn cvv(mut self, value: PayInSessionFieldRequirement) -> Self {
        self.cvv = Some(value);
        self
    }

    pub fn postal_code(mut self, value: PayInSessionFieldRequirement) -> Self {
        self.postal_code = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PayInSessionFieldsCard`].
    pub fn build(self) -> Result<PayInSessionFieldsCard, BuildError> {
        Ok(PayInSessionFieldsCard {
            holder_name: self.holder_name,
            cvv: self.cvv,
            postal_code: self.postal_code,
        })
    }
}
