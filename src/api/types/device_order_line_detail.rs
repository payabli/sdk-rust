pub use crate::prelude::*;

/// One device on an order.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct DeviceOrderLineDetail {
    /// The line's internal ID.
    #[serde(default)]
    pub id: i64,
    /// The ID of the device, from the device catalog.
    #[serde(rename = "deviceProfileId")]
    #[serde(default)]
    pub device_profile_id: i64,
    /// The device's code in the catalog.
    #[serde(rename = "profileCode")]
    #[serde(default)]
    pub profile_code: String,
    /// The device's name.
    #[serde(default)]
    pub name: String,
    /// The device's manufacturer.
    #[serde(default)]
    pub make: String,
    /// The device's model.
    #[serde(default)]
    pub model: String,
    /// The number of units ordered.
    #[serde(default)]
    pub quantity: i64,
    /// The price of one unit.
    #[serde(rename = "unitPrice")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub unit_price: f64,
    /// The shipping cost for one unit.
    #[serde(rename = "unitShipping")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub unit_shipping: f64,
    /// The estimated number of days to ship the device.
    #[serde(rename = "shippingDays")]
    #[serde(default)]
    pub shipping_days: i64,
    /// The line total, including shipping.
    #[serde(rename = "lineTotal")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub line_total: f64,
    /// The serial numbers of the units shipped for this line. Empty until
    /// Payabli ships the order.
    #[serde(default)]
    pub serials: Vec<String>,
}

impl DeviceOrderLineDetail {
    pub fn builder() -> DeviceOrderLineDetailBuilder {
        <DeviceOrderLineDetailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeviceOrderLineDetailBuilder {
    id: Option<i64>,
    device_profile_id: Option<i64>,
    profile_code: Option<String>,
    name: Option<String>,
    make: Option<String>,
    model: Option<String>,
    quantity: Option<i64>,
    unit_price: Option<f64>,
    unit_shipping: Option<f64>,
    shipping_days: Option<i64>,
    line_total: Option<f64>,
    serials: Option<Vec<String>>,
}

impl DeviceOrderLineDetailBuilder {
    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn device_profile_id(mut self, value: i64) -> Self {
        self.device_profile_id = Some(value);
        self
    }

    pub fn profile_code(mut self, value: impl Into<String>) -> Self {
        self.profile_code = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn make(mut self, value: impl Into<String>) -> Self {
        self.make = Some(value.into());
        self
    }

    pub fn model(mut self, value: impl Into<String>) -> Self {
        self.model = Some(value.into());
        self
    }

    pub fn quantity(mut self, value: i64) -> Self {
        self.quantity = Some(value);
        self
    }

    pub fn unit_price(mut self, value: f64) -> Self {
        self.unit_price = Some(value);
        self
    }

    pub fn unit_shipping(mut self, value: f64) -> Self {
        self.unit_shipping = Some(value);
        self
    }

    pub fn shipping_days(mut self, value: i64) -> Self {
        self.shipping_days = Some(value);
        self
    }

    pub fn line_total(mut self, value: f64) -> Self {
        self.line_total = Some(value);
        self
    }

    pub fn serials(mut self, value: Vec<String>) -> Self {
        self.serials = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DeviceOrderLineDetail`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](DeviceOrderLineDetailBuilder::id)
    /// - [`device_profile_id`](DeviceOrderLineDetailBuilder::device_profile_id)
    /// - [`profile_code`](DeviceOrderLineDetailBuilder::profile_code)
    /// - [`name`](DeviceOrderLineDetailBuilder::name)
    /// - [`make`](DeviceOrderLineDetailBuilder::make)
    /// - [`model`](DeviceOrderLineDetailBuilder::model)
    /// - [`quantity`](DeviceOrderLineDetailBuilder::quantity)
    /// - [`unit_price`](DeviceOrderLineDetailBuilder::unit_price)
    /// - [`unit_shipping`](DeviceOrderLineDetailBuilder::unit_shipping)
    /// - [`shipping_days`](DeviceOrderLineDetailBuilder::shipping_days)
    /// - [`line_total`](DeviceOrderLineDetailBuilder::line_total)
    /// - [`serials`](DeviceOrderLineDetailBuilder::serials)
    pub fn build(self) -> Result<DeviceOrderLineDetail, BuildError> {
        Ok(DeviceOrderLineDetail {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            device_profile_id: self
                .device_profile_id
                .ok_or_else(|| BuildError::missing_field("device_profile_id"))?,
            profile_code: self
                .profile_code
                .ok_or_else(|| BuildError::missing_field("profile_code"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            make: self.make.ok_or_else(|| BuildError::missing_field("make"))?,
            model: self
                .model
                .ok_or_else(|| BuildError::missing_field("model"))?,
            quantity: self
                .quantity
                .ok_or_else(|| BuildError::missing_field("quantity"))?,
            unit_price: self
                .unit_price
                .ok_or_else(|| BuildError::missing_field("unit_price"))?,
            unit_shipping: self
                .unit_shipping
                .ok_or_else(|| BuildError::missing_field("unit_shipping"))?,
            shipping_days: self
                .shipping_days
                .ok_or_else(|| BuildError::missing_field("shipping_days"))?,
            line_total: self
                .line_total
                .ok_or_else(|| BuildError::missing_field("line_total"))?,
            serials: self
                .serials
                .ok_or_else(|| BuildError::missing_field("serials"))?,
        })
    }
}
