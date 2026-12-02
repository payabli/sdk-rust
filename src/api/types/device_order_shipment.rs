pub use crate::prelude::*;

/// The order's shipping and tracking details.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DeviceOrderShipment {
    /// The shipping carrier. `null` until Payabli ships the order.
    #[serde(rename = "trackingCarrier")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tracking_carrier: Option<String>,
    /// The carrier's tracking number. `null` until Payabli ships the order.
    #[serde(rename = "trackingNumber")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tracking_number: Option<String>,
    /// When Payabli expects to ship the order, in UTC.
    #[serde(rename = "expectedShipAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::utc::option")]
    pub expected_ship_at: Option<DateTime<Utc>>,
    /// When Payabli shipped the order, in UTC.
    #[serde(rename = "dispatchedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::utc::option")]
    pub dispatched_at: Option<DateTime<Utc>>,
    /// When the order was delivered, in UTC.
    #[serde(rename = "deliveredAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::utc::option")]
    pub delivered_at: Option<DateTime<Utc>>,
    /// When the order was canceled, in UTC.
    #[serde(rename = "canceledAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::utc::option")]
    pub canceled_at: Option<DateTime<Utc>>,
    /// The reason sent when the order was canceled.
    #[serde(rename = "cancelReason")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancel_reason: Option<String>,
    /// A link to the carrier's tracking page. `null` until Payabli ships the order.
    #[serde(rename = "trackingUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tracking_url: Option<String>,
    /// The carrier's tracking scans. Empty before the carrier's first scan.
    #[serde(default)]
    pub events: Vec<DeviceOrderTrackingEvent>,
}

impl DeviceOrderShipment {
    pub fn builder() -> DeviceOrderShipmentBuilder {
        <DeviceOrderShipmentBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeviceOrderShipmentBuilder {
    tracking_carrier: Option<String>,
    tracking_number: Option<String>,
    expected_ship_at: Option<DateTime<Utc>>,
    dispatched_at: Option<DateTime<Utc>>,
    delivered_at: Option<DateTime<Utc>>,
    canceled_at: Option<DateTime<Utc>>,
    cancel_reason: Option<String>,
    tracking_url: Option<String>,
    events: Option<Vec<DeviceOrderTrackingEvent>>,
}

impl DeviceOrderShipmentBuilder {
    pub fn tracking_carrier(mut self, value: impl Into<String>) -> Self {
        self.tracking_carrier = Some(value.into());
        self
    }

    pub fn tracking_number(mut self, value: impl Into<String>) -> Self {
        self.tracking_number = Some(value.into());
        self
    }

    pub fn expected_ship_at(mut self, value: DateTime<Utc>) -> Self {
        self.expected_ship_at = Some(value);
        self
    }

    pub fn dispatched_at(mut self, value: DateTime<Utc>) -> Self {
        self.dispatched_at = Some(value);
        self
    }

    pub fn delivered_at(mut self, value: DateTime<Utc>) -> Self {
        self.delivered_at = Some(value);
        self
    }

    pub fn canceled_at(mut self, value: DateTime<Utc>) -> Self {
        self.canceled_at = Some(value);
        self
    }

    pub fn cancel_reason(mut self, value: impl Into<String>) -> Self {
        self.cancel_reason = Some(value.into());
        self
    }

    pub fn tracking_url(mut self, value: impl Into<String>) -> Self {
        self.tracking_url = Some(value.into());
        self
    }

    pub fn events(mut self, value: Vec<DeviceOrderTrackingEvent>) -> Self {
        self.events = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DeviceOrderShipment`].
    /// This method will fail if any of the following fields are not set:
    /// - [`events`](DeviceOrderShipmentBuilder::events)
    pub fn build(self) -> Result<DeviceOrderShipment, BuildError> {
        Ok(DeviceOrderShipment {
            tracking_carrier: self.tracking_carrier,
            tracking_number: self.tracking_number,
            expected_ship_at: self.expected_ship_at,
            dispatched_at: self.dispatched_at,
            delivered_at: self.delivered_at,
            canceled_at: self.canceled_at,
            cancel_reason: self.cancel_reason,
            tracking_url: self.tracking_url,
            events: self
                .events
                .ok_or_else(|| BuildError::missing_field("events"))?,
        })
    }
}
