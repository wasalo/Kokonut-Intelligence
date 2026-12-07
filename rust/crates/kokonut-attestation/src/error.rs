use std::fmt;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AttestationError {
    InvalidInput(String),
    Serialization,
}

impl AttestationError {
    pub fn message(&self) -> String {
        match self {
            Self::InvalidInput(message) => message.clone(),
            Self::Serialization => "attestation serialization failed".to_owned(),
        }
    }
}

impl fmt::Display for AttestationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message())
    }
}

impl std::error::Error for AttestationError {}
