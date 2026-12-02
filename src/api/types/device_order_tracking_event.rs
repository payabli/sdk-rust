pub use crate::prelude::*;

/// One carrier tracking scan.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DeviceOrderTrackingEvent {
    /// When the carrier recorded the scan, in UTC.
    #[serde(rename = "eventDate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::utc::option")]
    pub event_date: Option<DateTime<Utc>>,
    /// Where the scan happened, as the carrier reports it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    /// What happened, as the carrier reports it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

impl DeviceOrderTrackingEvent {
    pub fn builder() -> DeviceOrderTrackingEventBuilder {
        <DeviceOrderTrackingEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeviceOrderTrackingEventBuilder {
    event_date: Option<DateTime<Utc>>,
    location: Option<String>,
    description: Option<String>,
}

impl DeviceOrderTrackingEventBuilder {
    pub fn event_date(mut self, value: DateTime<Utc>) -> Self {
        self.event_date = Some(value);
        self
    }

    pub fn location(mut self, value: impl Into<String>) -> Self {
        self.location = Some(value.into());
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DeviceOrderTrackingEvent`].
    pub fn build(self) -> Result<DeviceOrderTrackingEvent, BuildError> {
        Ok(DeviceOrderTrackingEvent {
            event_date: self.event_date,
            location: self.location,
            description: self.description,
        })
    }
}
