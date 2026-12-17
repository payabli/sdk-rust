pub use crate::prelude::*;

/// The action the component performs with the payment method it
/// collects. Defaults to `pay`.
///
/// - `pay` runs a sale.
/// - `auth` authorizes a payment without capturing it.
/// - `tokenize` saves the payment method without running a transaction.
/// - `autopay` creates a recurring payment (subscription) with a wallet.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PayInSessionConfigOperation {
    Pay,
    Auth,
    Tokenize,
    Autopay,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PayInSessionConfigOperation {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Pay => serializer.serialize_str("pay"),
            Self::Auth => serializer.serialize_str("auth"),
            Self::Tokenize => serializer.serialize_str("tokenize"),
            Self::Autopay => serializer.serialize_str("autopay"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PayInSessionConfigOperation {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "pay" => Ok(Self::Pay),
            "auth" => Ok(Self::Auth),
            "tokenize" => Ok(Self::Tokenize),
            "autopay" => Ok(Self::Autopay),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PayInSessionConfigOperation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Pay => write!(f, "pay"),
            Self::Auth => write!(f, "auth"),
            Self::Tokenize => write!(f, "tokenize"),
            Self::Autopay => write!(f, "autopay"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
