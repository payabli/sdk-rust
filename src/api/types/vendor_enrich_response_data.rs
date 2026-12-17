pub use crate::prelude::*;

/// Enrichment result details.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct VendorEnrichResponseData {
    /// Unique identifier for this enrichment run. Format: `enrich-{vendorId}-{8-char hex}`.
    #[serde(rename = "enrichmentId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enrichment_id: Option<String>,
    /// Final enrichment status. Values are `completed` (vendor is payout-ready), `completed_from_network` (vendor was already enriched in the Payabli vendor network, no AI processing needed; with `overwriteExistingData`, the requested stages ran but none succeeded, so the response uses the network data), or `insufficient` (all stages ran but the vendor still lacks sufficient payment data).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Stages that ran successfully. A stage is only listed here if it returned a successful response. Failed stages are excluded.
    #[serde(rename = "stagesTriggered")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stages_triggered: Option<Vec<String>>,
    /// `true` if the vendor now has sufficient payment data to process a payout (ACH, card email, or check remit address).
    #[serde(rename = "vendorPayoutReady")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vendor_payout_ready: Option<bool>,
    /// Raw extraction results from the enrichment stages that ran.
    #[serde(rename = "enrichmentData")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enrichment_data: Option<VendorEnrichmentData>,
    /// Vendor fields that this run wrote to the vendor record. Possible values are `Address1`, `Address2`, `City`, `State`, `Zip`, `Country`, `Phone`, and `Email`. A field written by any stage of the run appears only here, not in `fieldsSkipped`.
    ///
    /// `null` when the run didn't apply data: when `applyEnrichmentData` is `false`, or when `status` is `completed_from_network`.
    #[serde(rename = "fieldsUpdated")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields_updated: Option<Vec<String>>,
    /// Vendor fields where enrichment found a different value but didn't write it. This happens when the field already had a value and `overwriteExistingData` was `false`, when the enriched address was incomplete, or when the invoice scan in the same run wrote the field. Uses the same values as `fieldsUpdated`.
    ///
    /// An enriched value that matches the value on file appears in neither list. Matching ignores case and surrounding spaces, and phone numbers match when their digits match. `null` in the same cases as `fieldsUpdated`.
    #[serde(rename = "fieldsSkipped")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields_skipped: Option<Vec<String>>,
}

impl VendorEnrichResponseData {
    pub fn builder() -> VendorEnrichResponseDataBuilder {
        <VendorEnrichResponseDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct VendorEnrichResponseDataBuilder {
    enrichment_id: Option<String>,
    status: Option<String>,
    stages_triggered: Option<Vec<String>>,
    vendor_payout_ready: Option<bool>,
    enrichment_data: Option<VendorEnrichmentData>,
    fields_updated: Option<Vec<String>>,
    fields_skipped: Option<Vec<String>>,
}

impl VendorEnrichResponseDataBuilder {
    pub fn enrichment_id(mut self, value: impl Into<String>) -> Self {
        self.enrichment_id = Some(value.into());
        self
    }

    pub fn status(mut self, value: impl Into<String>) -> Self {
        self.status = Some(value.into());
        self
    }

    pub fn stages_triggered(mut self, value: Vec<String>) -> Self {
        self.stages_triggered = Some(value);
        self
    }

    pub fn vendor_payout_ready(mut self, value: bool) -> Self {
        self.vendor_payout_ready = Some(value);
        self
    }

    pub fn enrichment_data(mut self, value: VendorEnrichmentData) -> Self {
        self.enrichment_data = Some(value);
        self
    }

    pub fn fields_updated(mut self, value: Vec<String>) -> Self {
        self.fields_updated = Some(value);
        self
    }

    pub fn fields_skipped(mut self, value: Vec<String>) -> Self {
        self.fields_skipped = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`VendorEnrichResponseData`].
    pub fn build(self) -> Result<VendorEnrichResponseData, BuildError> {
        Ok(VendorEnrichResponseData {
            enrichment_id: self.enrichment_id,
            status: self.status,
            stages_triggered: self.stages_triggered,
            vendor_payout_ready: self.vendor_payout_ready,
            enrichment_data: self.enrichment_data,
            fields_updated: self.fields_updated,
            fields_skipped: self.fields_skipped,
        })
    }
}
