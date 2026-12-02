pub use crate::prelude::*;

/// A payment option and whether it's available.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DeviceOrderCatalogPaymentOption {
    /// The payment option, such as `PayNow`. See `paymentOption` on the
    /// order request for what each option means.
    #[serde(default)]
    pub code: String,
    /// When `true`, you can use this payment option.
    #[serde(default)]
    pub enabled: bool,
    /// When `true`, the payment option isn't available yet.
    #[serde(rename = "comingSoon")]
    #[serde(default)]
    pub coming_soon: bool,
}

impl DeviceOrderCatalogPaymentOption {
    pub fn builder() -> DeviceOrderCatalogPaymentOptionBuilder {
        <DeviceOrderCatalogPaymentOptionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeviceOrderCatalogPaymentOptionBuilder {
    code: Option<String>,
    enabled: Option<bool>,
    coming_soon: Option<bool>,
}

impl DeviceOrderCatalogPaymentOptionBuilder {
    pub fn code(mut self, value: impl Into<String>) -> Self {
        self.code = Some(value.into());
        self
    }

    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }

    pub fn coming_soon(mut self, value: bool) -> Self {
        self.coming_soon = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DeviceOrderCatalogPaymentOption`].
    /// This method will fail if any of the following fields are not set:
    /// - [`code`](DeviceOrderCatalogPaymentOptionBuilder::code)
    /// - [`enabled`](DeviceOrderCatalogPaymentOptionBuilder::enabled)
    /// - [`coming_soon`](DeviceOrderCatalogPaymentOptionBuilder::coming_soon)
    pub fn build(self) -> Result<DeviceOrderCatalogPaymentOption, BuildError> {
        Ok(DeviceOrderCatalogPaymentOption {
            code: self.code.ok_or_else(|| BuildError::missing_field("code"))?,
            enabled: self
                .enabled
                .ok_or_else(|| BuildError::missing_field("enabled"))?,
            coming_soon: self
                .coming_soon
                .ok_or_else(|| BuildError::missing_field("coming_soon"))?,
        })
    }
}
