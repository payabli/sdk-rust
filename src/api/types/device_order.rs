pub use crate::prelude::*;

/// A device order.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DeviceOrder {
    /// The order's internal ID.
    #[serde(default)]
    pub id: i64,
    /// The order number. Use it in the path of the other device order
    /// endpoints.
    #[serde(rename = "orderNumber")]
    #[serde(default)]
    pub order_number: String,
    pub status: DeviceOrderStatus,
    /// When the order was placed, in UTC.
    #[serde(rename = "createdAt")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::utc")]
    pub created_at: DateTime<Utc>,
    /// Who placed the order.
    #[serde(rename = "createdBy")]
    #[serde(default)]
    pub created_by: String,
    /// When the order was last updated, in UTC.
    #[serde(rename = "updatedAt")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::utc")]
    pub updated_at: DateTime<Utc>,
    /// Who last updated the order.
    #[serde(rename = "updatedBy")]
    #[serde(default)]
    pub updated_by: String,
    /// The ID of the organization the order is for.
    #[serde(rename = "organizationId")]
    #[serde(default)]
    pub organization_id: i64,
    /// The name of the organization the order is for.
    #[serde(rename = "organizationName")]
    #[serde(default)]
    pub organization_name: String,
    /// The ID of the paypoint the devices are for. `null` for an organization-level order.
    #[serde(rename = "paypointId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paypoint_id: Option<i64>,
    /// The name of the paypoint the devices are for. `null` for an organization-level order.
    #[serde(rename = "paypointName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paypoint_name: Option<String>,
    /// The entry name of the paypoint the devices are for. `null` for an organization-level order.
    #[serde(rename = "entryName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry_name: Option<String>,
    /// The total price of the devices, before shipping.
    #[serde(rename = "deviceSubtotal")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub device_subtotal: f64,
    /// The total shipping cost.
    #[serde(rename = "shippingTotal")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub shipping_total: f64,
    /// The order total, including shipping.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub total: f64,
    /// The currency of the order's amounts, for example `USD`.
    #[serde(default)]
    pub currency: String,
    /// The billing address for the order.
    #[serde(rename = "billTo")]
    #[serde(default)]
    pub bill_to: DeviceOrderAddressDetail,
    /// The address the devices ship to.
    #[serde(rename = "shipTo")]
    #[serde(default)]
    pub ship_to: DeviceOrderAddressDetail,
    /// The name of the contact person for the order.
    #[serde(rename = "contactName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_name: Option<String>,
    /// The contact email for the order.
    #[serde(rename = "contactEmail")]
    #[serde(default)]
    pub contact_email: String,
    /// The contact phone number for the order.
    #[serde(rename = "contactPhone")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_phone: Option<String>,
    pub payment: DeviceOrderPayment,
    #[serde(default)]
    pub shipment: DeviceOrderShipment,
    /// The devices on the order.
    #[serde(default)]
    pub lines: Vec<DeviceOrderLineDetail>,
    /// The order's events, oldest first.
    #[serde(default)]
    pub history: Vec<DeviceOrderHistoryEvent>,
    /// The statuses you can move the order to from its current status. Use it
    /// to decide what to show your users, instead of building the order
    /// lifecycle into your code.
    #[serde(rename = "allowedNextStates")]
    #[serde(default)]
    pub allowed_next_states: Vec<DeviceOrderStatus>,
    /// When the person placing the order accepted the terms, in UTC.
    #[serde(rename = "termsAcceptedAt")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::utc")]
    pub terms_accepted_at: DateTime<Utc>,
}

