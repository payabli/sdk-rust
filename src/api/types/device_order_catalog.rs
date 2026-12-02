pub use crate::prelude::*;

/// The devices you can order and the options for ordering them.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct DeviceOrderCatalog {
    /// The devices you can order.
    #[serde(default)]
    pub items: Vec<DeviceOrderCatalogItem>,
    /// The payment options for device orders. The list can include options
    /// that aren't available, so show only the options where `enabled` is
    /// `true`.
    #[serde(rename = "paymentOptions")]
    #[serde(default)]
    pub payment_options: Vec<DeviceOrderCatalogPaymentOption>,
    /// The URL of the device ordering terms. Show these terms to the person
    /// placing the order, and send `termsAccepted: true` only after they
    /// accept them.
    #[serde(rename = "termsUrl")]
    #[serde(default)]
    pub terms_url: String,
    /// The shipping carriers Payabli uses to ship device orders.
    #[serde(default)]
    pub carriers: Vec<String>,
}

impl DeviceOrderCatalog {
    pub fn builder() -> DeviceOrderCatalogBuilder {
        <DeviceOrderCatalogBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeviceOrderCatalogBuilder {
    items: Option<Vec<DeviceOrderCatalogItem>>,
    payment_options: Option<Vec<DeviceOrderCatalogPaymentOption>>,
    terms_url: Option<String>,
    carriers: Option<Vec<String>>,
}

impl DeviceOrderCatalogBuilder {
    pub fn items(mut self, value: Vec<DeviceOrderCatalogItem>) -> Self {
        self.items = Some(value);
        self
    }

    pub fn payment_options(mut self, value: Vec<DeviceOrderCatalogPaymentOption>) -> Self {
        self.payment_options = Some(value);
        self
    }

    pub fn terms_url(mut self, value: impl Into<String>) -> Self {
        self.terms_url = Some(value.into());
        self
    }

    pub fn carriers(mut self, value: Vec<String>) -> Self {
        self.carriers = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DeviceOrderCatalog`].
    /// This method will fail if any of the following fields are not set:
    /// - [`items`](DeviceOrderCatalogBuilder::items)
    /// - [`payment_options`](DeviceOrderCatalogBuilder::payment_options)
    /// - [`terms_url`](DeviceOrderCatalogBuilder::terms_url)
    /// - [`carriers`](DeviceOrderCatalogBuilder::carriers)
    pub fn build(self) -> Result<DeviceOrderCatalog, BuildError> {
        Ok(DeviceOrderCatalog {
            items: self
                .items
                .ok_or_else(|| BuildError::missing_field("items"))?,
            payment_options: self
                .payment_options
                .ok_or_else(|| BuildError::missing_field("payment_options"))?,
            terms_url: self
                .terms_url
                .ok_or_else(|| BuildError::missing_field("terms_url"))?,
            carriers: self
                .carriers
                .ok_or_else(|| BuildError::missing_field("carriers"))?,
        })
    }
}
