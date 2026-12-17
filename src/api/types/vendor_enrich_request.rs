pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct VendorEnrichRequest {
    /// ID of the vendor to enrich. Must be active and belong to the given entrypoint.
    #[serde(rename = "vendorId")]
    #[serde(default)]
    pub vendor_id: i64,
    /// Enrichment stages to run. Valid values are `invoice_scan` and `web_search`. Stages run in order: invoice scan first, then web search. If the vendor becomes payout-ready after invoice scan, web search is skipped.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<Vec<String>>,
    /// When `true` (the default), extracted data is automatically written to the vendor record. By default, only empty fields are populated. To replace existing values, set `overwriteExistingData` to `true`. When `false`, the vendor record isn't modified. In both cases, `enrichmentData` in the response contains the extracted results. Use `false` for UI flows where users review and confirm changes before applying them with the update vendor endpoint.
    ///
    /// Enrichment never writes the vendor's remit fields (`remitAddress1`, `remitAddress2`, `remitCity`, `remitState`, `remitZip`, `remitCountry`, and `RemitEmail`). Use the update vendor endpoint to set them.
    #[serde(rename = "applyEnrichmentData")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub apply_enrichment_data: Option<bool>,
    /// When `true` and `applyEnrichmentData` is `true`, enriched values replace the vendor's existing general address, phone, and email. When `false` (the default), enrichment only fills empty fields. Ignored when `applyEnrichmentData` is `false`.
    ///
    /// When `true`:
    /// - The address is replaced as a whole, and only when the enriched address is complete (street, city, state, and ZIP code). `Address1`, `City`, `State`, `Zip`, and `Country` are replaced together, and `Address2` is cleared. If the enriched address has no country, the existing country is cleared. An incomplete enriched address only fills empty fields.
    /// - When `scope` includes both `invoice_scan` and `web_search`, web search doesn't overwrite a field that the invoice scan wrote in the same request. If the invoice scan wrote any address field, web search doesn't change the address.
    /// - The requested stages run even if the vendor matches an enriched vendor in the Payabli vendor network, and they're billed like any other request. If none of the stages succeeds, the response returns the network data with `status` set to `completed_from_network`.
    #[serde(rename = "overwriteExistingData")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overwrite_existing_data: Option<bool>,
    /// When `true`, Payabli schedules an AI outreach call to the vendor if the enrichment stages return insufficient payment acceptance info. The call collects the vendor's preferred payment method and contact email. This is the third enrichment stage and is opt-in at the org level. See the schedule outreach call endpoint for behavior and requirements.
    #[serde(rename = "scheduleCallIfNeeded")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schedule_call_if_needed: Option<bool>,
    /// PDF invoice file, Base64-encoded. Required when `scope` includes `invoice_scan`.
    #[serde(rename = "invoiceFile")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice_file: Option<FileContent>,
    /// Bill ID to associate with this enrichment request.
    #[serde(rename = "billId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bill_id: Option<i64>,
    /// Payment method to apply if enrichment can't find payment details. Values are `check`, `ach`, or `card`.
    #[serde(rename = "fallbackMethod")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback_method: Option<String>,
}

impl VendorEnrichRequest {
    pub fn builder() -> VendorEnrichRequestBuilder {
        <VendorEnrichRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct VendorEnrichRequestBuilder {
    vendor_id: Option<i64>,
    scope: Option<Vec<String>>,
    apply_enrichment_data: Option<bool>,
    overwrite_existing_data: Option<bool>,
    schedule_call_if_needed: Option<bool>,
    invoice_file: Option<FileContent>,
    bill_id: Option<i64>,
    fallback_method: Option<String>,
}

impl VendorEnrichRequestBuilder {
    pub fn vendor_id(mut self, value: i64) -> Self {
        self.vendor_id = Some(value);
        self
    }

    pub fn scope(mut self, value: Vec<String>) -> Self {
        self.scope = Some(value);
        self
    }

    pub fn apply_enrichment_data(mut self, value: bool) -> Self {
        self.apply_enrichment_data = Some(value);
        self
    }

    pub fn overwrite_existing_data(mut self, value: bool) -> Self {
        self.overwrite_existing_data = Some(value);
        self
    }

    pub fn schedule_call_if_needed(mut self, value: bool) -> Self {
        self.schedule_call_if_needed = Some(value);
        self
    }

    pub fn invoice_file(mut self, value: FileContent) -> Self {
        self.invoice_file = Some(value);
        self
    }

    pub fn bill_id(mut self, value: i64) -> Self {
        self.bill_id = Some(value);
        self
    }

    pub fn fallback_method(mut self, value: impl Into<String>) -> Self {
        self.fallback_method = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`VendorEnrichRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`vendor_id`](VendorEnrichRequestBuilder::vendor_id)
    pub fn build(self) -> Result<VendorEnrichRequest, BuildError> {
        Ok(VendorEnrichRequest {
            vendor_id: self
                .vendor_id
                .ok_or_else(|| BuildError::missing_field("vendor_id"))?,
            scope: self.scope,
            apply_enrichment_data: self.apply_enrichment_data,
            overwrite_existing_data: self.overwrite_existing_data,
            schedule_call_if_needed: self.schedule_call_if_needed,
            invoice_file: self.invoice_file,
            bill_id: self.bill_id,
            fallback_method: self.fallback_method,
        })
    }
}
