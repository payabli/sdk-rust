pub use crate::prelude::*;

/// The visual theme applied to every component in the session.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SessionTheme {
    /// Whether the session inherits your organization's default theme. Defaults to `true`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inherit: Option<bool>,
    /// The identifier of a specific theme to use. If you leave it out, the session uses the default or inherited theme.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
}

impl SessionTheme {
    pub fn builder() -> SessionThemeBuilder {
        <SessionThemeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SessionThemeBuilder {
    inherit: Option<bool>,
    id: Option<String>,
}

impl SessionThemeBuilder {
    pub fn inherit(mut self, value: bool) -> Self {
        self.inherit = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SessionTheme`].
    pub fn build(self) -> Result<SessionTheme, BuildError> {
        Ok(SessionTheme {
            inherit: self.inherit,
            id: self.id,
        })
    }
}
