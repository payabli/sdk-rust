pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct InitSessionRequest {
    /// The embedded components to initialize in this session. A session
    /// can hold up to 20 components.
    #[serde(default)]
    pub components: Vec<SessionComponent>,
    #[serde(rename = "entryPoint")]
    #[serde(default)]
    pub entry_point: Entrypointfield,
    /// The origins of the pages that can embed this session's components,
    /// such as `https://checkout.example.com`. The components don't render
    /// on any other origin.
    ///
    /// Each origin is a scheme and host, with an optional port and no path,
    /// query, or wildcard. Use `https`. For local development, plain `http`
    /// works only with a host on your own machine, such as
    /// `http://localhost:5173`. List up to 10 origins.
    #[serde(rename = "allowedParentOrigins")]
    #[serde(default)]
    pub allowed_parent_origins: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub theme: Option<SessionTheme>,
    /// Arbitrary key-value data to associate with the session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<HashMap<String, String>>,
}

impl InitSessionRequest {
    pub fn builder() -> InitSessionRequestBuilder {
        <InitSessionRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InitSessionRequestBuilder {
    components: Option<Vec<SessionComponent>>,
    entry_point: Option<Entrypointfield>,
    allowed_parent_origins: Option<Vec<String>>,
    theme: Option<SessionTheme>,
    metadata: Option<HashMap<String, String>>,
}

impl InitSessionRequestBuilder {
    pub fn components(mut self, value: Vec<SessionComponent>) -> Self {
        self.components = Some(value);
        self
    }

    pub fn entry_point(mut self, value: Entrypointfield) -> Self {
        self.entry_point = Some(value);
        self
    }

    pub fn allowed_parent_origins(mut self, value: Vec<String>) -> Self {
        self.allowed_parent_origins = Some(value);
        self
    }

    pub fn theme(mut self, value: SessionTheme) -> Self {
        self.theme = Some(value);
        self
    }

    pub fn metadata(mut self, value: HashMap<String, String>) -> Self {
        self.metadata = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`InitSessionRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`components`](InitSessionRequestBuilder::components)
    /// - [`entry_point`](InitSessionRequestBuilder::entry_point)
    /// - [`allowed_parent_origins`](InitSessionRequestBuilder::allowed_parent_origins)
    pub fn build(self) -> Result<InitSessionRequest, BuildError> {
        Ok(InitSessionRequest {
            components: self
                .components
                .ok_or_else(|| BuildError::missing_field("components"))?,
            entry_point: self
                .entry_point
                .ok_or_else(|| BuildError::missing_field("entry_point"))?,
            allowed_parent_origins: self
                .allowed_parent_origins
                .ok_or_else(|| BuildError::missing_field("allowed_parent_origins"))?,
            theme: self.theme,
            metadata: self.metadata,
        })
    }
}
