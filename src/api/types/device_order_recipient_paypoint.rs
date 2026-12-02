pub use crate::prelude::*;

/// A paypoint you can order devices for.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DeviceOrderRecipientPaypoint {
    /// The paypoint ID.
    #[serde(default)]
    pub id: i64,
    /// The paypoint's name.
    #[serde(default)]
    pub name: String,
    /// The paypoint's entry name. Send it as `entryName` in the order request. `null` when the paypoint has no entry name.
    #[serde(rename = "entryName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry_name: Option<String>,
    /// The ID of the paypoint's parent organization.
    #[serde(rename = "organizationId")]
    #[serde(default)]
    pub organization_id: i64,
}

impl DeviceOrderRecipientPaypoint {
    pub fn builder() -> DeviceOrderRecipientPaypointBuilder {
        <DeviceOrderRecipientPaypointBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeviceOrderRecipientPaypointBuilder {
    id: Option<i64>,
    name: Option<String>,
    entry_name: Option<String>,
    organization_id: Option<i64>,
}

impl DeviceOrderRecipientPaypointBuilder {
    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn entry_name(mut self, value: impl Into<String>) -> Self {
        self.entry_name = Some(value.into());
        self
    }

    pub fn organization_id(mut self, value: i64) -> Self {
        self.organization_id = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DeviceOrderRecipientPaypoint`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](DeviceOrderRecipientPaypointBuilder::id)
    /// - [`name`](DeviceOrderRecipientPaypointBuilder::name)
    /// - [`organization_id`](DeviceOrderRecipientPaypointBuilder::organization_id)
    pub fn build(self) -> Result<DeviceOrderRecipientPaypoint, BuildError> {
        Ok(DeviceOrderRecipientPaypoint {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            entry_name: self.entry_name,
            organization_id: self
                .organization_id
                .ok_or_else(|| BuildError::missing_field("organization_id"))?,
        })
    }
}
