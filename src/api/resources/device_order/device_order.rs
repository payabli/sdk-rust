use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct DeviceOrderClient {
    pub http_client: HttpClient,
}

impl DeviceOrderClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Checks whether device ordering is enabled for an organization or
    /// paypoint. Call this first, and hide device ordering from your users
    /// when `enabled` is `false`.
    ///
    /// This endpoint always returns `200`. If you aren't authorized for the
    /// entry, it returns `false`, so you can't use it to check whether an
    /// entry exists.
    ///
    /// This endpoint requires one of the `deviceorder_read` or `pos_read` permissions.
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
    ///         .device_order
    ///         .get_device_ordering_enabled(&Entry("8cfec329267".to_string()), None)
    ///         .await;
    /// }
    /// ```
    pub async fn get_device_ordering_enabled(
        &self,
        entry: &Entry,
        options: Option<RequestOptions>,
    ) -> Result<DeviceOrderEnabledResponse, ApiError> {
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
                Method::GET,
                &format!("DeviceOrder/enabled/{}", entry.0),
                None,
                None,
                options,
            )
            .await
    }

    /// Returns the devices you can order, the available payment options, the
    /// shipping carriers Payabli uses, and the URL of the terms the buyer must
    /// accept before you submit an order.
    ///
    /// This endpoint requires the `deviceorder_read` permission.
    ///
    /// # Arguments
    ///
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
    ///     client.device_order.get_device_order_catalog(None).await;
    /// }
    /// ```
    pub async fn get_device_order_catalog(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<DeviceOrderCatalogResponse, ApiError> {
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
            .execute_request(Method::GET, "DeviceOrder/catalog", None, None, options)
            .await
    }

    /// Returns the organizations and paypoints you can order devices for.
    /// Partners see their own organizations and everything beneath them.
    ///
    /// This endpoint requires the `deviceorder_read` permission.
    ///
    /// # Arguments
    ///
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
    ///     client.device_order.get_device_order_recipients(None).await;
    /// }
    /// ```
    pub async fn get_device_order_recipients(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<DeviceOrderRecipientsResponse, ApiError> {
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
            .execute_request(Method::GET, "DeviceOrder/recipients", None, None, options)
            .await
    }

    /// Places a device order. Payabli prices every line from the device
    /// catalog, so the request carries no amounts and no card data.
    ///
    /// After you place the order, its `payment.paymentStatus` is `Pending`.
    /// Collect the card with the embedded component and pay for the order
    /// with `POST /DeviceOrder/{orderNumber}/pay`.
    ///
    /// This endpoint requires an `Idempotency-Key` header. If you send the
    /// same key again, Payabli returns the original order instead of creating
    /// a new one.
    ///
    /// This endpoint requires the `deviceorder_create` permission.
    ///
    /// # Arguments
    ///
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
    ///         .device_order
    ///         .submit_device_order(
    ///             &SubmitDeviceOrderRequest {
    ///                 entry_name: Some("8cfec329267".to_string()),
    ///                 lines: vec![DeviceOrderLine {
    ///                     device_profile_id: 67,
    ///                     quantity: 1,
    ///                     ..Default::default()
    ///                 }],
    ///                 bill_to: DeviceOrderAddress {
    ///                     line_1: "123 Main St".to_string(),
    ///                     city: "Austin".to_string(),
    ///                     state: "TX".to_string(),
    ///                     zip: "78701".to_string(),
    ///                     country: Some("US".to_string()),
    ///                     ..Default::default()
    ///                 },
    ///                 ship_to: DeviceOrderAddress {
    ///                     line_1: "123 Main St".to_string(),
    ///                     city: "Austin".to_string(),
    ///                     state: "TX".to_string(),
    ///                     zip: "78701".to_string(),
    ///                     country: Some("US".to_string()),
    ///                     ..Default::default()
    ///                 },
    ///                 contact_name: Some("Jordan Smith".to_string()),
    ///                 contact_email: "jordan.smith@example.com".to_string(),
    ///                 contact_phone: Some("5555550100".to_string()),
    ///                 payment_option: Some(DeviceOrderPaymentOption::PayNow),
    ///                 terms_accepted: true,
    ///                 pay_inline: Some(true),
    ///                 organization_id: None,
    ///             },
    ///             Some(
    ///                 RequestOptions::new()
    ///                     .additional_header("Idempotency-Key", "a3f1c9e2-order-2026-10-16"),
    ///             ),
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_device_order(
        &self,
        request: &SubmitDeviceOrderRequest,
        options: Option<RequestOptions>,
    ) -> Result<DeviceOrderResponse, ApiError> {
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
                "DeviceOrder",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Returns a device order, including its lines, payment details,
    /// shipment tracking, and history.
    ///
    /// Every order response includes `allowedNextStates`, the statuses you can
    /// move the order to from its current status. Use it to decide what to
    /// show your users, instead of building the order lifecycle into your code.
    ///
    /// This endpoint requires the `deviceorder_read` permission.
    ///
    /// # Arguments
    ///
    /// * `order_number` - The order number.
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
    ///         .device_order
    ///         .get_device_order(&"DO-000035".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn get_device_order(
        &self,
        order_number: &str,
        options: Option<RequestOptions>,
    ) -> Result<DeviceOrderResponse, ApiError> {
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
                Method::GET,
                &format!("DeviceOrder/{}", order_number),
                None,
                None,
                options,
            )
            .await
    }

    /// Pays a `PayNow` order by card. First, load the embedded component with
    /// your own public token and `temporaryToken: true` to collect the card.
    /// Then send the temporary token ID it returns as `storedMethodId`. This
    /// endpoint accepts cards only.
    ///
    /// A temporary token can be used only once, even when the card is
    /// declined. If the card is declined, this endpoint returns `402` and the
    /// order isn't affected. Tokenize the card again and call this endpoint
    /// with the new ID. Don't place the order again.
    ///
    /// This endpoint requires the `deviceorder_create` permission.
    ///
    /// # Arguments
    ///
    /// * `order_number` - The order number.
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
    ///         .device_order
    ///         .pay_device_order(
    ///             &"DO-000035".to_string(),
    ///             &PayDeviceOrderRequest {
    ///                 stored_method_id: "5084e643-a817-438c-adce-aed156326aae-854468".to_string(),
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn pay_device_order(
        &self,
        order_number: &str,
        request: &PayDeviceOrderRequest,
        options: Option<RequestOptions>,
    ) -> Result<DeviceOrderResponse, ApiError> {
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
                &format!("DeviceOrder/{}/pay", order_number),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Cancels a device order that's still `Placed`, meaning it isn't paid
    /// yet. For any other status, this endpoint returns `409`.
    ///
    /// To cancel an order that's already paid, contact Payabli. Payabli
    /// reverses the charge before it cancels a paid order. If Payabli can't
    /// reverse the charge, the order stays `Paid`.
    ///
    /// This endpoint requires the `deviceorder_update` permission.
    ///
    /// # Arguments
    ///
    /// * `order_number` - The order number.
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
    ///         .device_order
    ///         .cancel_device_order(
    ///             &"DO-000036".to_string(),
    ///             &CancelDeviceOrderRequest {
    ///                 reason: Some("Ordered the wrong device".to_string()),
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn cancel_device_order(
        &self,
        order_number: &str,
        request: &CancelDeviceOrderRequest,
        options: Option<RequestOptions>,
    ) -> Result<DeviceOrderResponse, ApiError> {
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
                &format!("DeviceOrder/{}/cancel", order_number),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