impl DeviceOrder {
    pub fn builder() -> DeviceOrderBuilder {
        <DeviceOrderBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeviceOrderBuilder {
    id: Option<i64>,
    order_number: Option<String>,
    status: Option<DeviceOrderStatus>,
    created_at: Option<DateTime<Utc>>,
    created_by: Option<String>,
    updated_at: Option<DateTime<Utc>>,
    updated_by: Option<String>,
    organization_id: Option<i64>,
    organization_name: Option<String>,
    paypoint_id: Option<i64>,
    paypoint_name: Option<String>,
    entry_name: Option<String>,
    device_subtotal: Option<f64>,
    shipping_total: Option<f64>,
    total: Option<f64>,
    currency: Option<String>,
    bill_to: Option<DeviceOrderAddressDetail>,
    ship_to: Option<DeviceOrderAddressDetail>,
    contact_name: Option<String>,
    contact_email: Option<String>,
    contact_phone: Option<String>,
    payment: Option<DeviceOrderPayment>,
    shipment: Option<DeviceOrderShipment>,
    lines: Option<Vec<DeviceOrderLineDetail>>,
    history: Option<Vec<DeviceOrderHistoryEvent>>,
    allowed_next_states: Option<Vec<DeviceOrderStatus>>,
    terms_accepted_at: Option<DateTime<Utc>>,
}

impl DeviceOrderBuilder {
    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn order_number(mut self, value: impl Into<String>) -> Self {
        self.order_number = Some(value.into());
        self
    }

    pub fn status(mut self, value: DeviceOrderStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn created_at(mut self, value: DateTime<Utc>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn created_by(mut self, value: impl Into<String>) -> Self {
        self.created_by = Some(value.into());
        self
    }

    pub fn updated_at(mut self, value: DateTime<Utc>) -> Self {
        self.updated_at = Some(value);
        self
    }

    pub fn updated_by(mut self, value: impl Into<String>) -> Self {
        self.updated_by = Some(value.into());
        self
    }

    pub fn organization_id(mut self, value: i64) -> Self {
        self.organization_id = Some(value);
        self
    }

    pub fn organization_name(mut self, value: impl Into<String>) -> Self {
        self.organization_name = Some(value.into());
        self
    }

    pub fn paypoint_id(mut self, value: i64) -> Self {
        self.paypoint_id = Some(value);
        self
    }

    pub fn paypoint_name(mut self, value: impl Into<String>) -> Self {
        self.paypoint_name = Some(value.into());
        self
    }

    pub fn entry_name(mut self, value: impl Into<String>) -> Self {
        self.entry_name = Some(value.into());
        self
    }

    pub fn device_subtotal(mut self, value: f64) -> Self {
        self.device_subtotal = Some(value);
        self
    }

    pub fn shipping_total(mut self, value: f64) -> Self {
        self.shipping_total = Some(value);
        self
    }

    pub fn total(mut self, value: f64) -> Self {
        self.total = Some(value);
        self
    }

    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    pub fn bill_to(mut self, value: DeviceOrderAddressDetail) -> Self {
        self.bill_to = Some(value);
        self
    }

    pub fn ship_to(mut self, value: DeviceOrderAddressDetail) -> Self {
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

    pub fn payment(mut self, value: DeviceOrderPayment) -> Self {
        self.payment = Some(value);
        self
    }

    pub fn shipment(mut self, value: DeviceOrderShipment) -> Self {
        self.shipment = Some(value);
        self
    }

    pub fn lines(mut self, value: Vec<DeviceOrderLineDetail>) -> Self {
        self.lines = Some(value);
        self
    }

    pub fn history(mut self, value: Vec<DeviceOrderHistoryEvent>) -> Self {
        self.history = Some(value);
        self
    }

    pub fn allowed_next_states(mut self, value: Vec<DeviceOrderStatus>) -> Self {
        self.allowed_next_states = Some(value);
        self
    }

    pub fn terms_accepted_at(mut self, value: DateTime<Utc>) -> Self {
        self.terms_accepted_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DeviceOrder`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](DeviceOrderBuilder::id)
    /// - [`order_number`](DeviceOrderBuilder::order_number)
    /// - [`status`](DeviceOrderBuilder::status)
    /// - [`created_at`](DeviceOrderBuilder::created_at)
    /// - [`created_by`](DeviceOrderBuilder::created_by)
    /// - [`updated_at`](DeviceOrderBuilder::updated_at)
    /// - [`updated_by`](DeviceOrderBuilder::updated_by)
    /// - [`organization_id`](DeviceOrderBuilder::organization_id)
    /// - [`organization_name`](DeviceOrderBuilder::organization_name)
    /// - [`device_subtotal`](DeviceOrderBuilder::device_subtotal)
    /// - [`shipping_total`](DeviceOrderBuilder::shipping_total)
    /// - [`total`](DeviceOrderBuilder::total)
    /// - [`currency`](DeviceOrderBuilder::currency)
    /// - [`bill_to`](DeviceOrderBuilder::bill_to)
    /// - [`ship_to`](DeviceOrderBuilder::ship_to)
    /// - [`contact_email`](DeviceOrderBuilder::contact_email)
    /// - [`payment`](DeviceOrderBuilder::payment)
    /// - [`shipment`](DeviceOrderBuilder::shipment)
    /// - [`lines`](DeviceOrderBuilder::lines)
    /// - [`history`](DeviceOrderBuilder::history)
    /// - [`allowed_next_states`](DeviceOrderBuilder::allowed_next_states)
    /// - [`terms_accepted_at`](DeviceOrderBuilder::terms_accepted_at)
    pub fn build(self) -> Result<DeviceOrder, BuildError> {
        Ok(DeviceOrder {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            order_number: self
                .order_number
                .ok_or_else(|| BuildError::missing_field("order_number"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            created_by: self
                .created_by
                .ok_or_else(|| BuildError::missing_field("created_by"))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| BuildError::missing_field("updated_at"))?,
            updated_by: self
                .updated_by
                .ok_or_else(|| BuildError::missing_field("updated_by"))?,
            organization_id: self
                .organization_id
                .ok_or_else(|| BuildError::missing_field("organization_id"))?,
            organization_name: self
                .organization_name
                .ok_or_else(|| BuildError::missing_field("organization_name"))?,
            paypoint_id: self.paypoint_id,
            paypoint_name: self.paypoint_name,
            entry_name: self.entry_name,
            device_subtotal: self
                .device_subtotal
                .ok_or_else(|| BuildError::missing_field("device_subtotal"))?,
            shipping_total: self
                .shipping_total
                .ok_or_else(|| BuildError::missing_field("shipping_total"))?,
            total: self
                .total
                .ok_or_else(|| BuildError::missing_field("total"))?,
            currency: self
                .currency
                .ok_or_else(|| BuildError::missing_field("currency"))?,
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
            payment: self
                .payment
                .ok_or_else(|| BuildError::missing_field("payment"))?,
            shipment: self
                .shipment
                .ok_or_else(|| BuildError::missing_field("shipment"))?,
            lines: self
                .lines
                .ok_or_else(|| BuildError::missing_field("lines"))?,
            history: self
                .history
                .ok_or_else(|| BuildError::missing_field("history"))?,
            allowed_next_states: self
                .allowed_next_states
                .ok_or_else(|| BuildError::missing_field("allowed_next_states"))?,
            terms_accepted_at: self
                .terms_accepted_at
                .ok_or_else(|| BuildError::missing_field("terms_accepted_at"))?,
        })
    }
}
