pub use crate::prelude::*;

/// A line-item category for the payment.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PayInSessionPaymentCategory {
    /// The category name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// A description of the category.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The category amount. Must be greater than 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub amount: Option<f64>,
    /// The quantity for the category.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub qty: Option<i64>,
}

impl PayInSessionPaymentCategory {
    pub fn builder() -> PayInSessionPaymentCategoryBuilder {
        <PayInSessionPaymentCategoryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PayInSessionPaymentCategoryBuilder {
    label: Option<String>,
    description: Option<String>,
    amount: Option<f64>,
    qty: Option<i64>,
}

impl PayInSessionPaymentCategoryBuilder {
    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.label = Some(value.into());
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

    pub fn qty(mut self, value: i64) -> Self {
        self.qty = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PayInSessionPaymentCategory`].
    pub fn build(self) -> Result<PayInSessionPaymentCategory, BuildError> {
        Ok(PayInSessionPaymentCategory {
            label: self.label,
            description: self.description,
            amount: self.amount,
            qty: self.qty,
        })
    }
}
