pub use crate::prelude::*;

/// An invoice to associate with the payment. Applies to `pay`, `auth`, and
/// `autopay`. Not allowed for `tokenize`. Every field is optional, and an
/// empty object is allowed.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PayInSessionInvoiceData {
    /// The invoice number.
    #[serde(rename = "invoiceNumber")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice_number: Option<String>,
    /// The invoice date.
    #[serde(rename = "invoiceDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice_date: Option<String>,
    /// The date the invoice is due.
    #[serde(rename = "invoiceDueDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice_due_date: Option<String>,
    /// The end date for a recurring invoice.
    #[serde(rename = "invoiceEndDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice_end_date: Option<String>,
    /// The invoice status.
    #[serde(rename = "invoiceStatus")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice_status: Option<i64>,
    /// The invoice type.
    #[serde(rename = "invoiceType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice_type: Option<i64>,
    /// How often a recurring invoice is billed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frequency: Option<String>,
    /// The invoice's payment terms.
    #[serde(rename = "paymentTerms")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_terms: Option<String>,
    /// The invoice's terms and conditions.
    #[serde(rename = "termsConditions")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub terms_conditions: Option<String>,
    /// Notes on the invoice.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// The tax amount.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub tax: Option<f64>,
    /// The discount amount.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub discount: Option<f64>,
    /// The invoice total.
    #[serde(rename = "invoiceAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub invoice_amount: Option<f64>,
    /// The freight amount.
    #[serde(rename = "freightAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub freight_amount: Option<f64>,
    /// The duty amount.
    #[serde(rename = "dutyAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub duty_amount: Option<f64>,
    /// The purchase order number.
    #[serde(rename = "purchaseOrder")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purchase_order: Option<String>,
    /// The first name on the invoice.
    #[serde(rename = "firstName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    /// The last name on the invoice.
    #[serde(rename = "lastName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// The company name on the invoice.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company: Option<String>,
    /// The first line of the shipping address.
    #[serde(rename = "shippingAddress1")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shipping_address_1: Option<String>,
    /// The second line of the shipping address.
    #[serde(rename = "shippingAddress2")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shipping_address_2: Option<String>,
    /// The shipping city.
    #[serde(rename = "shippingCity")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shipping_city: Option<String>,
    /// The shipping state or province.
    #[serde(rename = "shippingState")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shipping_state: Option<String>,
    /// The shipping ZIP or postal code.
    #[serde(rename = "shippingZip")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shipping_zip: Option<String>,
    /// The shipping country.
    #[serde(rename = "shippingCountry")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shipping_country: Option<String>,
    /// The shipping contact's email address.
    #[serde(rename = "shippingEmail")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shipping_email: Option<String>,
    /// The shipping contact's phone number.
    #[serde(rename = "shippingPhone")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shipping_phone: Option<String>,
    /// The ZIP or postal code the order ships from.
    #[serde(rename = "shippingFromZip")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shipping_from_zip: Option<String>,
    /// The commodity code for the invoice.
    #[serde(rename = "summaryCommodityCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary_commodity_code: Option<String>,
    /// The invoice's line items. Up to 200.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<PayInSessionInvoiceItem>>,
    /// Files attached to the invoice. Up to 10.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachments: Option<Vec<PayInSessionInvoiceAttachment>>,
    /// Custom key-value data to store with the invoice. Up to 100 entries.
    #[serde(rename = "additionalData")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_data: Option<HashMap<String, String>>,
}

