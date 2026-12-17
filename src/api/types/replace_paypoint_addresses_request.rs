pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ReplacePaypointAddressesRequest {
    /// From 0 to 5 addresses, with at most one of each type. This set
    /// replaces all of the location's own addresses. Send an empty array to
    /// remove them all.
    #[serde(default)]
    pub addresses: Vec<PaypointAddressRequest>,
}

impl ReplacePaypointAddressesRequest {
    pub fn builder() -> ReplacePaypointAddressesRequestBuilder {
        <ReplacePaypointAddressesRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReplacePaypointAddressesRequestBuilder {
    addresses: Option<Vec<PaypointAddressRequest>>,
}

impl ReplacePaypointAddressesRequestBuilder {
    pub fn addresses(mut self, value: Vec<PaypointAddressRequest>) -> Self {
        self.addresses = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ReplacePaypointAddressesRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`addresses`](ReplacePaypointAddressesRequestBuilder::addresses)
    pub fn build(self) -> Result<ReplacePaypointAddressesRequest, BuildError> {
        Ok(ReplacePaypointAddressesRequest {
            addresses: self
                .addresses
                .ok_or_else(|| BuildError::missing_field("addresses"))?,
        })
    }
}
