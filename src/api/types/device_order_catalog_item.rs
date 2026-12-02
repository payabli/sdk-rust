pub use crate::prelude::*;

/// A device you can order.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct DeviceOrderCatalogItem {
    /// The device ID. Send it as `deviceProfileId` in the order's `lines`.
    #[serde(default)]
    pub id: i64,
    /// A text identifier for the device.
    #[serde(rename = "profileCode")]
    #[serde(default)]
    pub profile_code: String,
    /// The device's display name.
    #[serde(default)]
    pub name: String,
    /// The device manufacturer.
    #[serde(default)]
    pub make: String,
    /// The device model.
    #[serde(default)]
    pub model: String,
    /// A description of the device.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Images of the device.
    #[serde(default)]
    pub images: Vec<String>,
    /// The device's specifications, as pairs of names and values.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub specifications: Option<HashMap<String, Option<String>>>,
    /// The price of one unit of the device.
    #[serde(rename = "retailCost")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub retail_cost: f64,
    /// The shipping cost for the device.
    #[serde(rename = "shippingRate")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub shipping_rate: f64,
    /// The estimated number of days to ship the device.
    #[serde(rename = "shippingDays")]
    #[serde(default)]
    pub shipping_days: i64,
    /// Reserved for future use. Ignore this field.
    #[serde(rename = "supportsBillToPaypoint")]
    #[serde(default)]
    pub supports_bill_to_paypoint: bool,
}

impl DeviceOrderCatalogItem {
    pub fn builder() -> DeviceOrderCatalogItemBuilder {
        <DeviceOrderCatalogItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeviceOrderCatalogItemBuilder {
    id: Option<i64>,
    profile_code: Option<String>,
    name: Option<String>,
    make: Option<String>,
    model: Option<String>,
    description: Option<String>,
    images: Option<Vec<String>>,
    specifications: Option<HashMap<String, Option<String>>>,
    retail_cost: Option<f64>,
    shipping_rate: Option<f64>,
    shipping_days: Option<i64>,
    supports_bill_to_paypoint: Option<bool>,
}

impl DeviceOrderCatalogItemBuilder {
    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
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

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn images(mut self, value: Vec<String>) -> Self {
        self.images = Some(value);
        self
    }

    pub fn specifications(mut self, value: HashMap<String, Option<String>>) -> Self {
        self.specifications = Some(value);
        self
    }

    pub fn retail_cost(mut self, value: f64) -> Self {
        self.retail_cost = Some(value);
        self
    }

    pub fn shipping_rate(mut self, value: f64) -> Self {
        self.shipping_rate = Some(value);
        self
    }

    pub fn shipping_days(mut self, value: i64) -> Self {
        self.shipping_days = Some(value);
        self
    }

    pub fn supports_bill_to_paypoint(mut self, value: bool) -> Self {
        self.supports_bill_to_paypoint = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DeviceOrderCatalogItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](DeviceOrderCatalogItemBuilder::id)
    /// - [`profile_code`](DeviceOrderCatalogItemBuilder::profile_code)
    /// - [`name`](DeviceOrderCatalogItemBuilder::name)
    /// - [`make`](DeviceOrderCatalogItemBuilder::make)
    /// - [`model`](DeviceOrderCatalogItemBuilder::model)
    /// - [`images`](DeviceOrderCatalogItemBuilder::images)
    /// - [`retail_cost`](DeviceOrderCatalogItemBuilder::retail_cost)
    /// - [`shipping_rate`](DeviceOrderCatalogItemBuilder::shipping_rate)
    /// - [`shipping_days`](DeviceOrderCatalogItemBuilder::shipping_days)
    /// - [`supports_bill_to_paypoint`](DeviceOrderCatalogItemBuilder::supports_bill_to_paypoint)
    pub fn build(self) -> Result<DeviceOrderCatalogItem, BuildError> {
        Ok(DeviceOrderCatalogItem {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            profile_code: self
                .profile_code
                .ok_or_else(|| BuildError::missing_field("profile_code"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            make: self.make.ok_or_else(|| BuildError::missing_field("make"))?,
            model: self
                .model
                .ok_or_else(|| BuildError::missing_field("model"))?,
            description: self.description,
            images: self
                .images
                .ok_or_else(|| BuildError::missing_field("images"))?,
            specifications: self.specifications,
            retail_cost: self
                .retail_cost
                .ok_or_else(|| BuildError::missing_field("retail_cost"))?,
            shipping_rate: self
                .shipping_rate
                .ok_or_else(|| BuildError::missing_field("shipping_rate"))?,
            shipping_days: self
                .shipping_days
                .ok_or_else(|| BuildError::missing_field("shipping_days"))?,
            supports_bill_to_paypoint: self
                .supports_bill_to_paypoint
                .ok_or_else(|| BuildError::missing_field("supports_bill_to_paypoint"))?,
        })
    }
}
