pub use crate::prelude::*;

/// Bank account options. Applies to `pay` and `tokenize` when `methods`
/// includes `ach`. Not available for `auth` or `autopay`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PayInSessionAch {
    /// The bank account types the customer can choose. Defaults to both.
    #[serde(rename = "allowedAccountTypes")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_account_types: Option<Vec<PayInSessionAchAllowedAccountTypesItem>>,
    /// When `true`, the component asks the customer to enter the account number twice. Defaults to `false`.
    #[serde(rename = "confirmAccountNumber")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirm_account_number: Option<bool>,
    /// When `true`, the component asks the customer to enter the routing number twice. Defaults to `false`.
    #[serde(rename = "confirmRoutingNumber")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirm_routing_number: Option<bool>,
    /// When `true`, validates the bank account before the payment runs.
    /// Defaults to `false`. Applies to `pay` only. For `tokenize`, use
    /// `tokenization.achValidation`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub validation: Option<bool>,
    /// When `true`, requests same-day ACH processing. Defaults to `false`. Applies to `pay` only.
    #[serde(rename = "sameDay")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub same_day: Option<bool>,
}

impl PayInSessionAch {
    pub fn builder() -> PayInSessionAchBuilder {
        <PayInSessionAchBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PayInSessionAchBuilder {
    allowed_account_types: Option<Vec<PayInSessionAchAllowedAccountTypesItem>>,
    confirm_account_number: Option<bool>,
    confirm_routing_number: Option<bool>,
    validation: Option<bool>,
    same_day: Option<bool>,
}

impl PayInSessionAchBuilder {
    pub fn allowed_account_types(
        mut self,
        value: Vec<PayInSessionAchAllowedAccountTypesItem>,
    ) -> Self {
        self.allowed_account_types = Some(value);
        self
    }

    pub fn confirm_account_number(mut self, value: bool) -> Self {
        self.confirm_account_number = Some(value);
        self
    }

    pub fn confirm_routing_number(mut self, value: bool) -> Self {
        self.confirm_routing_number = Some(value);
        self
    }

    pub fn validation(mut self, value: bool) -> Self {
        self.validation = Some(value);
        self
    }

    pub fn same_day(mut self, value: bool) -> Self {
        self.same_day = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PayInSessionAch`].
    pub fn build(self) -> Result<PayInSessionAch, BuildError> {
        Ok(PayInSessionAch {
            allowed_account_types: self.allowed_account_types,
            confirm_account_number: self.confirm_account_number,
            confirm_routing_number: self.confirm_routing_number,
            validation: self.validation,
            same_day: self.same_day,
        })
    }
}
