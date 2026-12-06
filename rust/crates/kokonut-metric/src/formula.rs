use crate::error::MetricError;
use crate::model::{
    ComputationRun, FirstTimeThroughYieldInput, FormulaId, FormulaSpec, FormulaVersion,
    LossRateInput, MetricInput, MetricInputPayload, MetricUnit, MetricValue, PERCENT_SCALE,
    PERCENT_SCALE_FACTOR,
};

pub const FORMULA_SPECS: &[FormulaSpec] = &[
    FormulaSpec {
        metric_key: "loss_rate_pct",
        version: 1,
        formula: FormulaId::LossRatePct,
        display_name: "Loss rate",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
    FormulaSpec {
        metric_key: "first_time_through_yield_pct",
        version: 1,
        formula: FormulaId::FirstTimeThroughYieldPct,
        display_name: "First-time-through yield",
        unit: MetricUnit::Percent,
        scale: PERCENT_SCALE,
        active: true,
    },
];

pub fn formula_spec(metric_key: &str, version: u32) -> Option<&'static FormulaSpec> {
    FORMULA_SPECS
        .iter()
        .find(|spec| spec.metric_key == metric_key && spec.version == version)
}

pub fn formula_version(spec: &FormulaSpec) -> FormulaVersion {
    FormulaVersion {
        metric_key: spec.metric_key.to_owned(),
        version: spec.version,
    }
}

pub fn compute(
    metric_key: &str,
    version: u32,
    input: MetricInput,
    computed_at_ns: u64,
) -> Result<ComputationRun, MetricError> {
    let spec = formula_spec(metric_key, version).ok_or_else(|| MetricError::UnknownFormula {
        metric_key: metric_key.to_owned(),
        version,
    })?;
    if !spec.active {
        return Err(MetricError::InactiveFormula {
            metric_key: metric_key.to_owned(),
            version,
        });
    }
    input.validate()?;
    if input.formula_id() != spec.formula {
        return Err(MetricError::FormulaMismatch {
            expected: spec.formula,
            actual: input.formula_id(),
        });
    }

    let input_digest = input.input_digest(spec)?;
    let value = match &input.payload {
        MetricInputPayload::LossRate(loss) => Some(compute_loss_rate(loss)?),
        MetricInputPayload::FirstTimeThroughYield(fty) => compute_first_time_through(fty)?,
    };

    let metric_value = MetricValue {
        metric_key: spec.metric_key.to_owned(),
        formula_version: spec.version,
        value,
        unit: spec.unit,
        scale: spec.scale,
        input_digest,
        source_records: input.source_records.clone(),
        computed_at_ns,
    };
    Ok(ComputationRun {
        input,
        value: metric_value,
    })
}

fn compute_loss_rate(input: &LossRateInput) -> Result<i64, MetricError> {
    if input.gross_harvest == 0 {
        return Ok(0);
    }
    let loss = input
        .gross_harvest
        .checked_sub(input.net_harvest)
        .ok_or_else(|| {
            MetricError::InvalidInput("net harvest cannot exceed gross harvest".to_owned())
        })?;
    let scaled = div_round_half_even(
        u128::from(loss)
            .checked_mul(PERCENT_SCALE_FACTOR)
            .ok_or(MetricError::Overflow)?,
        u128::from(input.gross_harvest),
    )?;
    i64::try_from(scaled).map_err(|_| MetricError::Overflow)
}

fn compute_first_time_through(
    input: &FirstTimeThroughYieldInput,
) -> Result<Option<i64>, MetricError> {
    if input.published == 0 {
        return Ok(None);
    }
    let scaled = div_round_half_even(
        u128::from(input.published_without_rejection)
            .checked_mul(PERCENT_SCALE_FACTOR)
            .ok_or(MetricError::Overflow)?,
        u128::from(input.published),
    )?;
    Ok(Some(
        i64::try_from(scaled).map_err(|_| MetricError::Overflow)?,
    ))
}

