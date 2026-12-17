use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct GhostCardClient {
    pub http_client: HttpClient,
}

impl GhostCardClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Creates a ghost card, a multi-use virtual debit card issued to a vendor for recurring or discretionary spend.
    ///
    /// Unlike single-use virtual cards issued as part of a payout transaction, ghost cards aren't tied to a specific payout. They're issued directly to a vendor and can be reused up to a configurable number of times within the card's spending limits.
    ///
    /// Only one ghost card can exist per vendor per paypoint. If the vendor already has an active or inactive card (a paused card is inactive), the request fails with error `7067`. To issue a new card to the same vendor, cancel the existing card first. Canceled and expired cards don't count toward this limit. See [Cancel ghost card](/developers/api-reference/cards/cancel-ghost-card).
    ///
    /// # Arguments
    ///
    /// * `entry` - The entity's entrypoint identifier. [Learn more](/developers/api-reference/api-overview#entrypoint-vs-entry)
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use payabli_api::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         ..Default::default()
    ///     };
    ///     let client = ApiClient::new(config).expect("Failed to build client");
    ///     client
    ///         .ghost_card
    ///         .create_ghost_card(
    ///             &Entry("8cfec329267".to_string()),
    ///             &CreateGhostCardRequestBody {
    ///                 vendor_id: 456,
    ///                 expense_limit: 500.0,
    ///                 amount: 500.0,
    ///                 max_number_of_uses: 3,
    ///                 exact_amount: false,
    ///                 expense_limit_period: "monthly".to_string(),
    ///                 billing_cycle: "monthly".to_string(),
    ///                 billing_cycle_day: "1".to_string(),
    ///                 daily_transaction_count: 5,
    ///                 daily_amount_limit: 200.0,
    ///                 transaction_amount_limit: 100,
    ///                 mcc: Some("5411".to_string()),
    ///                 tcc: Some("R".to_string()),
    ///                 misc_1: Some("PO-98765".to_string()),
    ///                 misc_2: Some("Dept-Finance".to_string()),
    ///                 expiration_date: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create_ghost_card(
        &self,
        entry: &Entry,
        request: &CreateGhostCardRequestBody,
        options: Option<RequestOptions>,
    ) -> Result<CreateGhostCardResponse, ApiError> {
        let endpoint_auth_headers = self
            .http_client
            .resolve_endpoint_auth_headers(
                &options,
                &[&["BearerAuth"] as &[&str], &["APIKeyAuth"] as &[&str]],
            )
            .await?;
        let options = {
            let mut o = options.unwrap_or_default();
            for (header_key, header_value) in endpoint_auth_headers {
                o.additional_headers.insert(header_key, header_value);
            }
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::POST,
                &format!("MoneyOutCard/GhostCard/{}", entry.0),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Cancels a ghost card. This is always a soft delete: Payabli keeps the card record, including its transaction history.
    ///
    /// Canceling a ghost card frees the vendor's slot, so you can issue a new ghost card to the same vendor. A card canceled with this endpoint can't be used, reactivated, or canceled again.
    ///
    /// Requires the `vcard_delete` permission.
    ///
    /// # Arguments
    ///
    /// * `card_token` - Token that identifies the ghost card to cancel. This is the `ReferenceId` returned when the card was created.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use payabli_api::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         ..Default::default()
    ///     };
    ///     let client = ApiClient::new(config).expect("Failed to build client");
    ///     client
    ///         .ghost_card
    ///         .delete_ghost_card(&"gc_abc123def456".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn delete_ghost_card(
        &self,
        card_token: &str,
        options: Option<RequestOptions>,
    ) -> Result<DeleteGhostCardResponse, ApiError> {
        let endpoint_auth_headers = self
            .http_client
            .resolve_endpoint_auth_headers(
                &options,
                &[&["BearerAuth"] as &[&str], &["APIKeyAuth"] as &[&str]],
            )
            .await?;
        let options = {
            let mut o = options.unwrap_or_default();
            for (header_key, header_value) in endpoint_auth_headers {
                o.additional_headers.insert(header_key, header_value);
            }
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("MoneyOutCard/GhostCard/{}", card_token),
                None,
                None,
                options,
            )
            .await
    }

    /// Updates the status of a virtual card or a ghost card under a paypoint. For a ghost card, use
    /// this endpoint to pause (`Inactive`), unpause (`Active`), or cancel (`Cancelled`) the card.
    /// The card must belong to the paypoint in `entry`.
    ///
    /// # Arguments
    ///
    /// * `entry` - The entity's entrypoint identifier. [Learn more](/developers/api-reference/api-overview#entrypoint-vs-entry)
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use payabli_api::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         ..Default::default()
    ///     };
    ///     let client = ApiClient::new(config).expect("Failed to build client");
    ///     client
    ///         .ghost_card
    ///         .update_card(
    ///             &Entry("8cfec329267".to_string()),
    ///             &UpdateCardRequestBody {
    ///                 card_token: "gc_abc123def456".to_string(),
    ///                 status: Some(CardStatus::Inactive),
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update_card(
        &self,
        entry: &Entry,
        request: &UpdateCardRequestBody,
        options: Option<RequestOptions>,
    ) -> Result<PayabliApiResponse, ApiError> {
        let endpoint_auth_headers = self
            .http_client
            .resolve_endpoint_auth_headers(
                &options,
                &[&["BearerAuth"] as &[&str], &["APIKeyAuth"] as &[&str]],
            )
            .await?;
        let options = {
            let mut o = options.unwrap_or_default();
            for (header_key, header_value) in endpoint_auth_headers {
                o.additional_headers.insert(header_key, header_value);
            }
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!("MoneyOutCard/card/{}", entry.0),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
