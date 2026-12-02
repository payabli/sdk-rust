pub use crate::prelude::*;

/// Where the order's payment stands.
///
/// - `Pending`: The `PayNow` order isn't paid yet.
/// - `Paid`: The order was charged.
/// - `Voided`: The paid order was canceled before the payment settled.
/// - `Refunded`: The paid order was canceled after the payment settled.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum DeviceOrderPaymentStatus {
    Pending,
    Paid,
    Voided,
    Refunded,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for DeviceOrderPaymentStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Pending => serializer.serialize_str("Pending"),
            Self::Paid => serializer.serialize_str("Paid"),
            Self::Voided => serializer.serialize_str("Voided"),
            Self::Refunded => serializer.serialize_str("Refunded"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for DeviceOrderPaymentStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "Pending" => Ok(Self::Pending),
            "Paid" => Ok(Self::Paid),
            "Voided" => Ok(Self::Voided),
            "Refunded" => Ok(Self::Refunded),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for DeviceOrderPaymentStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Pending => write!(f, "Pending"),
            Self::Paid => write!(f, "Paid"),
            Self::Voided => write!(f, "Voided"),
            Self::Refunded => write!(f, "Refunded"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
