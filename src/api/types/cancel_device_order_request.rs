pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CancelDeviceOrderRequest {
    /// An optional reason for canceling the order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

impl CancelDeviceOrderRequest {
    pub fn builder() -> CancelDeviceOrderRequestBuilder {
        <CancelDeviceOrderRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CancelDeviceOrderRequestBuilder {
    reason: Option<String>,
}

impl CancelDeviceOrderRequestBuilder {
    pub fn reason(mut self, value: impl Into<String>) -> Self {
        self.reason = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CancelDeviceOrderRequest`].
    pub fn build(self) -> Result<CancelDeviceOrderRequest, BuildError> {
        Ok(CancelDeviceOrderRequest {
            reason: self.reason,
        })
    }
}
