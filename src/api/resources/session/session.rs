use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct SessionClient {
    pub http_client: HttpClient,
}

impl SessionClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Initializes an embedded component session with the specified
    /// configuration. Call it from your server right before you show the
    /// component, then send the response's `data` object to your page
    /// unchanged and pass it to the components SDK. See the
    /// [Embedded components overview](/guides/embedded-components-overview)
    /// for the full architecture.
    ///
    /// # Arguments
    ///
    /// * `entry` - The entry name of the organization or paypoint that your API
    /// credentials belong to. This can differ from `entryPoint` in the
    /// request body, which identifies the paypoint that processes the
    /// payment.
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
    ///         .session
    ///         .init_session(
    ///             &"8cfec329267".to_string(),
    ///             &InitSessionRequest {
    ///                 components: vec![SessionComponent {
    ///                     key: None,
    ///                     r#type: SessionComponentType::Payin,
    ///                     config: PayInSessionConfig {
    ///                         operation: Some(PayInSessionConfigOperation::Pay),
    ///                         methods: Some(vec![
    ///                             PayInSessionConfigMethodsItem::Card,
    ///                             PayInSessionConfigMethodsItem::Ach,
    ///                         ]),
    ///                         payment_details: Some(PayInSessionPaymentDetails {
    ///                             total_amount: 25.0,
    ///                             currency: Some(PayInSessionPaymentDetailsCurrency::Usd),
    ///                             ..Default::default()
    ///                         }),
    ///                         customer_data: Some(PayInSessionCustomerData {
    ///                             first_name: Some("Jane".to_string()),
    ///                             last_name: Some("Doe".to_string()),
    ///                             customer_number: Some("C-90010".to_string()),
    ///                             ..Default::default()
    ///                         }),
    ///                         ..Default::default()
    ///                     },
    ///                 }],
    ///                 entry_point: Entrypointfield("8cfec329267".to_string()),
    ///                 allowed_parent_origins: vec!["https://checkout.example.com".to_string()],
    ///                 theme: None,
    ///                 metadata: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn init_session(
        &self,
        entry: &str,
        request: &InitSessionRequest,
        options: Option<RequestOptions>,
    ) -> Result<SessionInitResponse, ApiError> {
        let endpoint_auth_headers = self
            .http_client
            .resolve_endpoint_auth_headers(&options, &[&["BearerAuth"] as &[&str]])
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
                &format!("v2/{}/Session/init", entry),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
