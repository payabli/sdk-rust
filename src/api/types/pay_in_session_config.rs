pub use crate::prelude::*;

/// Server-side configuration for a Pay In component: what it does, which
/// payment methods it accepts, and what it already knows about the payment
/// and the customer. The component rejects fields that aren't listed here.
///
/// Which fields apply depends on `operation`:
///
/// - `pay` and `auth` require `paymentDetails` and `customerData`.
/// - `tokenize` requires `tokenization`, and doesn't allow `paymentDetails`,
/// `invoiceData`, `forceCustomerCreation`, or `saveIfSuccess`.
/// - `autopay` requires `paymentDetails`, `customerData`, and `autopay`, and
/// doesn't allow `fields`, `ach`, `defaults.achAccountType`, or
/// `saveIfSuccess`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PayInSessionConfig {
    /// The action the component performs with the payment method it
    /// collects. Defaults to `pay`.
    ///
    /// - `pay` runs a sale.
    /// - `auth` authorizes a payment without capturing it.
    /// - `tokenize` saves the payment method without running a transaction.
    /// - `autopay` creates a recurring payment (subscription) with a wallet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operation: Option<PayInSessionConfigOperation>,
    /// A key that keeps the component from submitting the same operation
    /// twice. Use 1 to 64 letters, digits, hyphens, underscores, periods, or
    /// colons. If you leave it out, Payabli generates one for the session.
    #[serde(rename = "idempotencyKey")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idempotency_key: Option<String>,
    /// The payment methods the component offers. If you leave this empty,
    /// the component offers every method the paypoint supports for the
    /// operation.
    ///
    /// Each operation supports these methods:
    ///
    /// - `pay`: `card`, `ach`, `check`, `applepay`, `googlepay`
    /// - `auth`: `card`, `applepay`, `googlepay`
    /// - `tokenize`: `card`, `ach`, `applepay`, `googlepay`
    /// - `autopay`: `applepay`, `googlepay`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub methods: Option<Vec<PayInSessionConfigMethodsItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<PayInSessionFields>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub defaults: Option<PayInSessionDefaults>,
    #[serde(rename = "paymentDetails")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_details: Option<PayInSessionPaymentDetails>,
    /// The card networks the component accepts. If you leave this empty, the
    /// component accepts every card network the paypoint supports. Apple Pay
    /// and Google Pay use these values to build their payment request.
    #[serde(rename = "acceptedCardBrands")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accepted_card_brands: Option<Vec<PayInSessionConfigAcceptedCardBrandsItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tokenization: Option<PayInSessionTokenization>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ach: Option<PayInSessionAch>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub autopay: Option<PayInSessionAutopay>,
    /// When `true`, creates a customer record from `customerData` if no
    /// matching customer exists. Defaults to `false`. Applies to `pay`,
    /// `auth`, and `autopay`. For `tokenize`, use
    /// `tokenization.forceCustomerCreation`.
    #[serde(rename = "forceCustomerCreation")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub force_customer_creation: Option<bool>,
    #[serde(rename = "customerData")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_data: Option<PayInSessionCustomerData>,
    #[serde(rename = "invoiceData")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice_data: Option<PayInSessionInvoiceData>,
    /// When `true`, saves the payment method after a successful `pay` or
    /// `auth` operation. Defaults to `false`. Not available for `tokenize`
    /// or `autopay`, or for checks.
    #[serde(rename = "saveIfSuccess")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub save_if_success: Option<bool>,
}

impl PayInSessionConfig {
    pub fn builder() -> PayInSessionConfigBuilder {
        <PayInSessionConfigBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PayInSessionConfigBuilder {
    operation: Option<PayInSessionConfigOperation>,
    idempotency_key: Option<String>,
    methods: Option<Vec<PayInSessionConfigMethodsItem>>,
    fields: Option<PayInSessionFields>,
    defaults: Option<PayInSessionDefaults>,
    payment_details: Option<PayInSessionPaymentDetails>,
    accepted_card_brands: Option<Vec<PayInSessionConfigAcceptedCardBrandsItem>>,
    tokenization: Option<PayInSessionTokenization>,
    ach: Option<PayInSessionAch>,
    autopay: Option<PayInSessionAutopay>,
    force_customer_creation: Option<bool>,
    customer_data: Option<PayInSessionCustomerData>,
    invoice_data: Option<PayInSessionInvoiceData>,
    save_if_success: Option<bool>,
}

impl PayInSessionConfigBuilder {
    pub fn operation(mut self, value: PayInSessionConfigOperation) -> Self {
        self.operation = Some(value);
        self
    }

    pub fn idempotency_key(mut self, value: impl Into<String>) -> Self {
        self.idempotency_key = Some(value.into());
        self
    }

    pub fn methods(mut self, value: Vec<PayInSessionConfigMethodsItem>) -> Self {
        self.methods = Some(value);
        self
    }

    pub fn fields(mut self, value: PayInSessionFields) -> Self {
        self.fields = Some(value);
        self
    }

    pub fn defaults(mut self, value: PayInSessionDefaults) -> Self {
        self.defaults = Some(value);
        self
    }

    pub fn payment_details(mut self, value: PayInSessionPaymentDetails) -> Self {
        self.payment_details = Some(value);
        self
    }

    pub fn accepted_card_brands(
        mut self,
        value: Vec<PayInSessionConfigAcceptedCardBrandsItem>,
    ) -> Self {
        self.accepted_card_brands = Some(value);
        self
    }

    pub fn tokenization(mut self, value: PayInSessionTokenization) -> Self {
        self.tokenization = Some(value);
        self
    }

    pub fn ach(mut self, value: PayInSessionAch) -> Self {
        self.ach = Some(value);
        self
    }

    pub fn autopay(mut self, value: PayInSessionAutopay) -> Self {
        self.autopay = Some(value);
        self
    }

    pub fn force_customer_creation(mut self, value: bool) -> Self {
        self.force_customer_creation = Some(value);
        self
    }

    pub fn customer_data(mut self, value: PayInSessionCustomerData) -> Self {
        self.customer_data = Some(value);
        self
    }

    pub fn invoice_data(mut self, value: PayInSessionInvoiceData) -> Self {
        self.invoice_data = Some(value);
        self
    }

    pub fn save_if_success(mut self, value: bool) -> Self {
        self.save_if_success = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PayInSessionConfig`].
    pub fn build(self) -> Result<PayInSessionConfig, BuildError> {
        Ok(PayInSessionConfig {
            operation: self.operation,
            idempotency_key: self.idempotency_key,
            methods: self.methods,
            fields: self.fields,
            defaults: self.defaults,
            payment_details: self.payment_details,
            accepted_card_brands: self.accepted_card_brands,
            tokenization: self.tokenization,
            ach: self.ach,
            autopay: self.autopay,
            force_customer_creation: self.force_customer_creation,
            customer_data: self.customer_data,
            invoice_data: self.invoice_data,
            save_if_success: self.save_if_success,
        })
    }
}
