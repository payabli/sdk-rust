pub use crate::prelude::*;

/// A postal address on an order.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DeviceOrderAddressDetail {
    /// The recipient's name, when it's different from the contact name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The company name printed on the invoice and shipping label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company: Option<String>,
    /// The street address.
    #[serde(rename = "line1")]
    #[serde(default)]
    pub line_1: String,
    /// The suite, floor, or unit.
    #[serde(rename = "line2")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_2: Option<String>,
    /// The city.
    #[serde(default)]
    pub city: String,
    /// The state or province.
    #[serde(default)]
    pub state: String,
    /// The postal code.
    #[serde(default)]
    pub zip: String,
    /// The two-letter ISO 3166-1 alpha-2 country code.
    #[serde(default)]
    pub country: String,
}

impl DeviceOrderAddressDetail {
    pub fn builder() -> DeviceOrderAddressDetailBuilder {
        <DeviceOrderAddressDetailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeviceOrderAddressDetailBuilder {
    name: Option<String>,
    company: Option<String>,
    line_1: Option<String>,
    line_2: Option<String>,
    city: Option<String>,
    state: Option<String>,
    zip: Option<String>,
    country: Option<String>,
}

impl DeviceOrderAddressDetailBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn company(mut self, value: impl Into<String>) -> Self {
        self.company = Some(value.into());
        self
    }

    pub fn line_1(mut self, value: impl Into<String>) -> Self {
        self.line_1 = Some(value.into());
        self
    }

    pub fn line_2(mut self, value: impl Into<String>) -> Self {
        self.line_2 = Some(value.into());
        self
    }

    pub fn city(mut self, value: impl Into<String>) -> Self {
        self.city = Some(value.into());
        self
    }

    pub fn state(mut self, value: impl Into<String>) -> Self {
        self.state = Some(value.into());
        self
    }

    pub fn zip(mut self, value: impl Into<String>) -> Self {
        self.zip = Some(value.into());
        self
    }

    pub fn country(mut self, value: impl Into<String>) -> Self {
        self.country = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DeviceOrderAddressDetail`].
    /// This method will fail if any of the following fields are not set:
    /// - [`line_1`](DeviceOrderAddressDetailBuilder::line_1)
    /// - [`city`](DeviceOrderAddressDetailBuilder::city)
    /// - [`state`](DeviceOrderAddressDetailBuilder::state)
    /// - [`zip`](DeviceOrderAddressDetailBuilder::zip)
    /// - [`country`](DeviceOrderAddressDetailBuilder::country)
    pub fn build(self) -> Result<DeviceOrderAddressDetail, BuildError> {
        Ok(DeviceOrderAddressDetail {
            name: self.name,
            company: self.company,
            line_1: self
                .line_1
                .ok_or_else(|| BuildError::missing_field("line_1"))?,
            line_2: self.line_2,
            city: self.city.ok_or_else(|| BuildError::missing_field("city"))?,
            state: self
                .state
                .ok_or_else(|| BuildError::missing_field("state"))?,
            zip: self.zip.ok_or_else(|| BuildError::missing_field("zip"))?,
            country: self
                .country
                .ok_or_else(|| BuildError::missing_field("country"))?,
        })
    }
}
