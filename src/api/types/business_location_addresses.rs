pub use crate::prelude::*;

/// A location (paypoint) of the business and its own addresses.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BusinessLocationAddresses {
    /// The paypoint reference.
    #[serde(rename = "paypointReference")]
    #[serde(default)]
    pub paypoint_reference: String,
    /// The name the location does business as (DBA).
    #[serde(rename = "dbaName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dba_name: Option<String>,
    /// The location's own addresses.
    #[serde(default)]
    pub addresses: Vec<PaypointAddressResponse>,
}

impl BusinessLocationAddresses {
    pub fn builder() -> BusinessLocationAddressesBuilder {
        <BusinessLocationAddressesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BusinessLocationAddressesBuilder {
    paypoint_reference: Option<String>,
    dba_name: Option<String>,
    addresses: Option<Vec<PaypointAddressResponse>>,
}

impl BusinessLocationAddressesBuilder {
    pub fn paypoint_reference(mut self, value: impl Into<String>) -> Self {
        self.paypoint_reference = Some(value.into());
        self
    }

    pub fn dba_name(mut self, value: impl Into<String>) -> Self {
        self.dba_name = Some(value.into());
        self
    }

    pub fn addresses(mut self, value: Vec<PaypointAddressResponse>) -> Self {
        self.addresses = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BusinessLocationAddresses`].
    /// This method will fail if any of the following fields are not set:
    /// - [`paypoint_reference`](BusinessLocationAddressesBuilder::paypoint_reference)
    /// - [`addresses`](BusinessLocationAddressesBuilder::addresses)
    pub fn build(self) -> Result<BusinessLocationAddresses, BuildError> {
        Ok(BusinessLocationAddresses {
            paypoint_reference: self
                .paypoint_reference
                .ok_or_else(|| BuildError::missing_field("paypoint_reference"))?,
            dba_name: self.dba_name,
            addresses: self
                .addresses
                .ok_or_else(|| BuildError::missing_field("addresses"))?,
        })
    }
}
