pub use crate::prelude::*;

/// One device order in a list.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DeviceOrderQueryRecord {
    /// The order's internal ID.
    #[serde(default)]
    pub id: i64,
    /// The order number.
    #[serde(rename = "orderNumber")]
    #[serde(default)]
    pub order_number: String,
    pub status: DeviceOrderStatus,
    /// When the order was placed, in UTC.
    #[serde(rename = "orderDate")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::utc")]
    pub order_date: DateTime<Utc>,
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
    /// The total number of units on the order.
    #[serde(default)]
    pub units: i64,
    /// A summary of the devices on the order, for example `1 × Ingenico DX6000`.
    #[serde(rename = "deviceSummary")]
    #[serde(default)]
    pub device_summary: String,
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
    /// The currency of the order's amounts.
    #[serde(default)]
    pub currency: String,
    #[serde(rename = "paymentOption")]
    pub payment_option: DeviceOrderPaymentOption,
    #[serde(rename = "paymentStatus")]
    pub payment_status: DeviceOrderPaymentStatus,
    /// When the order was paid, in UTC.
    #[serde(rename = "paidAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::utc::option")]
    pub paid_at: Option<DateTime<Utc>>,
    /// The number of the invoice Payabli created for the order.
    #[serde(rename = "invoiceNumber")]
    #[serde(default)]
    pub invoice_number: String,
    /// The billing address, as one line of text.
    #[serde(rename = "billTo")]
    #[serde(default)]
    pub bill_to: String,
    /// The shipping address, as one line of text.
    #[serde(rename = "shipTo")]
    #[serde(default)]
    pub ship_to: String,
    /// The shipping carrier.
    #[serde(rename = "trackingCarrier")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tracking_carrier: Option<String>,
    /// The carrier's tracking number.
    #[serde(rename = "trackingNumber")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tracking_number: Option<String>,
    /// When Payabli expects to ship the order, in UTC.
    #[serde(rename = "expectedShipAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::utc::option")]
    pub expected_ship_at: Option<DateTime<Utc>>,
    /// When Payabli shipped the order, in UTC.
    #[serde(rename = "dispatchedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::utc::option")]
    pub dispatched_at: Option<DateTime<Utc>>,
    /// When the order was delivered, in UTC.
    #[serde(rename = "deliveredAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::utc::option")]
    pub delivered_at: Option<DateTime<Utc>>,
    /// Who placed the order.
    #[serde(rename = "createdBy")]
    #[serde(default)]
    pub created_by: String,
    /// Who last updated the order.
    #[serde(rename = "updatedBy")]
    #[serde(default)]
    pub updated_by: String,
    /// When the order was last updated, in UTC.
    #[serde(rename = "updatedAt")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::utc")]
    pub updated_at: DateTime<Utc>,
}

