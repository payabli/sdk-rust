pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DeviceStatusRequest {
    /// The status to move the device to:
    ///
    /// - `0`: Inactive. Deactivates the device.
    /// - `1`: Active. Activates a deactivated device.
    #[serde(rename = "deviceStatus")]
    #[serde(default)]
    pub device_status: i64,
}

impl DeviceStatusRequest {
    pub fn builder() -> DeviceStatusRequestBuilder {
        <DeviceStatusRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeviceStatusRequestBuilder {
    device_status: Option<i64>,
}

impl DeviceStatusRequestBuilder {
    pub fn device_status(mut self, value: i64) -> Self {
        self.device_status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DeviceStatusRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`device_status`](DeviceStatusRequestBuilder::device_status)
    pub fn build(self) -> Result<DeviceStatusRequest, BuildError> {
        Ok(DeviceStatusRequest {
            device_status: self
                .device_status
                .ok_or_else(|| BuildError::missing_field("device_status"))?,
        })
    }
}
