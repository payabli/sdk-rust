pub use crate::prelude::*;

/// The order's status.
///
/// - `Placed`: The order was placed. A `PayNow` order stays `Placed` until
/// it's paid.
/// - `Paid`: The `PayNow` order was paid.
/// - `Initiated`: Payabli started fulfilling the order.
/// - `Dispatched`: Payabli shipped the order.
/// - `Delivered`: The order was delivered.
/// - `Canceled`: The order was canceled. This status is final.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum DeviceOrderStatus {
    Placed,
    Paid,
    Initiated,
    Dispatched,
    Delivered,
    Canceled,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for DeviceOrderStatus {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Placed => serializer.serialize_str("Placed"),
            Self::Paid => serializer.serialize_str("Paid"),
            Self::Initiated => serializer.serialize_str("Initiated"),
            Self::Dispatched => serializer.serialize_str("Dispatched"),
            Self::Delivered => serializer.serialize_str("Delivered"),
            Self::Canceled => serializer.serialize_str("Canceled"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for DeviceOrderStatus {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "Placed" => Ok(Self::Placed),
            "Paid" => Ok(Self::Paid),
            "Initiated" => Ok(Self::Initiated),
            "Dispatched" => Ok(Self::Dispatched),
            "Delivered" => Ok(Self::Delivered),
            "Canceled" => Ok(Self::Canceled),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for DeviceOrderStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Placed => write!(f, "Placed"),
            Self::Paid => write!(f, "Paid"),
            Self::Initiated => write!(f, "Initiated"),
            Self::Dispatched => write!(f, "Dispatched"),
            Self::Delivered => write!(f, "Delivered"),
            Self::Canceled => write!(f, "Canceled"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
