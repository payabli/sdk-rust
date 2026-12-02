pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PayDeviceOrderRequest {
    /// The temporary token ID that the embedded component returns in
    /// `referenceId`. A temporary token can be used only once, even when the
    /// card is declined. After a decline, tokenize the card again and send the
    /// new ID.
    #[serde(rename = "storedMethodId")]
    #[serde(default)]
    pub stored_method_id: String,
}

impl PayDeviceOrderRequest {
    pub fn builder() -> PayDeviceOrderRequestBuilder {
        <PayDeviceOrderRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PayDeviceOrderRequestBuilder {
    stored_method_id: Option<String>,
}

impl PayDeviceOrderRequestBuilder {
    pub fn stored_method_id(mut self, value: impl Into<String>) -> Self {
        self.stored_method_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PayDeviceOrderRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`stored_method_id`](PayDeviceOrderRequestBuilder::stored_method_id)
    pub fn build(self) -> Result<PayDeviceOrderRequest, BuildError> {
        Ok(PayDeviceOrderRequest {
            stored_method_id: self
                .stored_method_id
                .ok_or_else(|| BuildError::missing_field("stored_method_id"))?,
        })
    }
}
