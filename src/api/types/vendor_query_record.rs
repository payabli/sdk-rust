pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct VendorQueryRecord {
    #[serde(rename = "VendorNumber")]
    #[serde(default)]
    pub vendor_number: VendorNumber,
    #[serde(rename = "Name1")]
    #[serde(default)]
    pub name_1: String,
    #[serde(rename = "Name2")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_2: Option<String>,
    #[serde(rename = "EIN")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ein: Option<Ein>,
    #[serde(rename = "Phone")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    #[serde(rename = "Email")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<Email>,
    #[serde(rename = "RemitEmail")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remit_email: Option<RemitEmail>,
    /// The address.
    #[serde(rename = "Address1")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address_1: Option<String>,
    /// Additional line for the address.
    #[serde(rename = "Address2")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address_2: Option<String>,
    /// The city.
    #[serde(rename = "City")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// The state or province.
    #[serde(rename = "State")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    #[serde(rename = "Zip")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zip: Option<Zip>,
    #[serde(rename = "Country")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    #[serde(rename = "Mcc")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mcc: Option<Mcc>,
    #[serde(rename = "LocationCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location_code: Option<String>,
    #[serde(rename = "Issue1099")]
    #[serde(default)]
    pub issue_1099: Issue1099,
    /// Array of objects describing the vendor's contacts.
    #[serde(rename = "Contacts")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contacts: Option<Vec<ContactsResponse>>,
    #[serde(rename = "BillingData")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_data: Option<BillingDataResponse>,
    #[serde(rename = "PaymentMethod")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_method: Option<VendorPaymentMethodString>,
    #[serde(rename = "VendorStatus")]
    #[serde(default)]
    pub vendor_status: Vendorstatus,
    /// The name of the `VendorStatus`: `Inactive`, `Active`, or `Deleted`. Returns `null` for
    /// an unrecognized code.
    #[serde(rename = "VendorStatusLabel")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vendor_status_label: Option<String>,
    #[serde(rename = "VendorId")]
    #[serde(default)]
    pub vendor_id: Vendorid,
    #[serde(rename = "EnrollmentStatus")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enrollment_status: Option<EnrollmentStatus>,
    #[serde(rename = "Summary")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<VendorSummary>,
    #[serde(rename = "PaypointLegalname")]
    #[serde(default)]
    pub paypoint_legalname: Legalname,
    /// The paypoint's ID. This is different from the entryname.
    #[serde(rename = "PaypointId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paypoint_id: Option<i64>,
    #[serde(rename = "PaypointDbaname")]
    #[serde(default)]
    pub paypoint_dbaname: Dbaname,
    #[serde(rename = "PaypointEntryname")]
    #[serde(default)]
    pub paypoint_entryname: Entrypointfield,
    #[serde(rename = "ParentOrgName")]
    #[serde(default)]
    pub parent_org_name: OrgParentName,
    #[serde(rename = "ParentOrgId")]
    #[serde(default)]
    pub parent_org_id: OrgParentId,
    #[serde(rename = "CreatedDate")]
    #[serde(default)]
    pub created_date: CreatedAt,
    /// Date and time the vendor record was last updated. This includes enrichment runs that write data to the vendor, which set `LastUpdated` to the same time as `EnrichedAt`. Enrichment runs with `applyEnrichmentData` set to `false` don't change it.
    #[serde(rename = "LastUpdated")]
    #[serde(default)]
    pub last_updated: LastModified,
    #[serde(rename = "remitAddress1")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remit_address_1: Option<Remitaddress1>,
    #[serde(rename = "remitAddress2")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remit_address_2: Option<Remitaddress2>,
    #[serde(rename = "remitCity")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remit_city: Option<Remitcity>,
    #[serde(rename = "remitState")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remit_state: Option<Remitstate>,
    #[serde(rename = "remitZip")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remit_zip: Option<Remitzip>,
    #[serde(rename = "remitCountry")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remit_country: Option<Remitcountry>,
    #[serde(rename = "payeeName1")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payee_name_1: Option<PayeeName>,
    #[serde(rename = "payeeName2")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payee_name_2: Option<PayeeName>,
    #[serde(rename = "customField1")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_field_1: Option<String>,
    #[serde(rename = "customField2")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_field_2: Option<String>,
    #[serde(rename = "customerVendorAccount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub customer_vendor_account: Option<String>,
    #[serde(rename = "InternalReferenceId")]
    #[serde(default)]
    pub internal_reference_id: InternalReferenceId,
    /// URL for the vendor's online payment portal, if known. Populated by the vendor enrichment pipeline.
    #[serde(rename = "PaymentPortalUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_portal_url: Option<String>,
    /// Whether the vendor accepts card payments. Values are `yes`, `no`, or `unable to determine`. Populated by the vendor enrichment pipeline.
    #[serde(rename = "CardAccepted")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_accepted: Option<String>,
    /// Whether the vendor accepts ACH payments. Values are `yes`, `no`, or `unable to determine`. Populated by the vendor enrichment pipeline.
    #[serde(rename = "AchAccepted")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ach_accepted: Option<String>,
    /// Whether the vendor accepts check payments. Values are `yes`, `no`, or `unable to determine`. Populated by the vendor enrichment pipeline.
    #[serde(rename = "CheckAccepted")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check_accepted: Option<String>,
    /// Current enrichment state of the vendor. Values are `not_enriched`, `partially_enriched`, `fully_enriched`, or `fallback_applied`.
    #[serde(rename = "EnrichmentStatus")]
    #[serde(default)]
    pub enrichment_status: String,
    /// Which enrichment method resolved the vendor's payment acceptance info. Values are `invoice_scan`, `web_search`, `vendor_network`, or `manual`.
    #[serde(rename = "EnrichedBy")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enriched_by: Option<String>,
    /// When the vendor was last enriched (UTC).
    #[serde(rename = "EnrichedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::utc::option")]
    pub enriched_at: Option<DateTime<Utc>>,
    /// Identifier for the enrichment request that last updated this vendor.
    #[serde(rename = "EnrichmentId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enrichment_id: Option<String>,
    #[serde(rename = "additionalData")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_data: Option<AdditionalDataMap>,
    #[serde(rename = "externalPaypointID")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_paypoint_id: Option<ExternalPaypointId>,
    #[serde(rename = "StoredMethods")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stored_methods: Option<Vec<VendorStoredMethod>>,
    #[serde(rename = "VendorPortal")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vendor_portal: Option<VendorPortalAccess>,
}

