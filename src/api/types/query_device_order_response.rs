pub use crate::prelude::*;

/// Response body for queries about device orders.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct QueryDeviceOrderResponse {
    #[serde(rename = "Summary")]
    #[serde(default)]
    pub summary: QuerySummary,
    #[serde(rename = "Records")]
    #[serde(default)]
    pub records: Vec<DeviceOrderQueryRecord>,
}

impl QueryDeviceOrderResponse {
    pub fn builder() -> QueryDeviceOrderResponseBuilder {
        <QueryDeviceOrderResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryDeviceOrderResponseBuilder {
    summary: Option<QuerySummary>,
    records: Option<Vec<DeviceOrderQueryRecord>>,
}

impl QueryDeviceOrderResponseBuilder {
    pub fn summary(mut self, value: QuerySummary) -> Self {
        self.summary = Some(value);
        self
    }

    pub fn records(mut self, value: Vec<DeviceOrderQueryRecord>) -> Self {
        self.records = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryDeviceOrderResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`summary`](QueryDeviceOrderResponseBuilder::summary)
    /// - [`records`](QueryDeviceOrderResponseBuilder::records)
    pub fn build(self) -> Result<QueryDeviceOrderResponse, BuildError> {
        Ok(QueryDeviceOrderResponse {
            summary: self
                .summary
                .ok_or_else(|| BuildError::missing_field("summary"))?,
            records: self
                .records
                .ok_or_else(|| BuildError::missing_field("records"))?,
        })
    }
}
