pub use crate::prelude::*;

/// An organization you can order devices for.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DeviceOrderRecipientOrganization {
    /// The organization ID. Send it as `organizationId` in the order request.
    #[serde(default)]
    pub id: i64,
    /// The organization's name.
    #[serde(default)]
    pub name: String,
    /// The organization's entry name. `null` when the organization has no entry name.
    #[serde(rename = "entryName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry_name: Option<String>,
    /// The ID of the organization's parent organization.
    #[serde(rename = "parentId")]
    #[serde(default)]
    pub parent_id: i64,
    /// Whether device ordering is enabled for the organization.
    #[serde(rename = "deviceOrderingEnabled")]
    #[serde(default)]
    pub device_ordering_enabled: bool,
}

impl DeviceOrderRecipientOrganization {
    pub fn builder() -> DeviceOrderRecipientOrganizationBuilder {
        <DeviceOrderRecipientOrganizationBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeviceOrderRecipientOrganizationBuilder {
    id: Option<i64>,
    name: Option<String>,
    entry_name: Option<String>,
    parent_id: Option<i64>,
    device_ordering_enabled: Option<bool>,
}

impl DeviceOrderRecipientOrganizationBuilder {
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

    pub fn parent_id(mut self, value: i64) -> Self {
        self.parent_id = Some(value);
        self
    }

    pub fn device_ordering_enabled(mut self, value: bool) -> Self {
        self.device_ordering_enabled = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DeviceOrderRecipientOrganization`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](DeviceOrderRecipientOrganizationBuilder::id)
    /// - [`name`](DeviceOrderRecipientOrganizationBuilder::name)
    /// - [`parent_id`](DeviceOrderRecipientOrganizationBuilder::parent_id)
    /// - [`device_ordering_enabled`](DeviceOrderRecipientOrganizationBuilder::device_ordering_enabled)
    pub fn build(self) -> Result<DeviceOrderRecipientOrganization, BuildError> {
        Ok(DeviceOrderRecipientOrganization {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            entry_name: self.entry_name,
            parent_id: self
                .parent_id
                .ok_or_else(|| BuildError::missing_field("parent_id"))?,
            device_ordering_enabled: self
                .device_ordering_enabled
                .ok_or_else(|| BuildError::missing_field("device_ordering_enabled"))?,
        })
    }
}