impl VendorQueryRecord {
    pub fn builder() -> VendorQueryRecordBuilder {
        <VendorQueryRecordBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct VendorQueryRecordBuilder {
    vendor_number: Option<VendorNumber>,
    name_1: Option<String>,
    name_2: Option<String>,
    ein: Option<Ein>,
    phone: Option<String>,
    email: Option<Email>,
    remit_email: Option<RemitEmail>,
    address_1: Option<String>,
    address_2: Option<String>,
    city: Option<String>,
    state: Option<String>,
    zip: Option<Zip>,
    country: Option<String>,
    mcc: Option<Mcc>,
    location_code: Option<String>,
    issue_1099: Option<Issue1099>,
    contacts: Option<Vec<ContactsResponse>>,
    billing_data: Option<BillingDataResponse>,
    payment_method: Option<VendorPaymentMethodString>,
    vendor_status: Option<Vendorstatus>,
    vendor_status_label: Option<String>,
    vendor_id: Option<Vendorid>,
    enrollment_status: Option<EnrollmentStatus>,
    summary: Option<VendorSummary>,
    paypoint_legalname: Option<Legalname>,
    paypoint_id: Option<i64>,
    paypoint_dbaname: Option<Dbaname>,
    paypoint_entryname: Option<Entrypointfield>,
    parent_org_name: Option<OrgParentName>,
    parent_org_id: Option<OrgParentId>,
    created_date: Option<CreatedAt>,
    last_updated: Option<LastModified>,
    remit_address_1: Option<Remitaddress1>,
    remit_address_2: Option<Remitaddress2>,
    remit_city: Option<Remitcity>,
    remit_state: Option<Remitstate>,
    remit_zip: Option<Remitzip>,
    remit_country: Option<Remitcountry>,
    payee_name_1: Option<PayeeName>,
    payee_name_2: Option<PayeeName>,
    custom_field_1: Option<String>,
    custom_field_2: Option<String>,
    customer_vendor_account: Option<String>,
    internal_reference_id: Option<InternalReferenceId>,
    payment_portal_url: Option<String>,
    card_accepted: Option<String>,
    ach_accepted: Option<String>,
    check_accepted: Option<String>,
    enrichment_status: Option<String>,
    enriched_by: Option<String>,
    enriched_at: Option<DateTime<Utc>>,
    enrichment_id: Option<String>,
    additional_data: Option<AdditionalDataMap>,
    external_paypoint_id: Option<ExternalPaypointId>,
    stored_methods: Option<Vec<VendorStoredMethod>>,
    vendor_portal: Option<VendorPortalAccess>,
}

impl VendorQueryRecordBuilder {
    pub fn vendor_number(mut self, value: VendorNumber) -> Self {
        self.vendor_number = Some(value);
        self
    }

    pub fn name_1(mut self, value: impl Into<String>) -> Self {
        self.name_1 = Some(value.into());
        self
    }

    pub fn name_2(mut self, value: impl Into<String>) -> Self {
        self.name_2 = Some(value.into());
        self
    }

    pub fn ein(mut self, value: Ein) -> Self {
        self.ein = Some(value);
        self
    }

    pub fn phone(mut self, value: impl Into<String>) -> Self {
        self.phone = Some(value.into());
        self
    }

    pub fn email(mut self, value: Email) -> Self {
        self.email = Some(value);
        self
    }

    pub fn remit_email(mut self, value: RemitEmail) -> Self {
        self.remit_email = Some(value);
        self
    }

    pub fn address_1(mut self, value: impl Into<String>) -> Self {
        self.address_1 = Some(value.into());
        self
    }

    pub fn address_2(mut self, value: impl Into<String>) -> Self {
        self.address_2 = Some(value.into());
        self
    }

    pub fn city(mut self, value: impl Into<String>) -> Self {
        self.city = Some(value.into());
        self
    }

    pub fn state(mut self, value: impl Into<String>) -> Self {
        self.state = Some(value.into());
        self
    }

    pub fn zip(mut self, value: Zip) -> Self {
        self.zip = Some(value);
        self
    }

    pub fn country(mut self, value: impl Into<String>) -> Self {
        self.country = Some(value.into());
        self
    }

    pub fn mcc(mut self, value: Mcc) -> Self {
        self.mcc = Some(value);
        self
    }

    pub fn location_code(mut self, value: impl Into<String>) -> Self {
        self.location_code = Some(value.into());
        self
    }

    pub fn issue_1099(mut self, value: Issue1099) -> Self {
        self.issue_1099 = Some(value);
        self
    }

    pub fn contacts(mut self, value: Vec<ContactsResponse>) -> Self {
        self.contacts = Some(value);
        self
    }

    pub fn billing_data(mut self, value: BillingDataResponse) -> Self {
        self.billing_data = Some(value);
        self
    }

    pub fn payment_method(mut self, value: VendorPaymentMethodString) -> Self {
        self.payment_method = Some(value);
        self
    }

    pub fn vendor_status(mut self, value: Vendorstatus) -> Self {
        self.vendor_status = Some(value);
        self
    }

    pub fn vendor_status_label(mut self, value: impl Into<String>) -> Self {
        self.vendor_status_label = Some(value.into());
        self
    }

    pub fn vendor_id(mut self, value: Vendorid) -> Self {
        self.vendor_id = Some(value);
        self
    }

    pub fn enrollment_status(mut self, value: EnrollmentStatus) -> Self {
        self.enrollment_status = Some(value);
        self
    }

    pub fn summary(mut self, value: VendorSummary) -> Self {
        self.summary = Some(value);
        self
    }

    pub fn paypoint_legalname(mut self, value: Legalname) -> Self {
        self.paypoint_legalname = Some(value);
        self
    }

    pub fn paypoint_id(mut self, value: i64) -> Self {
        self.paypoint_id = Some(value);
        self
    }

    pub fn paypoint_dbaname(mut self, value: Dbaname) -> Self {
        self.paypoint_dbaname = Some(value);
        self
    }

    pub fn paypoint_entryname(mut self, value: Entrypointfield) -> Self {
        self.paypoint_entryname = Some(value);
        self
    }

    pub fn parent_org_name(mut self, value: OrgParentName) -> Self {
        self.parent_org_name = Some(value);
        self
    }

    pub fn parent_org_id(mut self, value: OrgParentId) -> Self {
        self.parent_org_id = Some(value);
        self
    }

    pub fn created_date(mut self, value: CreatedAt) -> Self {
        self.created_date = Some(value);
        self
    }

    pub fn last_updated(mut self, value: LastModified) -> Self {
        self.last_updated = Some(value);
        self
    }

    pub fn remit_address_1(mut self, value: Remitaddress1) -> Self {
        self.remit_address_1 = Some(value);
        self
    }

    pub fn remit_address_2(mut self, value: Remitaddress2) -> Self {
        self.remit_address_2 = Some(value);
        self
    }

    pub fn remit_city(mut self, value: Remitcity) -> Self {
        self.remit_city = Some(value);
        self
    }

    pub fn remit_state(mut self, value: Remitstate) -> Self {
        self.remit_state = Some(value);
        self
    }

    pub fn remit_zip(mut self, value: Remitzip) -> Self {
        self.remit_zip = Some(value);
        self
    }

    pub fn remit_country(mut self, value: Remitcountry) -> Self {
        self.remit_country = Some(value);
        self
    }

    pub fn payee_name_1(mut self, value: PayeeName) -> Self {
        self.payee_name_1 = Some(value);
        self
    }

    pub fn payee_name_2(mut self, value: PayeeName) -> Self {
        self.payee_name_2 = Some(value);
        self
    }

    pub fn custom_field_1(mut self, value: impl Into<String>) -> Self {
        self.custom_field_1 = Some(value.into());
        self
    }

    pub fn custom_field_2(mut self, value: impl Into<String>) -> Self {
        self.custom_field_2 = Some(value.into());
        self
    }

    pub fn customer_vendor_account(mut self, value: impl Into<String>) -> Self {
        self.customer_vendor_account = Some(value.into());
        self
    }

    pub fn internal_reference_id(mut self, value: InternalReferenceId) -> Self {
        self.internal_reference_id = Some(value);
        self
    }

    pub fn payment_portal_url(mut self, value: impl Into<String>) -> Self {
        self.payment_portal_url = Some(value.into());
        self
    }

    pub fn card_accepted(mut self, value: impl Into<String>) -> Self {
        self.card_accepted = Some(value.into());
        self
    }

    pub fn ach_accepted(mut self, value: impl Into<String>) -> Self {
        self.ach_accepted = Some(value.into());
        self
    }

    pub fn check_accepted(mut self, value: impl Into<String>) -> Self {
        self.check_accepted = Some(value.into());
        self
    }

    pub fn enrichment_status(mut self, value: impl Into<String>) -> Self {
        self.enrichment_status = Some(value.into());
        self
    }

    pub fn enriched_by(mut self, value: impl Into<String>) -> Self {
        self.enriched_by = Some(value.into());
        self
    }

    pub fn enriched_at(mut self, value: DateTime<Utc>) -> Self {
        self.enriched_at = Some(value);
        self
    }

    pub fn enrichment_id(mut self, value: impl Into<String>) -> Self {
        self.enrichment_id = Some(value.into());
        self
    }

    pub fn additional_data(mut self, value: AdditionalDataMap) -> Self {
        self.additional_data = Some(value);
        self
    }

    pub fn external_paypoint_id(mut self, value: ExternalPaypointId) -> Self {
        self.external_paypoint_id = Some(value);
        self
    }

    pub fn stored_methods(mut self, value: Vec<VendorStoredMethod>) -> Self {
        self.stored_methods = Some(value);
        self
    }

    pub fn vendor_portal(mut self, value: VendorPortalAccess) -> Self {
        self.vendor_portal = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`VendorQueryRecord`].
    /// This method will fail if any of the following fields are not set:
    /// - [`vendor_number`](VendorQueryRecordBuilder::vendor_number)
    /// - [`name_1`](VendorQueryRecordBuilder::name_1)
    /// - [`issue_1099`](VendorQueryRecordBuilder::issue_1099)
    /// - [`vendor_status`](VendorQueryRecordBuilder::vendor_status)
    /// - [`vendor_id`](VendorQueryRecordBuilder::vendor_id)
    /// - [`paypoint_legalname`](VendorQueryRecordBuilder::paypoint_legalname)
    /// - [`paypoint_dbaname`](VendorQueryRecordBuilder::paypoint_dbaname)
    /// - [`paypoint_entryname`](VendorQueryRecordBuilder::paypoint_entryname)
    /// - [`parent_org_name`](VendorQueryRecordBuilder::parent_org_name)
    /// - [`parent_org_id`](VendorQueryRecordBuilder::parent_org_id)
    /// - [`created_date`](VendorQueryRecordBuilder::created_date)
    /// - [`last_updated`](VendorQueryRecordBuilder::last_updated)
    /// - [`internal_reference_id`](VendorQueryRecordBuilder::internal_reference_id)
    /// - [`enrichment_status`](VendorQueryRecordBuilder::enrichment_status)
    pub fn build(self) -> Result<VendorQueryRecord, BuildError> {
        Ok(VendorQueryRecord {
            vendor_number: self
                .vendor_number
                .ok_or_else(|| BuildError::missing_field("vendor_number"))?,
            name_1: self
                .name_1
                .ok_or_else(|| BuildError::missing_field("name_1"))?,
            name_2: self.name_2,
            ein: self.ein,
            phone: self.phone,
            email: self.email,
            remit_email: self.remit_email,
            address_1: self.address_1,
            address_2: self.address_2,
            city: self.city,
            state: self.state,
            zip: self.zip,
            country: self.country,
            mcc: self.mcc,
            location_code: self.location_code,
            issue_1099: self
                .issue_1099
                .ok_or_else(|| BuildError::missing_field("issue_1099"))?,
            contacts: self.contacts,
            billing_data: self.billing_data,
            payment_method: self.payment_method,
            vendor_status: self
                .vendor_status
                .ok_or_else(|| BuildError::missing_field("vendor_status"))?,
            vendor_status_label: self.vendor_status_label,
            vendor_id: self
                .vendor_id
                .ok_or_else(|| BuildError::missing_field("vendor_id"))?,
            enrollment_status: self.enrollment_status,
            summary: self.summary,
            paypoint_legalname: self
                .paypoint_legalname
                .ok_or_else(|| BuildError::missing_field("paypoint_legalname"))?,
            paypoint_id: self.paypoint_id,
            paypoint_dbaname: self
                .paypoint_dbaname
                .ok_or_else(|| BuildError::missing_field("paypoint_dbaname"))?,
            paypoint_entryname: self
                .paypoint_entryname
                .ok_or_else(|| BuildError::missing_field("paypoint_entryname"))?,
            parent_org_name: self
                .parent_org_name
                .ok_or_else(|| BuildError::missing_field("parent_org_name"))?,
            parent_org_id: self
                .parent_org_id
                .ok_or_else(|| BuildError::missing_field("parent_org_id"))?,
            created_date: self
                .created_date
                .ok_or_else(|| BuildError::missing_field("created_date"))?,
            last_updated: self
                .last_updated
                .ok_or_else(|| BuildError::missing_field("last_updated"))?,
            remit_address_1: self.remit_address_1,
            remit_address_2: self.remit_address_2,
            remit_city: self.remit_city,
            remit_state: self.remit_state,
            remit_zip: self.remit_zip,
            remit_country: self.remit_country,
            payee_name_1: self.payee_name_1,
            payee_name_2: self.payee_name_2,
            custom_field_1: self.custom_field_1,
            custom_field_2: self.custom_field_2,
            customer_vendor_account: self.customer_vendor_account,
            internal_reference_id: self
                .internal_reference_id
                .ok_or_else(|| BuildError::missing_field("internal_reference_id"))?,
            payment_portal_url: self.payment_portal_url,
            card_accepted: self.card_accepted,
            ach_accepted: self.ach_accepted,
            check_accepted: self.check_accepted,
            enrichment_status: self
                .enrichment_status
                .ok_or_else(|| BuildError::missing_field("enrichment_status"))?,
            enriched_by: self.enriched_by,
            enriched_at: self.enriched_at,
            enrichment_id: self.enrichment_id,
            additional_data: self.additional_data,
            external_paypoint_id: self.external_paypoint_id,
            stored_methods: self.stored_methods,
            vendor_portal: self.vendor_portal,
        })
    }
}
