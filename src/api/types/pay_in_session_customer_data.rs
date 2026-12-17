pub use crate::prelude::*;

/// The customer the payment is for. The component doesn't accept customer
/// details from the browser, so pass them here. Required for `pay`, `auth`,
/// `autopay`, and `tokenize` with `customerMode` set to `customer`. Not
/// allowed for `tokenize` with `customerMode` set to `anonymous`. Every
/// field is optional, and an empty object is allowed when you create the
/// session. Include the fields that your paypoint uses to identify
/// customers, such as `customerNumber`. If one is missing, the payment
/// fails when the customer submits it.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PayInSessionCustomerData {
    /// The Payabli identifier of an existing customer.
    #[serde(rename = "customerId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_id: Option<i64>,
    /// The customer's status.
    #[serde(rename = "customerStatus")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_status: Option<i64>,
    /// The customer's first name.
    #[serde(rename = "firstName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    /// The customer's last name.
    #[serde(rename = "lastName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// The customer's company name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company: Option<String>,
    /// Your identifier for the customer.
    #[serde(rename = "customerNumber")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_number: Option<String>,
    /// The first line of the customer's billing address.
    #[serde(rename = "billingAddress1")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_address_1: Option<String>,
    /// The second line of the customer's billing address.
    #[serde(rename = "billingAddress2")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_address_2: Option<String>,
    /// The customer's billing city.
    #[serde(rename = "billingCity")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_city: Option<String>,
    /// The customer's billing state or province.
    #[serde(rename = "billingState")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_state: Option<String>,
    /// The customer's billing ZIP or postal code.
    #[serde(rename = "billingZip")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_zip: Option<String>,
    /// The customer's billing country.
    #[serde(rename = "billingCountry")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_country: Option<String>,
    /// The customer's phone number.
    #[serde(rename = "billingPhone")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_phone: Option<String>,
    /// The customer's email address.
    #[serde(rename = "billingEmail")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_email: Option<String>,
    /// The first line of the customer's shipping address.
    #[serde(rename = "shippingAddress1")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shipping_address_1: Option<String>,
    /// The second line of the customer's shipping address.
    #[serde(rename = "shippingAddress2")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shipping_address_2: Option<String>,
    /// The customer's shipping city.
    #[serde(rename = "shippingCity")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shipping_city: Option<String>,
    /// The customer's shipping state or province.
    #[serde(rename = "shippingState")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shipping_state: Option<String>,
    /// The customer's shipping ZIP or postal code.
    #[serde(rename = "shippingZip")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shipping_zip: Option<String>,
    /// The customer's shipping country.
    #[serde(rename = "shippingCountry")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shipping_country: Option<String>,
    /// Custom key-value data to store with the customer. Up to 100 entries.
    #[serde(rename = "additionalData")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_data: Option<HashMap<String, String>>,
    /// The `customerData` fields Payabli uses to match an existing customer. Up to 20.
    #[serde(rename = "identifierFields")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identifier_fields: Option<Vec<String>>,
}

impl PayInSessionCustomerData {
    pub fn builder() -> PayInSessionCustomerDataBuilder {
        <PayInSessionCustomerDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PayInSessionCustomerDataBuilder {
    customer_id: Option<i64>,
    customer_status: Option<i64>,
    first_name: Option<String>,
    last_name: Option<String>,
    company: Option<String>,
    customer_number: Option<String>,
    billing_address_1: Option<String>,
    billing_address_2: Option<String>,
    billing_city: Option<String>,
    billing_state: Option<String>,
    billing_zip: Option<String>,
    billing_country: Option<String>,
    billing_phone: Option<String>,
    billing_email: Option<String>,
    shipping_address_1: Option<String>,
    shipping_address_2: Option<String>,
    shipping_city: Option<String>,
    shipping_state: Option<String>,
    shipping_zip: Option<String>,
    shipping_country: Option<String>,
    additional_data: Option<HashMap<String, String>>,
    identifier_fields: Option<Vec<String>>,
}

impl PayInSessionCustomerDataBuilder {
    pub fn customer_id(mut self, value: i64) -> Self {
        self.customer_id = Some(value);
        self
    }

    pub fn customer_status(mut self, value: i64) -> Self {
        self.customer_status = Some(value);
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

    pub fn customer_number(mut self, value: impl Into<String>) -> Self {
        self.customer_number = Some(value.into());
        self
    }

    pub fn billing_address_1(mut self, value: impl Into<String>) -> Self {
        self.billing_address_1 = Some(value.into());
        self
    }

    pub fn billing_address_2(mut self, value: impl Into<String>) -> Self {
        self.billing_address_2 = Some(value.into());
        self
    }

    pub fn billing_city(mut self, value: impl Into<String>) -> Self {
        self.billing_city = Some(value.into());
        self
    }

    pub fn billing_state(mut self, value: impl Into<String>) -> Self {
        self.billing_state = Some(value.into());
        self
    }

    pub fn billing_zip(mut self, value: impl Into<String>) -> Self {
        self.billing_zip = Some(value.into());
        self
    }

    pub fn billing_country(mut self, value: impl Into<String>) -> Self {
        self.billing_country = Some(value.into());
        self
    }

    pub fn billing_phone(mut self, value: impl Into<String>) -> Self {
        self.billing_phone = Some(value.into());
        self
    }

    pub fn billing_email(mut self, value: impl Into<String>) -> Self {
        self.billing_email = Some(value.into());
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

    pub fn additional_data(mut self, value: HashMap<String, String>) -> Self {
        self.additional_data = Some(value);
        self
    }

    pub fn identifier_fields(mut self, value: Vec<String>) -> Self {
        self.identifier_fields = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PayInSessionCustomerData`].
    pub fn build(self) -> Result<PayInSessionCustomerData, BuildError> {
        Ok(PayInSessionCustomerData {
            customer_id: self.customer_id,
            customer_status: self.customer_status,
            first_name: self.first_name,
            last_name: self.last_name,
            company: self.company,
            customer_number: self.customer_number,
            billing_address_1: self.billing_address_1,
            billing_address_2: self.billing_address_2,
            billing_city: self.billing_city,
            billing_state: self.billing_state,
            billing_zip: self.billing_zip,
            billing_country: self.billing_country,
            billing_phone: self.billing_phone,
            billing_email: self.billing_email,
            shipping_address_1: self.shipping_address_1,
            shipping_address_2: self.shipping_address_2,
            shipping_city: self.shipping_city,
            shipping_state: self.shipping_state,
            shipping_zip: self.shipping_zip,
            shipping_country: self.shipping_country,
            additional_data: self.additional_data,
            identifier_fields: self.identifier_fields,
        })
    }
}
