pub use crate::prelude::*;

/// Whether the saved payment method belongs to a customer.
///
/// - `customer`: links the payment method to the customer in
/// `customerData`, which is required.
/// - `anonymous`: saves the payment method without a customer.
/// `customerData` isn't allowed.
///
/// Apple Pay and Google Pay require `customer`.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PayInSessionTokenizationCustomerMode {
    Anonymous,
    Customer,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PayInSessionTokenizationCustomerMode {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Anonymous => serializer.serialize_str("anonymous"),
            Self::Customer => serializer.serialize_str("customer"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PayInSessionTokenizationCustomerMode {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "anonymous" => Ok(Self::Anonymous),
            "customer" => Ok(Self::Customer),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PayInSessionTokenizationCustomerMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Anonymous => write!(f, "anonymous"),
            Self::Customer => write!(f, "customer"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
