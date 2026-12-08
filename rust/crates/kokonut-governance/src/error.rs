use std::fmt;

/// Closed governance failures.
///
/// These stay domain errors. The canister boundary decides later which ones map
/// to `NotFound`, `Unauthorized` or invalid input, without learning anything
/// from a caller-supplied error string.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GovernanceError {
    InvalidInput(String),
    InvalidTransition {
        from: &'static str,
        to: &'static str,
    },
    Unauthorized,
    SelfAssignmentApproval,
    InactiveRoleOrCircle,
    AssigneeRecused,
}

impl GovernanceError {
    pub fn message(&self) -> String {
        match self {
            Self::InvalidInput(message) => message.clone(),
            Self::InvalidTransition { from, to } => {
                format!("governance transition from {from} to {to} is not allowed")
            }
            Self::Unauthorized => {
                "the caller is not authorized for this governance action".to_owned()
            }
            Self::SelfAssignmentApproval => {
                "the assignee cannot approve their own role assignment".to_owned()
            }
            Self::InactiveRoleOrCircle => {
                "an active assignment requires an active role and circle".to_owned()
            }
            Self::AssigneeRecused => "a recused party cannot hold an active assignment".to_owned(),
        }
    }
}

impl fmt::Display for GovernanceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message())
    }
}

impl std::error::Error for GovernanceError {}
