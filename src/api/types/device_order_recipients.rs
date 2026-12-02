pub use crate::prelude::*;

/// The organizations and paypoints you can order devices for.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DeviceOrderRecipients {
    /// The organizations you can order devices for.
    #[serde(default)]
    pub organizations: Vec<DeviceOrderRecipientOrganization>,
    /// The paypoints you can order devices for.
    #[serde(default)]
    pub paypoints: Vec<DeviceOrderRecipientPaypoint>,
}

impl DeviceOrderRecipients {
    pub fn builder() -> DeviceOrderRecipientsBuilder {
        <DeviceOrderRecipientsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeviceOrderRecipientsBuilder {
    organizations: Option<Vec<DeviceOrderRecipientOrganization>>,
    paypoints: Option<Vec<DeviceOrderRecipientPaypoint>>,
}

impl DeviceOrderRecipientsBuilder {
    pub fn organizations(mut self, value: Vec<DeviceOrderRecipientOrganization>) -> Self {
        self.organizations = Some(value);
        self
    }

    pub fn paypoints(mut self, value: Vec<DeviceOrderRecipientPaypoint>) -> Self {
        self.paypoints = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DeviceOrderRecipients`].
    /// This method will fail if any of the following fields are not set:
    /// - [`organizations`](DeviceOrderRecipientsBuilder::organizations)
    /// - [`paypoints`](DeviceOrderRecipientsBuilder::paypoints)
    pub fn build(self) -> Result<DeviceOrderRecipients, BuildError> {
        Ok(DeviceOrderRecipients {
            organizations: self
                .organizations
                .ok_or_else(|| BuildError::missing_field("organizations"))?,
            paypoints: self
                .paypoints
                .ok_or_else(|| BuildError::missing_field("paypoints"))?,
        })
    }
}
