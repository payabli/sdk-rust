pub use crate::prelude::*;

/// Query parameters for ListDeviceOrdersOrg
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ListDeviceOrdersOrgQueryRequest {
    /// Export format for file downloads. When specified, returns data as a file instead of JSON.
    #[serde(rename = "exportFormat")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub export_format: Option<ExportFormat>,
    /// The number of records to skip before starting to collect the result set.
    #[serde(rename = "fromRecord")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_record: Option<i64>,
    /// Max number of records to return for the query. Use `0` or negative value to return all records.
    #[serde(rename = "limitRecord")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit_record: Option<i64>,
    /// Collection of field names, conditions, and values used to filter
    /// the query.
    ///
    /// <Info>
    /// **You must remove `parameters=` from the request before you send it, otherwise Payabli will ignore the filters.**
    ///
    /// Because of a technical limitation, you can't make a request that includes filters from the API console on this page. The response won't be filtered. Instead, copy the request, remove `parameters=` and run the request in a different client, for example:
    ///
    /// --url https://api-sandbox.payabli.com/api/Query/deviceOrders/org/900123?parameters=status(in)=Paid|Dispatched&limitRecord=20
    ///
    /// should become:
    ///
    /// --url https://api-sandbox.payabli.com/api/Query/deviceOrders/org/900123?status(in)=Paid|Dispatched&limitRecord=20
    /// </Info>
    ///
    /// See [Filters and Conditions
    /// Reference](/developers/developer-guides/pay-ops-reporting-engine-overview#filters-and-conditions-reference)
    /// for more information.
    ///
    /// **Accepted field names:**
    ///
    /// - `status` (eq, ne, ct, nct, in, nin)
    ///
    /// - `paymentStatus` (eq, ne, ct, nct, in, nin)
    ///
    /// - `orderNumber` (eq, ne, ct, nct, in, nin)
    ///
    /// - `organizationId` (eq, ne, gt, ge, lt, le, in, nin)
    ///
    /// - `paypointId` (eq, ne, gt, ge, lt, le, in, nin)
    ///
    /// - `organizationName` (eq, ne, ct, nct, in, nin)
    ///
    /// - `paypointName` (eq, ne, ct, nct, in, nin)
    ///
    /// - `entryName` (eq, ne, ct, nct, in, nin)
    ///
    /// - `trackingNumber` (eq, ne, ct, nct, in, nin)
    ///
    /// - `orderDate` (gt, ge, lt, le, eq, ne)
    ///
    /// - `deliveredAt` (gt, ge, lt, le, eq, ne)
    ///
    /// - `total` (eq, ne, gt, ge, lt, le, in, nin)
    ///
    /// **Accepted comparison operators:**
    ///
    /// - `eq` or empty => equal
    ///
    /// - `gt` => greater than
    ///
    /// - `ge` => greater or equal
    ///
    /// - `lt` => less than
    ///
    /// - `le` => less or equal
    ///
    /// - `ne` => not equal
    ///
    /// - `ct` => contains
    ///
    /// - `nct` => not contains
    ///
    /// - `in` => inside array
    ///
    /// - `nin` => not inside array
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameters: Option<HashMap<String, Option<String>>>,
    /// The field name to use for sorting results. Use `desc(field_name)` to sort descending by `field_name`, and use `asc(field_name)` to sort ascending by `field_name`. Defaults to `desc(orderDate)`, newest orders first.
    #[serde(rename = "sortBy")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_by: Option<String>,
}

impl ListDeviceOrdersOrgQueryRequest {
    pub fn builder() -> ListDeviceOrdersOrgQueryRequestBuilder {
        <ListDeviceOrdersOrgQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListDeviceOrdersOrgQueryRequestBuilder {
    export_format: Option<ExportFormat>,
    from_record: Option<i64>,
    limit_record: Option<i64>,
    parameters: Option<HashMap<String, Option<String>>>,
    sort_by: Option<String>,
}

impl ListDeviceOrdersOrgQueryRequestBuilder {
    pub fn export_format(mut self, value: ExportFormat) -> Self {
        self.export_format = Some(value);
        self
    }

    pub fn from_record(mut self, value: i64) -> Self {
        self.from_record = Some(value);
        self
    }

    pub fn limit_record(mut self, value: i64) -> Self {
        self.limit_record = Some(value);
        self
    }

    pub fn parameters(mut self, value: HashMap<String, Option<String>>) -> Self {
        self.parameters = Some(value);
        self
    }

    pub fn sort_by(mut self, value: impl Into<String>) -> Self {
        self.sort_by = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ListDeviceOrdersOrgQueryRequest`].
    pub fn build(self) -> Result<ListDeviceOrdersOrgQueryRequest, BuildError> {
        Ok(ListDeviceOrdersOrgQueryRequest {
            export_format: self.export_format,
            from_record: self.from_record,
            limit_record: self.limit_record,
            parameters: self.parameters,
            sort_by: self.sort_by,
        })
    }
}
