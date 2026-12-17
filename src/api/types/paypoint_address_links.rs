pub use crate::prelude::*;

/// Hypermedia links for a location's addresses.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PaypointAddressLinks {
    /// Relative path to the location's addresses.
    #[serde(rename = "self")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub self_: Option<String>,
    /// Relative path to the paypoint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paypoint: Option<String>,
}

impl PaypointAddressLinks {
    pub fn builder() -> PaypointAddressLinksBuilder {
        <PaypointAddressLinksBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PaypointAddressLinksBuilder {
    self_: Option<String>,
    paypoint: Option<String>,
}

impl PaypointAddressLinksBuilder {
    pub fn self_(mut self, value: impl Into<String>) -> Self {
        self.self_ = Some(value.into());
        self
    }

    pub fn paypoint(mut self, value: impl Into<String>) -> Self {
        self.paypoint = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PaypointAddressLinks`].
    pub fn build(self) -> Result<PaypointAddressLinks, BuildError> {
        Ok(PaypointAddressLinks {
            self_: self.self_,
            paypoint: self.paypoint,
        })
    }
}
