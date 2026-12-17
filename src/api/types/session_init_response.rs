pub use crate::prelude::*;

/// Response envelope for session initialization.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SessionInitResponse {
    /// Whether the session was initialized successfully.
    #[serde(default)]
    pub success: bool,
    /// A human-readable message describing the result.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// Errors that occurred while initializing the session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub errors: Option<Vec<SessionInitErrorDetail>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<SessionInitData>,
}

impl SessionInitResponse {
    pub fn builder() -> SessionInitResponseBuilder {
        <SessionInitResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SessionInitResponseBuilder {
    success: Option<bool>,
    message: Option<String>,
    errors: Option<Vec<SessionInitErrorDetail>>,
    data: Option<SessionInitData>,
}

impl SessionInitResponseBuilder {
    pub fn success(mut self, value: bool) -> Self {
        self.success = Some(value);
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    pub fn errors(mut self, value: Vec<SessionInitErrorDetail>) -> Self {
        self.errors = Some(value);
        self
    }

    pub fn data(mut self, value: SessionInitData) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SessionInitResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`success`](SessionInitResponseBuilder::success)
    pub fn build(self) -> Result<SessionInitResponse, BuildError> {
        Ok(SessionInitResponse {
            success: self
                .success
                .ok_or_else(|| BuildError::missing_field("success"))?,
            message: self.message,
            errors: self.errors,
            data: self.data,
        })
    }
}
