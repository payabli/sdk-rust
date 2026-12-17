pub use crate::prelude::*;

/// The payment amount and details. Required for `pay`, `auth`, and
/// `autopay`. Not allowed for `tokenize`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PayInSessionPaymentDetails {
    /// The total amount to charge, including any `serviceFee`. Must be greater than 0.
    #[serde(rename = "totalAmount")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub total_amount: f64,
    /// A service fee already included in `totalAmount`. Must be 0 or more, and less than `totalAmount`.
    #[serde(rename = "serviceFee")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub service_fee: Option<f64>,
    /// The currency code. If you leave it out, the component displays USD.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<PayInSessionPaymentDetailsCurrency>,
    /// The check number. When the customer pays by check, the number captured from the check replaces this value.
    #[serde(rename = "checkNumber")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check_number: Option<String>,
    /// A unique identifier for the check. When the customer pays by check, the value captured from the check replaces this value.
    #[serde(rename = "checkUniqueId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check_unique_id: Option<String>,
    /// A description of the order.
    #[serde(rename = "orderDescription")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_description: Option<String>,
    /// Your identifier for the order.
    #[serde(rename = "orderId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_id: Option<String>,
    /// An alternative identifier for the order.
    #[serde(rename = "orderIdAlternative")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_id_alternative: Option<String>,
    /// A description of the payment.
    #[serde(rename = "paymentDescription")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_description: Option<String>,
    /// The descriptor that appears on the customer's statement.
    #[serde(rename = "settlementDescriptor")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settlement_descriptor: Option<String>,
    /// A group number to associate with the transaction.
    #[serde(rename = "groupNumber")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_number: Option<String>,
    /// Whether the transaction is unbundled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unbundled: Option<bool>,
    /// Line-item categories for the payment. Up to 50.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub categories: Option<Vec<PayInSessionPaymentCategory>>,
    /// How to split the payment's funds between accounts. Up to 50 allocations.
    #[serde(rename = "splitFunding")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub split_funding: Option<Vec<PayInSessionSplitFunding>>,
}

impl PayInSessionPaymentDetails {
    pub fn builder() -> PayInSessionPaymentDetailsBuilder {
        <PayInSessionPaymentDetailsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PayInSessionPaymentDetailsBuilder {
    total_amount: Option<f64>,
    service_fee: Option<f64>,
    currency: Option<PayInSessionPaymentDetailsCurrency>,
    check_number: Option<String>,
    check_unique_id: Option<String>,
    order_description: Option<String>,
    order_id: Option<String>,
    order_id_alternative: Option<String>,
    payment_description: Option<String>,
    settlement_descriptor: Option<String>,
    group_number: Option<String>,
    unbundled: Option<bool>,
    categories: Option<Vec<PayInSessionPaymentCategory>>,
    split_funding: Option<Vec<PayInSessionSplitFunding>>,
}

impl PayInSessionPaymentDetailsBuilder {
    pub fn total_amount(mut self, value: f64) -> Self {
        self.total_amount = Some(value);
        self
    }

    pub fn service_fee(mut self, value: f64) -> Self {
        self.service_fee = Some(value);
        self
    }

    pub fn currency(mut self, value: PayInSessionPaymentDetailsCurrency) -> Self {
        self.currency = Some(value);
        self
    }

    pub fn check_number(mut self, value: impl Into<String>) -> Self {
        self.check_number = Some(value.into());
        self
    }

    pub fn check_unique_id(mut self, value: impl Into<String>) -> Self {
        self.check_unique_id = Some(value.into());
        self
    }

    pub fn order_description(mut self, value: impl Into<String>) -> Self {
        self.order_description = Some(value.into());
        self
    }

    pub fn order_id(mut self, value: impl Into<String>) -> Self {
        self.order_id = Some(value.into());
        self
    }

    pub fn order_id_alternative(mut self, value: impl Into<String>) -> Self {
        self.order_id_alternative = Some(value.into());
        self
    }

    pub fn payment_description(mut self, value: impl Into<String>) -> Self {
        self.payment_description = Some(value.into());
        self
    }

    pub fn settlement_descriptor(mut self, value: impl Into<String>) -> Self {
        self.settlement_descriptor = Some(value.into());
        self
    }

    pub fn group_number(mut self, value: impl Into<String>) -> Self {
        self.group_number = Some(value.into());
        self
    }

    pub fn unbundled(mut self, value: bool) -> Self {
        self.unbundled = Some(value);
        self
    }

    pub fn categories(mut self, value: Vec<PayInSessionPaymentCategory>) -> Self {
        self.categories = Some(value);
        self
    }

    pub fn split_funding(mut self, value: Vec<PayInSessionSplitFunding>) -> Self {
        self.split_funding = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PayInSessionPaymentDetails`].
    /// This method will fail if any of the following fields are not set:
    /// - [`total_amount`](PayInSessionPaymentDetailsBuilder::total_amount)
    pub fn build(self) -> Result<PayInSessionPaymentDetails, BuildError> {
        Ok(PayInSessionPaymentDetails {
            total_amount: self
                .total_amount
                .ok_or_else(|| BuildError::missing_field("total_amount"))?,
            service_fee: self.service_fee,
            currency: self.currency,
            check_number: self.check_number,
            check_unique_id: self.check_unique_id,
            order_description: self.order_description,
            order_id: self.order_id,
            order_id_alternative: self.order_id_alternative,
            payment_description: self.payment_description,
            settlement_descriptor: self.settlement_descriptor,
            group_number: self.group_number,
            unbundled: self.unbundled,
            categories: self.categories,
            split_funding: self.split_funding,
        })
    }
}
