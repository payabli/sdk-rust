pub use crate::prelude::*;

/// One embedded component to initialize and its configuration.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SessionComponent {
    /// A name for this component within the session. It defaults to
    /// `type`, and it's required when the session has more than one
    /// component. Keys must be unique within the session. Use 1 to 64
    /// characters: a lowercase letter, then lowercase letters, digits,
    /// hyphens, or underscores.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// The component type to render.
    pub r#type: SessionComponentType,
    /// The component's configuration. The shape depends on the `type` field in the same object.
    #[serde(default)]
    pub config: PayInSessionConfig,
}

impl SessionComponent {
    pub fn builder() -> SessionComponentBuilder {
        <SessionComponentBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SessionComponentBuilder {
    key: Option<String>,
    r#type: Option<SessionComponentType>,
    config: Option<PayInSessionConfig>,
}

impl SessionComponentBuilder {
    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: SessionComponentType) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn config(mut self, value: PayInSessionConfig) -> Self {
        self.config = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SessionComponent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](SessionComponentBuilder::r#type)
    /// - [`config`](SessionComponentBuilder::config)
    pub fn build(self) -> Result<SessionComponent, BuildError> {
        Ok(SessionComponent {
            key: self.key,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
            config: self
                .config
                .ok_or_else(|| BuildError::missing_field("config"))?,
        })
    }
}
