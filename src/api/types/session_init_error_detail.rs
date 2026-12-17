pub use crate::prelude::*;

/// A single error that occurred while initializing the session.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SessionInitErrorDetail {
    /// A machine-readable error code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// A human-readable description of the error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

impl SessionInitErrorDetail {
    pub fn builder() -> SessionInitErrorDetailBuilder {
        <SessionInitErrorDetailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SessionInitErrorDetailBuilder {
    code: Option<String>,
    description: Option<String>,
}

impl SessionInitErrorDetailBuilder {
    pub fn code(mut self, value: impl Into<String>) -> Self {
        self.code = Some(value.into());
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SessionInitErrorDetail`].
    pub fn build(self) -> Result<SessionInitErrorDetail, BuildError> {
        Ok(SessionInitErrorDetail {
            code: self.code,
            description: self.description,
        })
    }
}
