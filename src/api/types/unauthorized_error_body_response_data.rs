pub use crate::prelude::*;

/// Returned with `responseCode`. Describes the error.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UnauthorizedErrorBodyResponseData {
    /// What went wrong.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub explanation: Option<String>,
    /// How to fix it.
    #[serde(rename = "todoAction")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub todo_action: Option<String>,
    /// Always `null`.
    #[serde(rename = "referenceId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_id: Option<String>,
}

impl UnauthorizedErrorBodyResponseData {
    pub fn builder() -> UnauthorizedErrorBodyResponseDataBuilder {
        <UnauthorizedErrorBodyResponseDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UnauthorizedErrorBodyResponseDataBuilder {
    explanation: Option<String>,
    todo_action: Option<String>,
    reference_id: Option<String>,
}

impl UnauthorizedErrorBodyResponseDataBuilder {
    pub fn explanation(mut self, value: impl Into<String>) -> Self {
        self.explanation = Some(value.into());
        self
    }

    pub fn todo_action(mut self, value: impl Into<String>) -> Self {
        self.todo_action = Some(value.into());
        self
    }

    pub fn reference_id(mut self, value: impl Into<String>) -> Self {
        self.reference_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UnauthorizedErrorBodyResponseData`].
    pub fn build(self) -> Result<UnauthorizedErrorBodyResponseData, BuildError> {
        Ok(UnauthorizedErrorBodyResponseData {
            explanation: self.explanation,
            todo_action: self.todo_action,
            reference_id: self.reference_id,
        })
    }
}
