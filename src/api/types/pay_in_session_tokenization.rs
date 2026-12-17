pub use crate::prelude::*;

/// How to save the payment method. Required for `tokenize`, and not allowed
/// for other operations.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct PayInSessionTokenization {
    /// How long the saved payment method is valid.
    ///
    /// - `temporary`: valid for 12 hours.
    /// - `permanent`: doesn't expire.
    pub lifetime: PayInSessionTokenizationLifetime,
    /// Whether the saved payment method belongs to a customer.
    ///
    /// - `customer`: links the payment method to the customer in
    /// `customerData`, which is required.
    /// - `anonymous`: saves the payment method without a customer.
    /// `customerData` isn't allowed.
    ///
    /// Apple Pay and Google Pay require `customer`.
    #[serde(rename = "customerMode")]
    pub customer_mode: PayInSessionTokenizationCustomerMode,
    /// When `true`, creates a customer record from `customerData` if no
    /// matching customer exists. Defaults to `false`. Requires
    /// `customerMode` to be `customer`.
    #[serde(rename = "forceCustomerCreation")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub force_customer_creation: Option<bool>,
    /// When `true`, validates the bank account when it's saved. Defaults to
    /// `false`. Requires `methods` to include `ach`.
    #[serde(rename = "achValidation")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ach_validation: Option<bool>,
    /// A description of the saved payment method, 1 to 255 characters.
    #[serde(rename = "methodDescription")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method_description: Option<String>,
    /// The token type to create. If you leave it out, Payabli uses the
    /// default for the paypoint.
    ///
    /// - `0`: single use
    /// - `1`: universal
    /// - `2`: network token
    #[serde(rename = "methodType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method_type: Option<i64>,
}

impl PayInSessionTokenization {
    pub fn builder() -> PayInSessionTokenizationBuilder {
        <PayInSessionTokenizationBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PayInSessionTokenizationBuilder {
    lifetime: Option<PayInSessionTokenizationLifetime>,
    customer_mode: Option<PayInSessionTokenizationCustomerMode>,
    force_customer_creation: Option<bool>,
    ach_validation: Option<bool>,
    method_description: Option<String>,
    method_type: Option<i64>,
}

impl PayInSessionTokenizationBuilder {
    pub fn lifetime(mut self, value: PayInSessionTokenizationLifetime) -> Self {
        self.lifetime = Some(value);
        self
    }

    pub fn customer_mode(mut self, value: PayInSessionTokenizationCustomerMode) -> Self {
        self.customer_mode = Some(value);
        self
    }

    pub fn force_customer_creation(mut self, value: bool) -> Self {
        self.force_customer_creation = Some(value);
        self
    }

    pub fn ach_validation(mut self, value: bool) -> Self {
        self.ach_validation = Some(value);
        self
    }

    pub fn method_description(mut self, value: impl Into<String>) -> Self {
        self.method_description = Some(value.into());
        self
    }

    pub fn method_type(mut self, value: i64) -> Self {
        self.method_type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PayInSessionTokenization`].
    /// This method will fail if any of the following fields are not set:
    /// - [`lifetime`](PayInSessionTokenizationBuilder::lifetime)
    /// - [`customer_mode`](PayInSessionTokenizationBuilder::customer_mode)
    pub fn build(self) -> Result<PayInSessionTokenization, BuildError> {
        Ok(PayInSessionTokenization {
            lifetime: self
                .lifetime
                .ok_or_else(|| BuildError::missing_field("lifetime"))?,
            customer_mode: self
                .customer_mode
                .ok_or_else(|| BuildError::missing_field("customer_mode"))?,
            force_customer_creation: self.force_customer_creation,
            ach_validation: self.ach_validation,
            method_description: self.method_description,
            method_type: self.method_type,
        })
    }
}