/// Divide two non-negative integers and round the exact rational to the
/// nearest integer, with ties going to the even integer.
fn div_round_half_even(numerator: u128, denominator: u128) -> Result<u128, MetricError> {
    if denominator == 0 {
        return Err(MetricError::InvalidInput(
            "metric denominator must be positive".to_owned(),
        ));
    }
    let quotient = numerator / denominator;
    let remainder = numerator % denominator;
    let twice_remainder = remainder.checked_mul(2).ok_or(MetricError::Overflow)?;
    let round_up =
        twice_remainder > denominator || (twice_remainder == denominator && quotient % 2 == 1);
    quotient
        .checked_add(u128::from(round_up))
        .ok_or(MetricError::Overflow)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{
        FirstTimeThroughYieldInput, LossRateInput, SourceRecordRef, MAX_SOURCE_RECORDS,
    };

    fn loss_input(gross_harvest: u64, net_harvest: u64) -> MetricInput {
        MetricInput {
            payload: MetricInputPayload::LossRate(LossRateInput {
                gross_harvest,
                net_harvest,
            }),
            source_records: Vec::new(),
        }
    }

    fn fty_input(published: u64, published_without_rejection: u64) -> MetricInput {
        MetricInput {
            payload: MetricInputPayload::FirstTimeThroughYield(FirstTimeThroughYieldInput {
                published,
                published_without_rejection,
            }),
            source_records: Vec::new(),
        }
    }

    #[test]
    fn the_registry_is_closed_and_versioned() {
        assert_eq!(FORMULA_SPECS.len(), 2);
        assert!(formula_spec("loss_rate_pct", 1).is_some());
        assert!(formula_spec("first_time_through_yield_pct", 1).is_some());
        assert!(formula_spec("loss_rate_pct", 2).is_none());
        assert!(formula_spec("operating_margin_pct", 1).is_none());
    }

    #[test]
    fn loss_rate_matches_the_python_aggregate_formula() {
        let run = compute("loss_rate_pct", 1, loss_input(1_500, 1_400), 41).unwrap();
        assert_eq!(run.value.value, Some(667));
        assert_eq!(run.value.unit, MetricUnit::Percent);
        assert_eq!(run.value.scale, 2);
        assert_eq!(run.value.computed_at_ns, 41);
        assert_eq!(run.value.metric_key, "loss_rate_pct");
    }

    #[test]
    fn loss_rate_is_zero_for_an_empty_harvest() {
        let run = compute("loss_rate_pct", 1, loss_input(0, 0), 0).unwrap();
        assert_eq!(run.value.value, Some(0));
    }

    #[test]
    fn first_time_through_yield_is_null_without_a_published_population() {
        let run = compute("first_time_through_yield_pct", 1, fty_input(0, 0), 0).unwrap();
        assert_eq!(run.value.value, None);
    }

    #[test]
    fn first_time_through_yield_computes_the_published_ratio() {
        let run = compute("first_time_through_yield_pct", 1, fty_input(10, 7), 0).unwrap();
        assert_eq!(run.value.value, Some(7_000));
    }

    #[test]
    fn exact_halfway_values_round_to_even() {
        // 1/32 * 100 = 3.125 -> 3.12, and 3/32 * 100 = 9.375 -> 9.38.
        assert_eq!(
            compute("loss_rate_pct", 1, loss_input(32, 31), 0)
                .unwrap()
                .value
                .value,
            Some(312)
        );
        assert_eq!(
            compute("loss_rate_pct", 1, loss_input(32, 29), 0)
                .unwrap()
                .value
                .value,
            Some(938)
        );
        assert_eq!(
            compute("first_time_through_yield_pct", 1, fty_input(32, 1), 0,)
                .unwrap()
                .value
                .value,
            Some(312)
        );
        assert_eq!(
            compute("first_time_through_yield_pct", 1, fty_input(32, 3), 0,)
                .unwrap()
                .value
                .value,
            Some(938)
        );
    }

    #[test]
    fn invalid_inputs_and_formula_mismatches_are_refused() {
        assert_eq!(
            compute("loss_rate_pct", 1, loss_input(10, 11), 0),
            Err(MetricError::InvalidInput(
                "net harvest cannot exceed gross harvest".to_owned()
            ))
        );
        assert_eq!(
            compute("first_time_through_yield_pct", 1, fty_input(10, 11), 0,),
            Err(MetricError::InvalidInput(
                "first-time-through count cannot exceed published count".to_owned()
            ))
        );
        assert_eq!(
            compute("loss_rate_pct", 1, fty_input(10, 7), 0),
            Err(MetricError::FormulaMismatch {
                expected: FormulaId::LossRatePct,
                actual: FormulaId::FirstTimeThroughYieldPct,
            })
        );
        assert_eq!(
            compute("loss_rate_pct", 2, loss_input(10, 5), 0),
            Err(MetricError::UnknownFormula {
                metric_key: "loss_rate_pct".to_owned(),
                version: 2,
            })
        );
    }

    #[test]
    fn rounding_matches_an_independent_reference_for_small_rationals() {
        for denominator in 1u128..=64 {
            for numerator in 0..=denominator {
                let scaled_numerator = numerator * PERCENT_SCALE_FACTOR;
                let actual = div_round_half_even(scaled_numerator, denominator).unwrap();
                let expected =
                    ((scaled_numerator as f64) / (denominator as f64)).round_ties_even() as u128;
                assert_eq!(
                    actual, expected,
                    "rounding mismatch for {scaled_numerator}/{denominator}"
                );
            }
        }
    }

    #[test]
    fn arithmetic_overflow_is_an_error_not_a_wrap() {
        assert_eq!(
            div_round_half_even(u128::MAX - 1, u128::MAX),
            Err(MetricError::Overflow)
        );
        // Valid u64 inputs are bounded before they reach the ratio, so the
        // public computation returns 100% rather than wrapping.
        assert_eq!(
            compute("loss_rate_pct", 1, loss_input(u64::MAX, 0), 0)
                .unwrap()
                .value
                .value,
            Some(10_000)
        );
    }

    #[test]
    fn source_records_are_bounded() {
        let mut input = loss_input(10, 5);
        input.source_records = (0..=MAX_SOURCE_RECORDS)
            .map(|index| SourceRecordRef {
                kind: "harvest_event".to_owned(),
                id: format!("id-{index}"),
            })
            .collect();
        assert!(matches!(
            compute("loss_rate_pct", 1, input, 0),
            Err(MetricError::InvalidInput(_))
        ));
    }

    #[test]
    fn digest_is_stable_for_the_same_input_and_changes_with_it() {
        let spec = formula_spec("loss_rate_pct", 1).unwrap();
        let mut first = loss_input(1_000, 750);
        first.source_records.push(SourceRecordRef {
            kind: "harvest_event".to_owned(),
            id: "harvest-1".to_owned(),
        });
        let second = first.clone();
        assert_eq!(
            first.input_digest(spec).unwrap(),
            second.input_digest(spec).unwrap()
        );
        let mut changed = first;
        changed.payload = MetricInputPayload::LossRate(LossRateInput {
            gross_harvest: 1_000,
            net_harvest: 751,
        });
        assert_ne!(
            changed.input_digest(spec).unwrap(),
            second.input_digest(spec).unwrap()
        );
    }
}
