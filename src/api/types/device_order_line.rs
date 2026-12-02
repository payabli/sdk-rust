pub use crate::prelude::*;

/// One device in the order and how many units to order.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DeviceOrderLine {
    /// The ID of the device, from the device catalog.
    #[serde(rename = "deviceProfileId")]
    #[serde(default)]
    pub device_profile_id: i64,
    /// The number of units to order.
    #[serde(default)]
    pub quantity: i64,
}

impl DeviceOrderLine {
    pub fn builder() -> DeviceOrderLineBuilder {
        <DeviceOrderLineBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeviceOrderLineBuilder {
    device_profile_id: Option<i64>,
    quantity: Option<i64>,
}

impl DeviceOrderLineBuilder {
    pub fn device_profile_id(mut self, value: i64) -> Self {
        self.device_profile_id = Some(value);
        self
    }

    pub fn quantity(mut self, value: i64) -> Self {
        self.quantity = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DeviceOrderLine`].
    /// This method will fail if any of the following fields are not set:
    /// - [`device_profile_id`](DeviceOrderLineBuilder::device_profile_id)
    /// - [`quantity`](DeviceOrderLineBuilder::quantity)
    pub fn build(self) -> Result<DeviceOrderLine, BuildError> {
        Ok(DeviceOrderLine {
            device_profile_id: self
                .device_profile_id
                .ok_or_else(|| BuildError::missing_field("device_profile_id"))?,
            quantity: self
                .quantity
                .ok_or_else(|| BuildError::missing_field("quantity"))?,
        })
    }
}
