pub use crate::prelude::*;

/// Request for AddPayLinkFromBills (body + query parameters)
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AddPayLinkFromBillsRequest {
    /// The entity's entrypoint identifier. [Learn more](/developers/api-reference/api-overview#entrypoint-vs-entry)
    #[serde(rename = "entryPoint")]
    #[serde(skip)]
    #[serde(default)]
    pub entry_point: Entry,
    /// The Payabli IDs of the bills to pay, from 2 to 50. Repeat the
    /// parameter for each bill, for example `?billIds=54323&billIds=54324`.
    /// Duplicate IDs are removed before the bills are counted.
    #[serde(rename = "billIds")]
    #[serde(skip)]
    #[serde(default)]
    pub bill_ids: Vec<Option<i64>>,
    /// List of recipient email addresses. When there is more than one, separate them by a semicolon (;).
    #[serde(rename = "mail2")]
    #[serde(skip)]
    pub mail_2: Option<String>,
    /// Indicates whether customer can modify the payment amount. A value of `true` means the amount isn't modifiable, a value `false` means the payor can modify the amount to pay.
    #[serde(rename = "amountFixed")]
    #[serde(skip)]
    pub amount_fixed: Option<bool>,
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

impl AddPayLinkFromBillsRequest {
    pub fn builder() -> AddPayLinkFromBillsRequestBuilder {
        <AddPayLinkFromBillsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AddPayLinkFromBillsRequestBuilder {
    entry_point: Option<Entry>,
    bill_ids: Option<Vec<Option<i64>>>,
    mail_2: Option<String>,
    amount_fixed: Option<bool>,
    expiration_date: Option<String>,
    body: Option<PaymentPageRequestBodyOut>,
}

impl AddPayLinkFromBillsRequestBuilder {
    pub fn entry_point(mut self, value: Entry) -> Self {
        self.entry_point = Some(value);
        self
    }

    pub fn bill_ids(mut self, value: Vec<Option<i64>>) -> Self {
        self.bill_ids = Some(value);
        self
    }

    pub fn mail_2(mut self, value: impl Into<String>) -> Self {
        self.mail_2 = Some(value.into());
        self
    }

    pub fn amount_fixed(mut self, value: bool) -> Self {
        self.amount_fixed = Some(value);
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

    /// Consumes the builder and constructs a [`AddPayLinkFromBillsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`entry_point`](AddPayLinkFromBillsRequestBuilder::entry_point)
    /// - [`bill_ids`](AddPayLinkFromBillsRequestBuilder::bill_ids)
    /// - [`body`](AddPayLinkFromBillsRequestBuilder::body)
    pub fn build(self) -> Result<AddPayLinkFromBillsRequest, BuildError> {
        Ok(AddPayLinkFromBillsRequest {
            entry_point: self
                .entry_point
                .ok_or_else(|| BuildError::missing_field("entry_point"))?,
            bill_ids: self
                .bill_ids
                .ok_or_else(|| BuildError::missing_field("bill_ids"))?,
            mail_2: self.mail_2,
            amount_fixed: self.amount_fixed,
            expiration_date: self.expiration_date,
            body: self.body.ok_or_else(|| BuildError::missing_field("body"))?,
        })
    }
}
