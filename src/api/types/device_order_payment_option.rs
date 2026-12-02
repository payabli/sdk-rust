pub use crate::prelude::*;

/// How the order is paid for. Defaults to `PayNow`.
///
/// - `PayNow`: The buyer pays by card. After you place the order, collect the
/// card with the embedded component and pay the order with
/// `POST /DeviceOrder/{orderNumber}/pay`.
///
/// Use `paymentOptions` in the catalog response to see which options are
/// available.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum DeviceOrderPaymentOption {
    PayNow,
}
impl fmt::Display for DeviceOrderPaymentOption {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::PayNow => "PayNow",
        };
        write!(f, "{}", s)
    }
}
