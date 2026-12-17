pub use crate::prelude::*;

/// Body of a `401` response. Which fields it has depends on why the
/// request failed. A request with no credentials, or with an invalid or
/// expired OAuth access token, gets a `401` with no body.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UnauthorizedErrorBody {
    /// Returned when the API token in the `requestToken` header isn't
    /// valid. Always `Unauthorized`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub explanation: Option<String>,
    /// Returned when the API token in the `requestToken` header isn't
    /// valid. Tells you to send a valid API token.
    #[serde(rename = "todoAction")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub todo_action: Option<String>,
    /// Returned when the API token in the `requestToken` header isn't
    /// valid. Always `null`.
    #[serde(rename = "referenceId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_id: Option<String>,
    /// Returned when the credentials are valid but the request is outside
    /// the token's scope. Always `9001`. See
    /// [Access scope](/developers/authentication#access-scope).
    #[serde(rename = "responseCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_code: Option<i64>,
    /// Returned with `responseCode`. Always `null`.
    #[serde(rename = "pageIdentifier")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_identifier: Option<String>,
    /// Returned with `responseCode`. Always `0`.
    #[serde(rename = "roomId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub room_id: Option<i64>,
    /// Returned with `responseCode`. Always `false`.
    #[serde(rename = "isSuccess")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_success: Option<bool>,
    /// Returned with `responseCode`, where it's `Error` or an empty string.
    /// Some endpoints return only this field, with the value
    /// `Invalid Authorization Token`.
    #[serde(rename = "responseText")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_text: Option<String>,
    /// Returned with `responseCode`. Describes the error.
    #[serde(rename = "responseData")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_data: Option<UnauthorizedErrorBodyResponseData>,
}

impl UnauthorizedErrorBody {
    pub fn builder() -> UnauthorizedErrorBodyBuilder {
        <UnauthorizedErrorBodyBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UnauthorizedErrorBodyBuilder {
    explanation: Option<String>,
    todo_action: Option<String>,
    reference_id: Option<String>,
    response_code: Option<i64>,
    page_identifier: Option<String>,
    room_id: Option<i64>,
    is_success: Option<bool>,
    response_text: Option<String>,
    response_data: Option<UnauthorizedErrorBodyResponseData>,
}

impl UnauthorizedErrorBodyBuilder {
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

    pub fn response_code(mut self, value: i64) -> Self {
        self.response_code = Some(value);
        self
    }

    pub fn page_identifier(mut self, value: impl Into<String>) -> Self {
        self.page_identifier = Some(value.into());
        self
    }

    pub fn room_id(mut self, value: i64) -> Self {
        self.room_id = Some(value);
        self
    }

    pub fn is_success(mut self, value: bool) -> Self {
        self.is_success = Some(value);
        self
    }

    pub fn response_text(mut self, value: impl Into<String>) -> Self {
        self.response_text = Some(value.into());
        self
    }

    pub fn response_data(mut self, value: UnauthorizedErrorBodyResponseData) -> Self {
        self.response_data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UnauthorizedErrorBody`].
    pub fn build(self) -> Result<UnauthorizedErrorBody, BuildError> {
        Ok(UnauthorizedErrorBody {
            explanation: self.explanation,
            todo_action: self.todo_action,
            reference_id: self.reference_id,
            response_code: self.response_code,
            page_identifier: self.page_identifier,
            room_id: self.room_id,
            is_success: self.is_success,
            response_text: self.response_text,
            response_data: self.response_data,
        })
    }
}
