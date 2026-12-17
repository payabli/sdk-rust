pub use crate::prelude::*;

/// A business's legal address and the locations that have their own addresses.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BusinessAddressesResponse {
    /// The business's legal address. `null` when the business doesn't have one.
    #[serde(rename = "legalAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub legal_address: Option<BusinessAddressResponse>,
    /// The business's locations that have their own addresses, oldest first.
    /// A location without its own addresses isn't listed.
    #[serde(default)]
    pub locations: Vec<BusinessLocationAddresses>,
}

impl BusinessAddressesResponse {
    pub fn builder() -> BusinessAddressesResponseBuilder {
        <BusinessAddressesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BusinessAddressesResponseBuilder {
    legal_address: Option<BusinessAddressResponse>,
    locations: Option<Vec<BusinessLocationAddresses>>,
}

impl BusinessAddressesResponseBuilder {
    pub fn legal_address(mut self, value: BusinessAddressResponse) -> Self {
        self.legal_address = Some(value);
        self
    }

    pub fn locations(mut self, value: Vec<BusinessLocationAddresses>) -> Self {
        self.locations = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BusinessAddressesResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`locations`](BusinessAddressesResponseBuilder::locations)
    pub fn build(self) -> Result<BusinessAddressesResponse, BuildError> {
        Ok(BusinessAddressesResponse {
            legal_address: self.legal_address,
            locations: self
                .locations
                .ok_or_else(|| BuildError::missing_field("locations"))?,
        })
    }
}