impl DeviceOrderQueryRecord {
    pub fn builder() -> DeviceOrderQueryRecordBuilder {
        <DeviceOrderQueryRecordBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeviceOrderQueryRecordBuilder {
    id: Option<i64>,
    order_number: Option<String>,
    status: Option<DeviceOrderStatus>,
    order_date: Option<DateTime<Utc>>,
    organization_id: Option<i64>,
    organization_name: Option<String>,
    paypoint_id: Option<i64>,
    paypoint_name: Option<String>,
    entry_name: Option<String>,
    units: Option<i64>,
    device_summary: Option<String>,
    device_subtotal: Option<f64>,
    shipping_total: Option<f64>,
    total: Option<f64>,
    currency: Option<String>,
    payment_option: Option<DeviceOrderPaymentOption>,
    payment_status: Option<DeviceOrderPaymentStatus>,
    paid_at: Option<DateTime<Utc>>,
    invoice_number: Option<String>,
    bill_to: Option<String>,
    ship_to: Option<String>,
    tracking_carrier: Option<String>,
    tracking_number: Option<String>,
    expected_ship_at: Option<DateTime<Utc>>,
    dispatched_at: Option<DateTime<Utc>>,
    delivered_at: Option<DateTime<Utc>>,
    created_by: Option<String>,
    updated_by: Option<String>,
    updated_at: Option<DateTime<Utc>>,
}

impl DeviceOrderQueryRecordBuilder {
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

    pub fn order_date(mut self, value: DateTime<Utc>) -> Self {
        self.order_date = Some(value);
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

    pub fn units(mut self, value: i64) -> Self {
        self.units = Some(value);
        self
    }

    pub fn device_summary(mut self, value: impl Into<String>) -> Self {
        self.device_summary = Some(value.into());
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

    pub fn payment_option(mut self, value: DeviceOrderPaymentOption) -> Self {
        self.payment_option = Some(value);
        self
    }

    pub fn payment_status(mut self, value: DeviceOrderPaymentStatus) -> Self {
        self.payment_status = Some(value);
        self
    }

    pub fn paid_at(mut self, value: DateTime<Utc>) -> Self {
        self.paid_at = Some(value);
        self
    }

    pub fn invoice_number(mut self, value: impl Into<String>) -> Self {
        self.invoice_number = Some(value.into());
        self
    }

    pub fn bill_to(mut self, value: impl Into<String>) -> Self {
        self.bill_to = Some(value.into());
        self
    }

    pub fn ship_to(mut self, value: impl Into<String>) -> Self {
        self.ship_to = Some(value.into());
        self
    }

    pub fn tracking_carrier(mut self, value: impl Into<String>) -> Self {
        self.tracking_carrier = Some(value.into());
        self
    }

    pub fn tracking_number(mut self, value: impl Into<String>) -> Self {
        self.tracking_number = Some(value.into());
        self
    }

    pub fn expected_ship_at(mut self, value: DateTime<Utc>) -> Self {
        self.expected_ship_at = Some(value);
        self
    }

    pub fn dispatched_at(mut self, value: DateTime<Utc>) -> Self {
        self.dispatched_at = Some(value);
        self
    }

    pub fn delivered_at(mut self, value: DateTime<Utc>) -> Self {
        self.delivered_at = Some(value);
        self
    }

    pub fn created_by(mut self, value: impl Into<String>) -> Self {
        self.created_by = Some(value.into());
        self
    }

    pub fn updated_by(mut self, value: impl Into<String>) -> Self {
        self.updated_by = Some(value.into());
        self
    }

    pub fn updated_at(mut self, value: DateTime<Utc>) -> Self {
        self.updated_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DeviceOrderQueryRecord`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](DeviceOrderQueryRecordBuilder::id)
    /// - [`order_number`](DeviceOrderQueryRecordBuilder::order_number)
    /// - [`status`](DeviceOrderQueryRecordBuilder::status)
    /// - [`order_date`](DeviceOrderQueryRecordBuilder::order_date)
    /// - [`organization_id`](DeviceOrderQueryRecordBuilder::organization_id)
    /// - [`organization_name`](DeviceOrderQueryRecordBuilder::organization_name)
    /// - [`units`](DeviceOrderQueryRecordBuilder::units)
    /// - [`device_summary`](DeviceOrderQueryRecordBuilder::device_summary)
    /// - [`device_subtotal`](DeviceOrderQueryRecordBuilder::device_subtotal)
    /// - [`shipping_total`](DeviceOrderQueryRecordBuilder::shipping_total)
    /// - [`total`](DeviceOrderQueryRecordBuilder::total)
    /// - [`currency`](DeviceOrderQueryRecordBuilder::currency)
    /// - [`payment_option`](DeviceOrderQueryRecordBuilder::payment_option)
    /// - [`payment_status`](DeviceOrderQueryRecordBuilder::payment_status)
    /// - [`invoice_number`](DeviceOrderQueryRecordBuilder::invoice_number)
    /// - [`bill_to`](DeviceOrderQueryRecordBuilder::bill_to)
    /// - [`ship_to`](DeviceOrderQueryRecordBuilder::ship_to)
    /// - [`created_by`](DeviceOrderQueryRecordBuilder::created_by)
    /// - [`updated_by`](DeviceOrderQueryRecordBuilder::updated_by)
    /// - [`updated_at`](DeviceOrderQueryRecordBuilder::updated_at)
    pub fn build(self) -> Result<DeviceOrderQueryRecord, BuildError> {
        Ok(DeviceOrderQueryRecord {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            order_number: self
                .order_number
                .ok_or_else(|| BuildError::missing_field("order_number"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            order_date: self
                .order_date
                .ok_or_else(|| BuildError::missing_field("order_date"))?,
            organization_id: self
                .organization_id
                .ok_or_else(|| BuildError::missing_field("organization_id"))?,
            organization_name: self
                .organization_name
                .ok_or_else(|| BuildError::missing_field("organization_name"))?,
            paypoint_id: self.paypoint_id,
            paypoint_name: self.paypoint_name,
            entry_name: self.entry_name,
            units: self
                .units
                .ok_or_else(|| BuildError::missing_field("units"))?,
            device_summary: self
                .device_summary
                .ok_or_else(|| BuildError::missing_field("device_summary"))?,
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
            payment_option: self
                .payment_option
                .ok_or_else(|| BuildError::missing_field("payment_option"))?,
            payment_status: self
                .payment_status
                .ok_or_else(|| BuildError::missing_field("payment_status"))?,
            paid_at: self.paid_at,
            invoice_number: self
                .invoice_number
                .ok_or_else(|| BuildError::missing_field("invoice_number"))?,
            bill_to: self
                .bill_to
                .ok_or_else(|| BuildError::missing_field("bill_to"))?,
            ship_to: self
                .ship_to
                .ok_or_else(|| BuildError::missing_field("ship_to"))?,
            tracking_carrier: self.tracking_carrier,
            tracking_number: self.tracking_number,
            expected_ship_at: self.expected_ship_at,
            dispatched_at: self.dispatched_at,
            delivered_at: self.delivered_at,
            created_by: self
                .created_by
                .ok_or_else(|| BuildError::missing_field("created_by"))?,
            updated_by: self
                .updated_by
                .ok_or_else(|| BuildError::missing_field("updated_by"))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| BuildError::missing_field("updated_at"))?,
        })
    }
}
