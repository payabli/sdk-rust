pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PayInSessionConfigAcceptedCardBrandsItem {
    Visa,
    Mastercard,
    Amex,
    Discover,
    Jcb,
    Diners,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PayInSessionConfigAcceptedCardBrandsItem {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Visa => serializer.serialize_str("Visa"),
            Self::Mastercard => serializer.serialize_str("Mastercard"),
            Self::Amex => serializer.serialize_str("Amex"),
            Self::Discover => serializer.serialize_str("Discover"),
            Self::Jcb => serializer.serialize_str("Jcb"),
            Self::Diners => serializer.serialize_str("Diners"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PayInSessionConfigAcceptedCardBrandsItem {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "Visa" => Ok(Self::Visa),
            "Mastercard" => Ok(Self::Mastercard),
            "Amex" => Ok(Self::Amex),
            "Discover" => Ok(Self::Discover),
            "Jcb" => Ok(Self::Jcb),
            "Diners" => Ok(Self::Diners),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PayInSessionConfigAcceptedCardBrandsItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Visa => write!(f, "Visa"),
            Self::Mastercard => write!(f, "Mastercard"),
            Self::Amex => write!(f, "Amex"),
            Self::Discover => write!(f, "Discover"),
            Self::Jcb => write!(f, "Jcb"),
            Self::Diners => write!(f, "Diners"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
