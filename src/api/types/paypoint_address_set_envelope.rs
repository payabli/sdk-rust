pub use crate::prelude::*;

/// Standard boarding response envelope wrapping a location's addresses.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PaypointAddressSetEnvelope {
    /// Whether the request succeeded.
    #[serde(default)]
    pub success: bool,
    /// A human-readable result message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// The trace identifier for the request, useful for support.
    #[serde(rename = "traceId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trace_id: Option<String>,
    /// The location's addresses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<PaypointAddressSetResponse>,
}

impl PaypointAddressSetEnvelope {
    pub fn builder() -> PaypointAddressSetEnvelopeBuilder {
        <PaypointAddressSetEnvelopeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PaypointAddressSetEnvelopeBuilder {
    success: Option<bool>,
    message: Option<String>,
    trace_id: Option<String>,
    data: Option<PaypointAddressSetResponse>,
}

impl PaypointAddressSetEnvelopeBuilder {
    pub fn success(mut self, value: bool) -> Self {
        self.success = Some(value);
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    pub fn trace_id(mut self, value: impl Into<String>) -> Self {
        self.trace_id = Some(value.into());
        self
    }

    pub fn data(mut self, value: PaypointAddressSetResponse) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PaypointAddressSetEnvelope`].
    /// This method will fail if any of the following fields are not set:
    /// - [`success`](PaypointAddressSetEnvelopeBuilder::success)
    pub fn build(self) -> Result<PaypointAddressSetEnvelope, BuildError> {
        Ok(PaypointAddressSetEnvelope {
            success: self
                .success
                .ok_or_else(|| BuildError::missing_field("success"))?,
            message: self.message,
            trace_id: self.trace_id,
            data: self.data,
        })
    }
}