impl PayInSessionInvoiceData {
    pub fn builder() -> PayInSessionInvoiceDataBuilder {
        <PayInSessionInvoiceDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PayInSessionInvoiceDataBuilder {
    invoice_number: Option<String>,
    invoice_date: Option<String>,
    invoice_due_date: Option<String>,
    invoice_end_date: Option<String>,
    invoice_status: Option<i64>,
    invoice_type: Option<i64>,
    frequency: Option<String>,
    payment_terms: Option<String>,
    terms_conditions: Option<String>,
    notes: Option<String>,
    tax: Option<f64>,
    discount: Option<f64>,
    invoice_amount: Option<f64>,
    freight_amount: Option<f64>,
    duty_amount: Option<f64>,
    purchase_order: Option<String>,
    first_name: Option<String>,
    last_name: Option<String>,
    company: Option<String>,
    shipping_address_1: Option<String>,
    shipping_address_2: Option<String>,
    shipping_city: Option<String>,
    shipping_state: Option<String>,
    shipping_zip: Option<String>,
    shipping_country: Option<String>,
    shipping_email: Option<String>,
    shipping_phone: Option<String>,
    shipping_from_zip: Option<String>,
    summary_commodity_code: Option<String>,
    items: Option<Vec<PayInSessionInvoiceItem>>,
    attachments: Option<Vec<PayInSessionInvoiceAttachment>>,
    additional_data: Option<HashMap<String, String>>,
}

impl PayInSessionInvoiceDataBuilder {
    pub fn invoice_number(mut self, value: impl Into<String>) -> Self {
        self.invoice_number = Some(value.into());
        self
    }

    pub fn invoice_date(mut self, value: impl Into<String>) -> Self {
        self.invoice_date = Some(value.into());
        self
    }

    pub fn invoice_due_date(mut self, value: impl Into<String>) -> Self {
        self.invoice_due_date = Some(value.into());
        self
    }

    pub fn invoice_end_date(mut self, value: impl Into<String>) -> Self {
        self.invoice_end_date = Some(value.into());
        self
    }

    pub fn invoice_status(mut self, value: i64) -> Self {
        self.invoice_status = Some(value);
        self
    }

    pub fn invoice_type(mut self, value: i64) -> Self {
        self.invoice_type = Some(value);
        self
    }

    pub fn frequency(mut self, value: impl Into<String>) -> Self {
        self.frequency = Some(value.into());
        self
    }

    pub fn payment_terms(mut self, value: impl Into<String>) -> Self {
        self.payment_terms = Some(value.into());
        self
    }

    pub fn terms_conditions(mut self, value: impl Into<String>) -> Self {
        self.terms_conditions = Some(value.into());
        self
    }

    pub fn notes(mut self, value: impl Into<String>) -> Self {
        self.notes = Some(value.into());
        self
    }

    pub fn tax(mut self, value: f64) -> Self {
        self.tax = Some(value);
        self
    }

    pub fn discount(mut self, value: f64) -> Self {
        self.discount = Some(value);
        self
    }

    pub fn invoice_amount(mut self, value: f64) -> Self {
        self.invoice_amount = Some(value);
        self
    }

    pub fn freight_amount(mut self, value: f64) -> Self {
        self.freight_amount = Some(value);
        self
    }

    pub fn duty_amount(mut self, value: f64) -> Self {
        self.duty_amount = Some(value);
        self
    }

    pub fn purchase_order(mut self, value: impl Into<String>) -> Self {
        self.purchase_order = Some(value.into());
        self
    }

    pub fn first_name(mut self, value: impl Into<String>) -> Self {
        self.first_name = Some(value.into());
        self
    }

    pub fn last_name(mut self, value: impl Into<String>) -> Self {
        self.last_name = Some(value.into());
        self
    }

    pub fn company(mut self, value: impl Into<String>) -> Self {
        self.company = Some(value.into());
        self
    }

    pub fn shipping_address_1(mut self, value: impl Into<String>) -> Self {
        self.shipping_address_1 = Some(value.into());
        self
    }

    pub fn shipping_address_2(mut self, value: impl Into<String>) -> Self {
        self.shipping_address_2 = Some(value.into());
        self
    }

    pub fn shipping_city(mut self, value: impl Into<String>) -> Self {
        self.shipping_city = Some(value.into());
        self
    }

    pub fn shipping_state(mut self, value: impl Into<String>) -> Self {
        self.shipping_state = Some(value.into());
        self
    }

    pub fn shipping_zip(mut self, value: impl Into<String>) -> Self {
        self.shipping_zip = Some(value.into());
        self
    }

    pub fn shipping_country(mut self, value: impl Into<String>) -> Self {
        self.shipping_country = Some(value.into());
        self
    }

    pub fn shipping_email(mut self, value: impl Into<String>) -> Self {
        self.shipping_email = Some(value.into());
        self
    }

    pub fn shipping_phone(mut self, value: impl Into<String>) -> Self {
        self.shipping_phone = Some(value.into());
        self
    }

    pub fn shipping_from_zip(mut self, value: impl Into<String>) -> Self {
        self.shipping_from_zip = Some(value.into());
        self
    }

    pub fn summary_commodity_code(mut self, value: impl Into<String>) -> Self {
        self.summary_commodity_code = Some(value.into());
        self
    }

    pub fn items(mut self, value: Vec<PayInSessionInvoiceItem>) -> Self {
        self.items = Some(value);
        self
    }

    pub fn attachments(mut self, value: Vec<PayInSessionInvoiceAttachment>) -> Self {
        self.attachments = Some(value);
        self
    }

    pub fn additional_data(mut self, value: HashMap<String, String>) -> Self {
        self.additional_data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PayInSessionInvoiceData`].
    pub fn build(self) -> Result<PayInSessionInvoiceData, BuildError> {
        Ok(PayInSessionInvoiceData {
            invoice_number: self.invoice_number,
            invoice_date: self.invoice_date,
            invoice_due_date: self.invoice_due_date,
            invoice_end_date: self.invoice_end_date,
            invoice_status: self.invoice_status,
            invoice_type: self.invoice_type,
            frequency: self.frequency,
            payment_terms: self.payment_terms,
            terms_conditions: self.terms_conditions,
            notes: self.notes,
            tax: self.tax,
            discount: self.discount,
            invoice_amount: self.invoice_amount,
            freight_amount: self.freight_amount,
            duty_amount: self.duty_amount,
            purchase_order: self.purchase_order,
            first_name: self.first_name,
            last_name: self.last_name,
            company: self.company,
            shipping_address_1: self.shipping_address_1,
            shipping_address_2: self.shipping_address_2,
            shipping_city: self.shipping_city,
            shipping_state: self.shipping_state,
            shipping_zip: self.shipping_zip,
            shipping_country: self.shipping_country,
            shipping_email: self.shipping_email,
            shipping_phone: self.shipping_phone,
            shipping_from_zip: self.shipping_from_zip,
            summary_commodity_code: self.summary_commodity_code,
            items: self.items,
            attachments: self.attachments,
            additional_data: self.additional_data,
        })
    }
}
