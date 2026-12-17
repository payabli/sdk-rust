pub use crate::prelude::*;

/// A location's own addresses and the address Payabli uses for the location.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PaypointAddressSetResponse {
    /// The location's own addresses, from 0 to 5.
    #[serde(default)]
    pub addresses: Vec<PaypointAddressResponse>,
    /// The address Payabli uses for the location: the location's own
    /// complete `physical` address, or else the business's complete legal
    /// address. Payabli uses it as the paypoint's address elsewhere in the
    /// API, on printed checks, and for payouts. `null` when neither address
    /// is complete.
    #[serde(rename = "locationAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location_address: Option<BusinessAddressResponse>,
    /// Where `locationAddress` comes from: `paypoint` for the location's own
    /// `physical` address, or `business` for the business's legal address.
    /// `null` when there's no location address.
    #[serde(rename = "locationSource")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location_source: Option<PaypointAddressSetResponseLocationSource>,
    /// Hypermedia links for the location's addresses.
    #[serde(rename = "_links")]
    #[serde(default)]
    pub links: PaypointAddressLinks,
}

impl PaypointAddressSetResponse {
    pub fn builder() -> PaypointAddressSetResponseBuilder {
        <PaypointAddressSetResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PaypointAddressSetResponseBuilder {
    addresses: Option<Vec<PaypointAddressResponse>>,
    location_address: Option<BusinessAddressResponse>,
    location_source: Option<PaypointAddressSetResponseLocationSource>,
    links: Option<PaypointAddressLinks>,
}

impl PaypointAddressSetResponseBuilder {
    pub fn addresses(mut self, value: Vec<PaypointAddressResponse>) -> Self {
        self.addresses = Some(value);
        self
    }

    pub fn location_address(mut self, value: BusinessAddressResponse) -> Self {
        self.location_address = Some(value);
        self
    }

    pub fn location_source(mut self, value: PaypointAddressSetResponseLocationSource) -> Self {
        self.location_source = Some(value);
        self
    }

    pub fn links(mut self, value: PaypointAddressLinks) -> Self {
        self.links = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PaypointAddressSetResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`addresses`](PaypointAddressSetResponseBuilder::addresses)
    /// - [`links`](PaypointAddressSetResponseBuilder::links)
    pub fn build(self) -> Result<PaypointAddressSetResponse, BuildError> {
        Ok(PaypointAddressSetResponse {
            addresses: self
                .addresses
                .ok_or_else(|| BuildError::missing_field("addresses"))?,
            location_address: self.location_address,
            location_source: self.location_source,
            links: self
                .links
                .ok_or_else(|| BuildError::missing_field("links"))?,
        })
    }
}
