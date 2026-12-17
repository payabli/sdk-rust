pub use crate::prelude::*;

/// Request for AddPayLinkFromBill (body + query parameters)
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AddPayLinkFromBillRequest {
    /// Indicates whether customer can modify the payment amount. A value of `true` means the amount isn't modifiable, a value `false` means the payor can modify the amount to pay.
    #[serde(rename = "amountFixed")]
    #[serde(skip)]
    pub amount_fixed: Option<bool>,
    /// List of recipient email addresses. When there is more than one, separate them by a semicolon (;).
    #[serde(rename = "mail2")]
    #[serde(skip)]
    pub mail_2: Option<String>,
    /// The date the payment link expires, in `YYYY-MM-DD` format. It must be
    /// after today (UTC), or the request fails with `Expiration date must be
    /// in the future.` The link expires at the start of that day, so a vendor can
    /// use it through the day before. To keep a link open through a given
    /// day, set `expirationDate` to the day after.
    ///
    /// If you leave it out and Payabli emails the link, Payabli sets the
    /// link to expire 30 days after the send. If
    /// you leave it out and Payabli never emails the link, the link doesn't
    /// expire.
    #[serde(rename = "expirationDate")]
    #[serde(skip)]
    pub expiration_date: Option<String>,
    #[serde(default)]
    pub body: PaymentPageRequestBodyOut,
}

impl AddPayLinkFromBillRequest {
    pub fn builder() -> AddPayLinkFromBillRequestBuilder {
        <AddPayLinkFromBillRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AddPayLinkFromBillRequestBuilder {
    amount_fixed: Option<bool>,
    mail_2: Option<String>,
    expiration_date: Option<String>,
    body: Option<PaymentPageRequestBodyOut>,
}

impl AddPayLinkFromBillRequestBuilder {
    pub fn amount_fixed(mut self, value: bool) -> Self {
        self.amount_fixed = Some(value);
        self
    }

    pub fn mail_2(mut self, value: impl Into<String>) -> Self {
        self.mail_2 = Some(value.into());
        self
    }

    pub fn expiration_date(mut self, value: impl Into<String>) -> Self {
        self.expiration_date = Some(value.into());
        self
    }

    pub fn body(mut self, value: PaymentPageRequestBodyOut) -> Self {
        self.body = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AddPayLinkFromBillRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`body`](AddPayLinkFromBillRequestBuilder::body)
    pub fn build(self) -> Result<AddPayLinkFromBillRequest, BuildError> {
        Ok(AddPayLinkFromBillRequest {
            amount_fixed: self.amount_fixed,
            mail_2: self.mail_2,
            expiration_date: self.expiration_date,
            body: self.body.ok_or_else(|| BuildError::missing_field("body"))?,
        })
    }
}
