pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SubmitDeviceOrderRequest {
    /// The ID of the organization the devices are for. Required for an
    /// organization-level order. When you send `entryName`, you can omit it,
    /// and Payabli uses the paypoint's parent organization.
    #[serde(rename = "organizationId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_id: Option<i64>,
    /// The entry name of the paypoint the devices are for. Omit it for an
    /// organization-level order. Payabli matches the entry name without regard
    /// to letter case or leading and trailing spaces. The request returns `400`
    /// with the message `Recipient not found.` when the entry name doesn't
    /// exist or belongs to someone else, matches more than one paypoint, isn't
    /// in the organization you sent in `organizationId`, or is longer than 255
    /// characters.
    #[serde(rename = "entryName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry_name: Option<String>,
    /// The devices and quantities to order. Each device can appear only once,
    /// so use `quantity` to order more than one unit. An order can include up
    /// to 100 units in total.
    #[serde(default)]
    pub lines: Vec<DeviceOrderLine>,
    /// The billing address for the order.
    #[serde(rename = "billTo")]
    #[serde(default)]
    pub bill_to: DeviceOrderAddress,
    /// The address to ship the devices to.
    #[serde(rename = "shipTo")]
    #[serde(default)]
    pub ship_to: DeviceOrderAddress,
    /// The name of the contact person for the order.
    #[serde(rename = "contactName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_name: Option<String>,
    /// The contact email for the order. Payabli sends the order
    /// confirmation and the payment receipt to this address.
    #[serde(rename = "contactEmail")]
    #[serde(default)]
    pub contact_email: String,
    /// The contact phone number for the order. When you send a value, it
    /// must contain 7 to 15 digits, optionally starting with `+`. Spaces,
    /// parentheses, periods, and hyphens are ignored.
    #[serde(rename = "contactPhone")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_phone: Option<String>,
    #[serde(rename = "paymentOption")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_option: Option<DeviceOrderPaymentOption>,
    /// Confirms that the person placing the order accepted the terms at the
    /// catalog's `termsUrl`. Must be `true`. Show the terms to that person and
    /// send `true` only after they accept. Payabli records who placed the
    /// order and when.
    #[serde(rename = "termsAccepted")]
    #[serde(default)]
    pub terms_accepted: bool,
    /// Set to `true` when you pay for the order with
    /// `POST /DeviceOrder/{orderNumber}/pay` right after you place it. Payabli
    /// then sends the order confirmation email after the payment is approved,
    /// instead of when you place the order. When it's `false` or omitted,
    /// Payabli sends the confirmation email when you place the order.
    ///
    /// If you set this to `true` and the order is paid some other way,
    /// Payabli sends only the payment receipt and no confirmation email.
    #[serde(rename = "payInline")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pay_inline: Option<bool>,
}

impl SubmitDeviceOrderRequest {
    pub fn builder() -> SubmitDeviceOrderRequestBuilder {
        <SubmitDeviceOrderRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubmitDeviceOrderRequestBuilder {
    organization_id: Option<i64>,
    entry_name: Option<String>,
    lines: Option<Vec<DeviceOrderLine>>,
    bill_to: Option<DeviceOrderAddress>,
    ship_to: Option<DeviceOrderAddress>,
    contact_name: Option<String>,
    contact_email: Option<String>,
    contact_phone: Option<String>,
    payment_option: Option<DeviceOrderPaymentOption>,
    terms_accepted: Option<bool>,
    pay_inline: Option<bool>,
}

impl SubmitDeviceOrderRequestBuilder {
    pub fn organization_id(mut self, value: i64) -> Self {
        self.organization_id = Some(value);
        self
    }

    pub fn entry_name(mut self, value: impl Into<String>) -> Self {
        self.entry_name = Some(value.into());
        self
    }

    pub fn lines(mut self, value: Vec<DeviceOrderLine>) -> Self {
        self.lines = Some(value);
        self
    }

    pub fn bill_to(mut self, value: DeviceOrderAddress) -> Self {
        self.bill_to = Some(value);
        self
    }

    pub fn ship_to(mut self, value: DeviceOrderAddress) -> Self {
        self.ship_to = Some(value);
        self
    }

    pub fn contact_name(mut self, value: impl Into<String>) -> Self {
        self.contact_name = Some(value.into());
        self
    }

    pub fn contact_email(mut self, value: impl Into<String>) -> Self {
        self.contact_email = Some(value.into());
        self
    }

    pub fn contact_phone(mut self, value: impl Into<String>) -> Self {
        self.contact_phone = Some(value.into());
        self
    }

    pub fn payment_option(mut self, value: DeviceOrderPaymentOption) -> Self {
        self.payment_option = Some(value);
        self
    }

    pub fn terms_accepted(mut self, value: bool) -> Self {
        self.terms_accepted = Some(value);
        self
    }

    pub fn pay_inline(mut self, value: bool) -> Self {
        self.pay_inline = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SubmitDeviceOrderRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`lines`](SubmitDeviceOrderRequestBuilder::lines)
    /// - [`bill_to`](SubmitDeviceOrderRequestBuilder::bill_to)
    /// - [`ship_to`](SubmitDeviceOrderRequestBuilder::ship_to)
    /// - [`contact_email`](SubmitDeviceOrderRequestBuilder::contact_email)
    /// - [`terms_accepted`](SubmitDeviceOrderRequestBuilder::terms_accepted)
    pub fn build(self) -> Result<SubmitDeviceOrderRequest, BuildError> {
        Ok(SubmitDeviceOrderRequest {
            organization_id: self.organization_id,
            entry_name: self.entry_name,
            lines: self
                .lines
                .ok_or_else(|| BuildError::missing_field("lines"))?,
            bill_to: self
                .bill_to
                .ok_or_else(|| BuildError::missing_field("bill_to"))?,
            ship_to: self
                .ship_to
                .ok_or_else(|| BuildError::missing_field("ship_to"))?,
            contact_name: self.contact_name,
            contact_email: self
                .contact_email
                .ok_or_else(|| BuildError::missing_field("contact_email"))?,
            contact_phone: self.contact_phone,
            payment_option: self.payment_option,
            terms_accepted: self
                .terms_accepted
                .ok_or_else(|| BuildError::missing_field("terms_accepted"))?,
            pay_inline: self.pay_inline,
        })
    }
}
