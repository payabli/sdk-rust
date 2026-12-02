pub use crate::prelude::*;

/// The order's payment details.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct DeviceOrderPayment {
    #[serde(rename = "paymentOption")]
    pub payment_option: DeviceOrderPaymentOption,
    #[serde(rename = "paymentStatus")]
    pub payment_status: DeviceOrderPaymentStatus,
    /// The ID of the invoice Payabli created for the order.
    #[serde(rename = "invoiceId")]
    #[serde(default)]
    pub invoice_id: i64,
    /// The number of the invoice Payabli created for the order.
    #[serde(rename = "invoiceNumber")]
    #[serde(default)]
    pub invoice_number: String,
    /// When the order was paid, in UTC. `null` until it's paid.
    #[serde(rename = "paidAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::utc::option")]
    pub paid_at: Option<DateTime<Utc>>,
    /// The payment method used. `null` until the order is paid.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    /// The last four digits of the card used. `null` until the order is paid.
    #[serde(rename = "lastFour")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_four: Option<String>,
    /// The ID of the payment transaction. `null` until the order is paid.
    #[serde(rename = "transactionId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_id: Option<String>,
}

impl DeviceOrderPayment {
    pub fn builder() -> DeviceOrderPaymentBuilder {
        <DeviceOrderPaymentBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeviceOrderPaymentBuilder {
    payment_option: Option<DeviceOrderPaymentOption>,
    payment_status: Option<DeviceOrderPaymentStatus>,
    invoice_id: Option<i64>,
    invoice_number: Option<String>,
    paid_at: Option<DateTime<Utc>>,
    method: Option<String>,
    last_four: Option<String>,
    transaction_id: Option<String>,
}

impl DeviceOrderPaymentBuilder {
    pub fn payment_option(mut self, value: DeviceOrderPaymentOption) -> Self {
        self.payment_option = Some(value);
        self
    }

    pub fn payment_status(mut self, value: DeviceOrderPaymentStatus) -> Self {
        self.payment_status = Some(value);
        self
    }

    pub fn invoice_id(mut self, value: i64) -> Self {
        self.invoice_id = Some(value);
        self
    }

    pub fn invoice_number(mut self, value: impl Into<String>) -> Self {
        self.invoice_number = Some(value.into());
        self
    }

    pub fn paid_at(mut self, value: DateTime<Utc>) -> Self {
        self.paid_at = Some(value);
        self
    }

    pub fn method(mut self, value: impl Into<String>) -> Self {
        self.method = Some(value.into());
        self
    }

    pub fn last_four(mut self, value: impl Into<String>) -> Self {
        self.last_four = Some(value.into());
        self
    }

    pub fn transaction_id(mut self, value: impl Into<String>) -> Self {
        self.transaction_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DeviceOrderPayment`].
    /// This method will fail if any of the following fields are not set:
    /// - [`payment_option`](DeviceOrderPaymentBuilder::payment_option)
    /// - [`payment_status`](DeviceOrderPaymentBuilder::payment_status)
    /// - [`invoice_id`](DeviceOrderPaymentBuilder::invoice_id)
    /// - [`invoice_number`](DeviceOrderPaymentBuilder::invoice_number)
    pub fn build(self) -> Result<DeviceOrderPayment, BuildError> {
        Ok(DeviceOrderPayment {
            payment_option: self
                .payment_option
                .ok_or_else(|| BuildError::missing_field("payment_option"))?,
            payment_status: self
                .payment_status
                .ok_or_else(|| BuildError::missing_field("payment_status"))?,
            invoice_id: self
                .invoice_id
                .ok_or_else(|| BuildError::missing_field("invoice_id"))?,
            invoice_number: self
                .invoice_number
                .ok_or_else(|| BuildError::missing_field("invoice_number"))?,
            paid_at: self.paid_at,
            method: self.method,
            last_four: self.last_four,
            transaction_id: self.transaction_id,
        })
    }
}
