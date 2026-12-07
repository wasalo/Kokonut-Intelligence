use kokonut_attestation::{
    AttestationContext, EligibleMetricClaim, EvmAddress, MetricClaimInput,
    PreparedMetricAttestation,
};
use kokonut_metric::{MetricUnit, PERCENT_SCALE};
use proptest::prelude::*;

const WORD: usize = 32;
const HEAD_WORDS: usize = 9;
const HEAD_BYTES: u64 = (WORD * HEAD_WORDS) as u64;

fn context() -> AttestationContext {
    AttestationContext::new(42_220, EvmAddress([2_u8; 20]), EvmAddress([3_u8; 20])).unwrap()
}

fn hex(bytes: &[u8; 32]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn word(data: &[u8], index: usize) -> &[u8] {
    &data[index * WORD..(index + 1) * WORD]
}

fn word_u64(data: &[u8], index: usize) -> u64 {
    let word = word(data, index);
    assert_eq!(&word[..24], &[0_u8; 24]);
    u64::from_be_bytes(word[24..].try_into().unwrap())
}

fn word_i64(data: &[u8], index: usize) -> i64 {
    let word = word(data, index);
    let value = i64::from_be_bytes(word[24..].try_into().unwrap());
    let expected_fill = if value < 0 { 0xff_u8 } else { 0_u8 };
    assert_eq!(&word[..24], &[expected_fill; 24]);
    value
}

fn dynamic_bytes(data: &[u8], offset: usize) -> &[u8] {
    assert_eq!(offset % WORD, 0);
    let length_word = offset / WORD;
    let length = word_u64(data, length_word) as usize;
    let start = offset + WORD;
    &data[start..start + length]
}

fn valid_claim() -> impl Strategy<Value = MetricClaimInput> {
    (
        "[a-z][a-z0-9_]{0,63}",
        1_u32..=u32::MAX,
        any::<i64>(),
        1_u64..=(u64::MAX - 1_000_000_000_000),
        0_u64..=1_000_000_000_000,
        any::<[u8; 32]>(),
        "[A-Za-z0-9][A-Za-z0-9 .,;:!?_-]{0,79}",
        1_u64..=u64::MAX,
    )
        .prop_map(
            |(
                metric_key,
                formula_version,
                value,
                period_start,
                duration,
                digest,
                summary,
                reviewed,
            )| {
                MetricClaimInput {
                    organization_id: "org-0000000000000001".to_owned(),
                    location_id: "loc-0000000000000001".to_owned(),
                    value_id: "metric-0000000000000001".to_owned(),
                    metric_key,
                    formula_version,
                    value,
                    unit: MetricUnit::Percent,
                    scale: PERCENT_SCALE,
                    period_start_ns: period_start,
                    period_end_ns: period_start.saturating_add(duration),
                    input_digest: hex(&digest),
                    public_summary: summary,
                    reviewed_at_ns: reviewed,
                }
            },
        )
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn every_valid_claim_has_the_expected_abi_shape_and_is_deterministic(
        input in valid_claim()
    ) {
        let claim = EligibleMetricClaim::new(input.clone()).unwrap();
        let first = PreparedMetricAttestation::new(claim, context()).unwrap();
        let second = PreparedMetricAttestation::new(
            EligibleMetricClaim::new(input).unwrap(),
            context(),
        )
        .unwrap();
        prop_assert_eq!(first.eas_data(), second.eas_data());
        prop_assert_eq!(first.claim_digest(), second.claim_digest());

        let data = first.eas_data();
        let metric_offset = word_u64(data, 0);
        let unit_offset = word_u64(data, 4);
        prop_assert_eq!(metric_offset, HEAD_BYTES);
        prop_assert!(unit_offset >= metric_offset + WORD as u64);
        prop_assert_eq!(unit_offset % WORD as u64, 0);
        prop_assert_eq!(word_u64(data, 1), u64::from(first.claim().formula_version()));
        prop_assert_eq!(word_i64(data, 2), first.claim().value());
        prop_assert_eq!(word_u64(data, 3), u64::from(PERCENT_SCALE));
        prop_assert_eq!(word_u64(data, 5), first.claim().period_start_ns());
        prop_assert_eq!(word_u64(data, 6), first.claim().period_end_ns());
        prop_assert_eq!(word(data, 7), first.claim().input_digest());
        prop_assert_eq!(word(data, 8), &first.claim_digest().0);
        prop_assert_eq!(
            dynamic_bytes(data, metric_offset as usize),
            first.claim().metric_key().as_bytes()
        );
        prop_assert_eq!(
            dynamic_bytes(data, unit_offset as usize),
            b"percent"
        );
        let expected_len = unit_offset as usize + WORD + WORD;
        prop_assert_eq!(data.len(), expected_len);
    }
}
