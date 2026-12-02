pub use crate::prelude::*;

/// The device and its status after the request.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DeviceLifecycleData {
    /// The device's ID.
    #[serde(rename = "deviceId")]
    #[serde(default)]
    pub device_id: String,
    /// The device's lifecycle status after the request:
    ///
    /// - `0`: Inactive
    /// - `1`: Active
    /// - `4`: Unregistering
    /// - `5`: Unregistered
    #[serde(rename = "deviceStatus")]
    #[serde(default)]
    pub device_status: i64,
    /// The ID of the command Payabli sent to the device. Returned only when
    /// the request sends a command to the device, such as when you start an
    /// unregistration. Otherwise `null`.
    #[serde(rename = "correlationId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub correlation_id: Option<String>,
    /// A short description of what happened, such as `Device deactivated`.
    #[serde(default)]
    pub message: String,
}

impl DeviceLifecycleData {
    pub fn builder() -> DeviceLifecycleDataBuilder {
        <DeviceLifecycleDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeviceLifecycleDataBuilder {
    device_id: Option<String>,
    device_status: Option<i64>,
    correlation_id: Option<String>,
    message: Option<String>,
}

impl DeviceLifecycleDataBuilder {
    pub fn device_id(mut self, value: impl Into<String>) -> Self {
        self.device_id = Some(value.into());
        self
    }

    pub fn device_status(mut self, value: i64) -> Self {
        self.device_status = Some(value);
        self
    }

    pub fn correlation_id(mut self, value: impl Into<String>) -> Self {
        self.correlation_id = Some(value.into());
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DeviceLifecycleData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`device_id`](DeviceLifecycleDataBuilder::device_id)
    /// - [`device_status`](DeviceLifecycleDataBuilder::device_status)
    /// - [`message`](DeviceLifecycleDataBuilder::message)
    pub fn build(self) -> Result<DeviceLifecycleData, BuildError> {
        Ok(DeviceLifecycleData {
            device_id: self
                .device_id
                .ok_or_else(|| BuildError::missing_field("device_id"))?,
            device_status: self
                .device_status
                .ok_or_else(|| BuildError::missing_field("device_status"))?,
            correlation_id: self.correlation_id,
            message: self
                .message
                .ok_or_else(|| BuildError::missing_field("message"))?,
        })
    }
}
