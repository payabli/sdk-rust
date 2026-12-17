pub use crate::prelude::*;

/// One allocation of the payment's funds.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PayInSessionSplitFunding {
    /// The entrypoint of the paypoint that receives this allocation.
    #[serde(rename = "recipientEntryPoint")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recipient_entry_point: Option<String>,
    /// The identifier of the account that receives this allocation.
    #[serde(rename = "accountId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// A description of the allocation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The allocation amount. Must be greater than 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub amount: Option<f64>,
}

impl PayInSessionSplitFunding {
    pub fn builder() -> PayInSessionSplitFundingBuilder {
        <PayInSessionSplitFundingBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PayInSessionSplitFundingBuilder {
    recipient_entry_point: Option<String>,
    account_id: Option<String>,
    description: Option<String>,
    amount: Option<f64>,
}

impl PayInSessionSplitFundingBuilder {
    pub fn recipient_entry_point(mut self, value: impl Into<String>) -> Self {
        self.recipient_entry_point = Some(value.into());
        self
    }

    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn amount(mut self, value: f64) -> Self {
        self.amount = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PayInSessionSplitFunding`].
    pub fn build(self) -> Result<PayInSessionSplitFunding, BuildError> {
        Ok(PayInSessionSplitFunding {
            recipient_entry_point: self.recipient_entry_point,
            account_id: self.account_id,
            description: self.description,
            amount: self.amount,
        })
    }
}
