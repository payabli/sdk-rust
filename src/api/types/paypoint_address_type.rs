pub use crate::prelude::*;

/// The role of a location's own address. `physical` is the address where
/// the location operates, its doing business as (DBA) address. When a
/// location doesn't have a `mailing` address, Payabli uses its location
/// address as the mailing address. A location can't have a `legal`
/// address, because the legal address belongs to the business.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PaypointAddressType {
    Physical,
    Billing,
    Mailing,
    Shipping,
    Remittance,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PaypointAddressType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Physical => serializer.serialize_str("physical"),
            Self::Billing => serializer.serialize_str("billing"),
            Self::Mailing => serializer.serialize_str("mailing"),
            Self::Shipping => serializer.serialize_str("shipping"),
            Self::Remittance => serializer.serialize_str("remittance"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PaypointAddressType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "physical" => Ok(Self::Physical),
            "billing" => Ok(Self::Billing),
            "mailing" => Ok(Self::Mailing),
            "shipping" => Ok(Self::Shipping),
            "remittance" => Ok(Self::Remittance),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PaypointAddressType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Physical => write!(f, "physical"),
            Self::Billing => write!(f, "billing"),
            Self::Mailing => write!(f, "mailing"),
            Self::Shipping => write!(f, "shipping"),
            Self::Remittance => write!(f, "remittance"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
