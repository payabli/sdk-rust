pub use crate::prelude::*;

/// One event in the order's history.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct DeviceOrderHistoryEvent {
    /// When the event happened, in UTC.
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::utc")]
    pub at: DateTime<Utc>,
    /// The event name, for example `DeviceOrderPlaced` or `DeviceOrderCanceled`.
    #[serde(default)]
    pub event: String,
    /// The status before the event. `null` for the event that placed the order.
    #[serde(rename = "fromStatus")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_status: Option<DeviceOrderStatus>,
    /// The status after the event.
    #[serde(rename = "toStatus")]
    pub to_status: DeviceOrderStatus,
    /// Who caused the event.
    #[serde(rename = "actingUser")]
    #[serde(default)]
    pub acting_user: String,
    /// A note about the event.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

impl DeviceOrderHistoryEvent {
    pub fn builder() -> DeviceOrderHistoryEventBuilder {
        <DeviceOrderHistoryEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeviceOrderHistoryEventBuilder {
    at: Option<DateTime<Utc>>,
    event: Option<String>,
    from_status: Option<DeviceOrderStatus>,
    to_status: Option<DeviceOrderStatus>,
    acting_user: Option<String>,
    note: Option<String>,
}

impl DeviceOrderHistoryEventBuilder {
    pub fn at(mut self, value: DateTime<Utc>) -> Self {
        self.at = Some(value);
        self
    }

    pub fn event(mut self, value: impl Into<String>) -> Self {
        self.event = Some(value.into());
        self
    }

    pub fn from_status(mut self, value: DeviceOrderStatus) -> Self {
        self.from_status = Some(value);
        self
    }

    pub fn to_status(mut self, value: DeviceOrderStatus) -> Self {
        self.to_status = Some(value);
        self
    }

    pub fn acting_user(mut self, value: impl Into<String>) -> Self {
        self.acting_user = Some(value.into());
        self
    }

    pub fn note(mut self, value: impl Into<String>) -> Self {
        self.note = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DeviceOrderHistoryEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`at`](DeviceOrderHistoryEventBuilder::at)
    /// - [`event`](DeviceOrderHistoryEventBuilder::event)
    /// - [`to_status`](DeviceOrderHistoryEventBuilder::to_status)
    /// - [`acting_user`](DeviceOrderHistoryEventBuilder::acting_user)
    pub fn build(self) -> Result<DeviceOrderHistoryEvent, BuildError> {
        Ok(DeviceOrderHistoryEvent {
            at: self.at.ok_or_else(|| BuildError::missing_field("at"))?,
            event: self
                .event
                .ok_or_else(|| BuildError::missing_field("event"))?,
            from_status: self.from_status,
            to_status: self
                .to_status
                .ok_or_else(|| BuildError::missing_field("to_status"))?,
            acting_user: self
                .acting_user
                .ok_or_else(|| BuildError::missing_field("acting_user"))?,
            note: self.note,
        })
    }
}
