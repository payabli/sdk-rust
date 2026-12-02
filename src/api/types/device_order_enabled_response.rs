pub use crate::prelude::*;

/// Whether device ordering is enabled for the entry.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DeviceOrderEnabledResponse {
    /// When `true`, device ordering is enabled for the entry.
    #[serde(default)]
    pub enabled: bool,
}

impl DeviceOrderEnabledResponse {
    pub fn builder() -> DeviceOrderEnabledResponseBuilder {
        <DeviceOrderEnabledResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeviceOrderEnabledResponseBuilder {
    enabled: Option<bool>,
}

impl DeviceOrderEnabledResponseBuilder {
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DeviceOrderEnabledResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`enabled`](DeviceOrderEnabledResponseBuilder::enabled)
    pub fn build(self) -> Result<DeviceOrderEnabledResponse, BuildError> {
        Ok(DeviceOrderEnabledResponse {
            enabled: self
                .enabled
                .ok_or_else(|| BuildError::missing_field("enabled"))?,
        })
    }
}
