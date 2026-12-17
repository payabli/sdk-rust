pub use crate::prelude::*;

/// The business's legal address. A business has one address, its legal
/// address, so this object has no `type`. When you send it,
/// `addressLine1`, `cityLocality`, `stateProvince`, `postalCode`, and
/// `country` are required. The card processor registers the business at
/// this address. A location's own addresses, such as its physical or
/// mailing address, belong to its paypoint. See
/// [Replace a paypoint's addresses](/developers/api-reference/paypoints/replace-paypoint-addresses).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct LegalAddress {
    /// The physical use of the address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<BusinessAddressLocation>,
    /// The first line of the street address.
    #[serde(rename = "addressLine1")]
    #[serde(default)]
    pub address_line_1: String,
    /// The second line of the street address.
    #[serde(rename = "addressLine2")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address_line_2: Option<String>,
    /// The city or locality.
    #[serde(rename = "cityLocality")]
    #[serde(default)]
    pub city_locality: String,
    /// The state or province.
    #[serde(rename = "stateProvince")]
    #[serde(default)]
    pub state_province: String,
    /// The postal or ZIP code.
    #[serde(rename = "postalCode")]
    #[serde(default)]
    pub postal_code: String,
    /// The two-character ISO country code, such as `US`.
    #[serde(default)]
    pub country: String,
    /// The floor, if applicable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub floor: Option<String>,
    /// The suite or apartment number, if applicable.
    #[serde(rename = "suiteApartNumber")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suite_apart_number: Option<String>,
}

impl LegalAddress {
    pub fn builder() -> LegalAddressBuilder {
        <LegalAddressBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LegalAddressBuilder {
    location: Option<BusinessAddressLocation>,
    address_line_1: Option<String>,
    address_line_2: Option<String>,
    city_locality: Option<String>,
    state_province: Option<String>,
    postal_code: Option<String>,
    country: Option<String>,
    floor: Option<String>,
    suite_apart_number: Option<String>,
}

impl LegalAddressBuilder {
    pub fn location(mut self, value: BusinessAddressLocation) -> Self {
        self.location = Some(value);
        self
    }

    pub fn address_line_1(mut self, value: impl Into<String>) -> Self {
        self.address_line_1 = Some(value.into());
        self
    }

    pub fn address_line_2(mut self, value: impl Into<String>) -> Self {
        self.address_line_2 = Some(value.into());
        self
    }

    pub fn city_locality(mut self, value: impl Into<String>) -> Self {
        self.city_locality = Some(value.into());
        self
    }

    pub fn state_province(mut self, value: impl Into<String>) -> Self {
        self.state_province = Some(value.into());
        self
    }

    pub fn postal_code(mut self, value: impl Into<String>) -> Self {
        self.postal_code = Some(value.into());
        self
    }

    pub fn country(mut self, value: impl Into<String>) -> Self {
        self.country = Some(value.into());
        self
    }

    pub fn floor(mut self, value: impl Into<String>) -> Self {
        self.floor = Some(value.into());
        self
    }

    pub fn suite_apart_number(mut self, value: impl Into<String>) -> Self {
        self.suite_apart_number = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`LegalAddress`].
    /// This method will fail if any of the following fields are not set:
    /// - [`address_line_1`](LegalAddressBuilder::address_line_1)
    /// - [`city_locality`](LegalAddressBuilder::city_locality)
    /// - [`state_province`](LegalAddressBuilder::state_province)
    /// - [`postal_code`](LegalAddressBuilder::postal_code)
    /// - [`country`](LegalAddressBuilder::country)
    pub fn build(self) -> Result<LegalAddress, BuildError> {
        Ok(LegalAddress {
            location: self.location,
            address_line_1: self
                .address_line_1
                .ok_or_else(|| BuildError::missing_field("address_line_1"))?,
            address_line_2: self.address_line_2,
            city_locality: self
                .city_locality
                .ok_or_else(|| BuildError::missing_field("city_locality"))?,
            state_province: self
                .state_province
                .ok_or_else(|| BuildError::missing_field("state_province"))?,
            postal_code: self
                .postal_code
                .ok_or_else(|| BuildError::missing_field("postal_code"))?,
            country: self
                .country
                .ok_or_else(|| BuildError::missing_field("country"))?,
            floor: self.floor,
            suite_apart_number: self.suite_apart_number,
        })
    }
}
