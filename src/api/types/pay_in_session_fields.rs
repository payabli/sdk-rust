pub use crate::prelude::*;

/// Which payment fields the component shows, for each offered method. Each
/// field is `required` by default. Configure only the methods you offer.
/// Not available for `autopay`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PayInSessionFields {
    /// The card fields. Applies to `pay`, `auth`, and `tokenize` when `methods` includes `card`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card: Option<PayInSessionFieldsCard>,
    /// The bank account fields. Applies to `pay` and `tokenize` when `methods` includes `ach`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ach: Option<PayInSessionFieldsAch>,
    /// The check fields. Applies to `pay` when `methods` includes `check`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check: Option<PayInSessionFieldsCheck>,
}

impl PayInSessionFields {
    pub fn builder() -> PayInSessionFieldsBuilder {
        <PayInSessionFieldsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PayInSessionFieldsBuilder {
    card: Option<PayInSessionFieldsCard>,
    ach: Option<PayInSessionFieldsAch>,
    check: Option<PayInSessionFieldsCheck>,
}

impl PayInSessionFieldsBuilder {
    pub fn card(mut self, value: PayInSessionFieldsCard) -> Self {
        self.card = Some(value);
        self
    }

    pub fn ach(mut self, value: PayInSessionFieldsAch) -> Self {
        self.ach = Some(value);
        self
    }

    pub fn check(mut self, value: PayInSessionFieldsCheck) -> Self {
        self.check = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PayInSessionFields`].
    pub fn build(self) -> Result<PayInSessionFields, BuildError> {
        Ok(PayInSessionFields {
            card: self.card,
            ach: self.ach,
            check: self.check,
        })
    }
}
