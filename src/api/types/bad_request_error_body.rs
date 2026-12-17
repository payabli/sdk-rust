pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum BadRequestErrorBody {
    SessionInitResponse(SessionInitResponse),

    SessionValidationProblem(SessionValidationProblem),
}

impl BadRequestErrorBody {
    pub fn is_session_init_response(&self) -> bool {
        matches!(self, Self::SessionInitResponse(_))
    }

    pub fn is_session_validation_problem(&self) -> bool {
        matches!(self, Self::SessionValidationProblem(_))
    }

    pub fn as_session_init_response(&self) -> Option<&SessionInitResponse> {
        match self {
            Self::SessionInitResponse(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_session_init_response(self) -> Option<SessionInitResponse> {
        match self {
            Self::SessionInitResponse(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_session_validation_problem(&self) -> Option<&SessionValidationProblem> {
        match self {
            Self::SessionValidationProblem(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_session_validation_problem(self) -> Option<SessionValidationProblem> {
        match self {
            Self::SessionValidationProblem(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for BadRequestErrorBody {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SessionInitResponse(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::SessionValidationProblem(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
