use std::fmt;

use crate::model::FormulaId;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MetricError {
    UnknownFormula {
        metric_key: String,
        version: u32,
    },
    InactiveFormula {
        metric_key: String,
        version: u32,
    },
    FormulaMismatch {
        expected: FormulaId,
        actual: FormulaId,
    },
    InvalidInput(String),
    Overflow,
    Serialization,
}

impl fmt::Display for MetricError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownFormula {
                metric_key,
                version,
            } => write!(
                formatter,
                "no metric formula is registered for {metric_key} version {version}"
            ),
            Self::InactiveFormula {
                metric_key,
                version,
            } => write!(
                formatter,
                "metric formula {metric_key} version {version} is inactive"
            ),
            Self::FormulaMismatch { expected, actual } => write!(
                formatter,
                "input is for {actual:?}, but the registered formula is {expected:?}"
            ),
            Self::InvalidInput(message) => formatter.write_str(message),
            Self::Overflow => formatter.write_str("metric arithmetic overflow"),
            Self::Serialization => {
                formatter.write_str("metric input could not be canonically encoded")
            }
        }
    }
}

impl std::error::Error for MetricError {}
