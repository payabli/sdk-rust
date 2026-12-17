pub use crate::prelude::*;

/// Problem details for a request body that couldn't be read, such as one
/// with an unknown field or a value of the wrong type. Follows RFC 9110.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SessionValidationProblem {
    /// A URI identifying the problem type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// A short, human-readable summary of the problem.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The HTTP status code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<i64>,
    /// The validation errors, keyed by the path of the field that caused
    /// them. Each value lists the messages for that field.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub errors: Option<HashMap<String, Vec<String>>>,
    /// An identifier for the request, for troubleshooting.
    #[serde(rename = "traceId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trace_id: Option<String>,
}

impl SessionValidationProblem {
    pub fn builder() -> SessionValidationProblemBuilder {
        <SessionValidationProblemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SessionValidationProblemBuilder {
    r#type: Option<String>,
    title: Option<String>,
    status: Option<i64>,
    errors: Option<HashMap<String, Vec<String>>>,
    trace_id: Option<String>,
}

impl SessionValidationProblemBuilder {
    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn status(mut self, value: i64) -> Self {
        self.status = Some(value);
        self
    }

    pub fn errors(mut self, value: HashMap<String, Vec<String>>) -> Self {
        self.errors = Some(value);
        self
    }

    pub fn trace_id(mut self, value: impl Into<String>) -> Self {
        self.trace_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SessionValidationProblem`].
    pub fn build(self) -> Result<SessionValidationProblem, BuildError> {
        Ok(SessionValidationProblem {
            r#type: self.r#type,
            title: self.title,
            status: self.status,
            errors: self.errors,
            trace_id: self.trace_id,
        })
    }
}
