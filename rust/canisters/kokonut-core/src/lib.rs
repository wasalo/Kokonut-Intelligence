use std::cell::RefCell;
use std::ops::Bound as RangeBound;
use std::thread::LocalKey;

use candid::{CandidType, Principal};
use evm_rpc_types::{ConsensusStrategy, MultiRpcResult, RpcApi, RpcConfig, RpcServices};
use ic_cdk::call::Call;
use ic_cdk::management_canister::{
    cost_vetkd_derive_key, ecdsa_public_key, sign_with_ecdsa, vetkd_derive_key, vetkd_public_key,
    EcdsaCurve, EcdsaKeyId, EcdsaPublicKeyArgs, SignWithEcdsaArgs, VetKDCurve, VetKDDeriveKeyArgs,
    VetKDKeyId, VetKDPublicKeyArgs,
};
use ic_cdk::{api, query, update};
use ic_stable_structures::{
    memory_manager::{MemoryId, MemoryManager, VirtualMemory},
    storable::Bound,
    DefaultMemoryImpl, StableBTreeMap, StableCell, Storable,
};
use k256::ecdsa::{RecoveryId, Signature as EcdsaSignature, VerifyingKey};
use k256::elliptic_curve::sec1::ToSec1Point;
use kokonut_attestation::{
    decode_hex_bytes, encode_hex_bytes, keccak256, metric_schema_uid, AttestationContext,
    AttestationError, Eip1559Transaction, EligibleMetricClaim, EvmAddress, MetricClaimInput,
    PreparedMetricAttestation, SchemaUid, METRIC_SCHEMA_TEXT,
};
use kokonut_governance::{
    ActorContext, Assignment, AssignmentType, AuthorityDomain, AuthorityLevel, Circle,
    ObjectionType, Proposal, ProposalApprovalGates, ProposalDecision, ProposalDecisionType,
    ProposalObjection, ProposalReview, ProposalType, ReviewStatus, ReviewType, Role, ScopeType,
    Tension, TensionLink, TensionType,
};
use kokonut_identity::observation::{
    encrypted_observation_request_digest, observation_digest, observation_key,
    observation_payload_key_input, observation_rework_request_digest, sha256_hex,
    validate_review_reason, EncryptedObservationInput, EncryptedObservationPayload, NewObservation,
    Observation, ObservationCreatedReceipt, ObservationInput, ObservationLifecycleReceipt,
    ObservationPage, ObservationRework, ObservationReworkReceipt, ObservationStatus,
    PublicObservation, ENCRYPTED_OBSERVATION_ALGORITHM, MAX_ENCRYPTED_CIPHERTEXT_BYTES,
    MAX_PUBLIC_SUMMARY_BYTES, OBSERVATION_PAYLOAD_CONTEXT, OBSERVATION_PAYLOAD_KEY_NAME,
};
use kokonut_identity::registry::{
    farm_key, farm_slug_key, location_key, location_slug_key, Farm, FarmCreatedReceipt, FarmInput,
    Location, LocationCreatedReceipt, LocationInput, NewFarm, NewLocation,
};
use kokonut_identity::{
    audit_migration_steps, AuditSubject, Membership as StoredMembership, MembershipGrantedReceipt,
    Organization as StoredOrganization, OrganizationCreatedReceipt, Profile as StoredProfile,
};
use kokonut_metric::{compute as compute_metric_kernel, formula_spec, ComputationRun, MetricError};
pub use kokonut_metric::{
    AdaptiveStewardshipActionCompletionPctInput, AdoptionBarrierResolutionPctInput,
    AlignedCapitalSharePctInput, AllocatedSharedCostInput, AntiCapturePolicyCountInput,
    AttestationCoverageInput, BaselineAssetValueInput, BaselineCashFlowInput, BaselineCostInput,
    BaselineRevenueInput, BenefitDistributionTransparencyInput, BioBatchYieldInput,
    BioDistributionRecipientCountInput, BioInputProvenanceRateInput, BioLacInputShareInput,
    BioQualityTestPassRateInput, BioRecipeReuseCountInput, BiocontrolEffectivenessPctInput,
    BiodiversityDeltaInput, BiologicalControlPctInput, BuyerDiversificationScoreInput,
    BuyerPipelineValueInput, BuyerRetentionRateInput, CapitalEfficiencyUsdPerOutputInput,
    CapitalLeverageRatioInput, CapitalProviderUtilityScoreInput, ChemicalUseReductionPctInput,
    CommonsRedistributionPctInput, CommunityGovernanceParticipationPctInput,
    CommunityTrustSignalInput, CommunityVetoEnabledInput, CostPerBeneficiaryUsdInput,
    CostPerHectareRestoredUsdInput, CostPerPlannedFarmUsdInput, CropNoiInput, CropRevenueInput,
    CulturalCapitalActivityCountInput, CulturalPreservationActivityCountInput,
    DecompositionRatePctPerDayInput, DemandCoveragePctInput, DemandSeasonalityIndexInput,
    DemandSupplyGapTonnesInput, DigitalLegoUsageInput, DirectCropCostInput, DiscountRatePctInput,
    DownsideRunwayMonthsInput, EbfAirQualityScoreInput, EbfBiodiversityScoreInput,
    EbfCarbonSequestrationScoreInput, EbfEquityCommunityScoreInput,
    EbfImplementationQualityScoreInput, EbfOverallScoreInput, EbfSoilHealthScoreInput,
    EbfWaterManagementScoreInput, EcologicalInteractionCountInput, EmergencyResponseTimeDaysInput,
    EnergyFlowEfficiencyPctInput, EnergyUseEfficiencyKgKwhInput, ExtractiveCapitalRiskCountInput,
    FarmLaunchCostUsdInput, FederationProtocolCountInput, FeedConversionRatioInput,
    FertilizerUseEfficiencyKgKgInput, FieldReportingBurdenReductionPctInput,
    FirstTimeThroughYieldInput, ForecastAccuracyPctInput, ForecastMaeInput, FormulaId,
    FossilEnergyDisplacementEstimateInput, FoundationalWellbeingScoreInput, GnhAlignmentScoreInput,
    GovernanceDecisionLatencyDaysInput, GovernanceRepresentationCoveragePctInput,
    GovernedLeadTimeInput, GrantDependencyPctInput, GrantFundingRateInput, HectaresRestoredInput,
    IpmComplianceScoreInput, IrrPctInput, LaborEfficiencyKgPerHourInput,
    LandProductivityUsdHaInput, LandStewardshipCommitmentCountInput,
    LandlordDependencyRiskLevelInput, LeafLitterRateKgPerDayInput,
    LocalLanguageAccessCoveragePctInput, LocalLanguageReportingCoverageInput, LossRateInput,
    MarketPenetrationPctInput, MetricDefinition, MetricInput, MetricInputPayload, MetricUnit,
    ModifiedIrrPctInput, MutualAidSupportCountInput, NeedsResolutionRateInput, NetCropRevenueInput,
    NetworkSpeciesDiversityInput, NpvUsdInput, NutrientUseEfficiencyPctInput,
    ObjectiveCompletionPctInput, OpenSourceArtifactReuseCountInput, OperatingMarginPctInput,
    OperatorCapabilityScoreInput, OperatorOrCommunityAllocationPctInput,
    OperatorTimeReclaimedHoursInput, OrganicInputCompliancePctInput, OrganicReadinessScoreInput,
    ParticipatorySignalExperimentCountInput, PeaceAndSafetySignalInput,
    PestOutbreakProbabilityInput, PesticideIntensityKgHaInput, PopulationStabilityIndexInput,
    PracticePaybackMonthsInput, PredationRatePerDayInput, ProjectedRoiPctInput,
    PseudonymousParticipationEnabledInput, PublicGoodsAllocationPctInput,
    RainfallIrrigationDeltaMmInput, RedistributionMechanismCountInput,
    RegenerativeCostSavingsPctInput, ReinvestmentRatePctInput, RenewableEnergySharePctInput,
    ReplicationReadinessScoreInput, ResourceIntensityIndexInput, RevenuePerAcreUsdInput,
    RewardCalibrationScoreInput, ReworkRateInput, RiskMitigationCoveragePctInput,
    ScalingReadinessScoreInput, SoilCarbonDeltaTHaInput, SourceRecordRef,
    SpeciesDiversityDeltaInput, SpeciesRichnessPerHectareInput, SustainabilityRunwayMonthsInput,
    TokenRewardsPerEpochInput, TrainingAccessHoursInput, TrainingImprovementPctInput,
    TreeDensityPerHectareInput, TreeSurvivalRatePctInput, TrophicBalanceIndexInput,
    ValueFlowedInput, VulnerableGroupAccessCoveragePctInput, WalletRetentionInput,
    WaterUseEfficiencyKgM3Input, WorkerSafetySignalInput, YieldDeltaKgInput,
};
// `Membership.role` is part of this crate's public Candid surface, so its type has
// to be nameable through this crate. Importing it privately left every consumer to
// reach into `kokonut_identity` for a type this contract exposes.
pub use kokonut_identity::observation;
pub use kokonut_identity::recovery;
use kokonut_identity::recovery::RecoveryPolicy;
pub use kokonut_identity::registry;
pub use kokonut_identity::MembershipRole;
use kokonut_policy::{
    may_access_organization, may_manage_members, may_read_organization, role_grants, Capability,
};
use kokonut_storage::{
    decode_current, encode, run_bounded_migration, MigrationProgress, MAX_RECORD_BYTES,
};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Value as JsonValue};

type Memory = VirtualMemory<DefaultMemoryImpl>;
const MAX_STABLE_RECORD_BYTES: usize = MAX_RECORD_BYTES;
const MAX_NAME_BYTES: usize = 120;
const MAX_IDEMPOTENCY_KEY_BYTES: usize = 128;
const MAX_RPC_URL_BYTES: usize = 2_048;
const MAX_RPC_JSON_BYTES: usize = 262_144;
const MAX_CONTRACT_CODE_BYTES: usize = 65_536;
const EVM_RPC_READ_CYCLES: u128 = 10_000_000_000;
const EVM_RPC_TIMEOUT_SECONDS: u32 = 30;
const EVM_RPC_RESPONSE_ESTIMATE: u64 = 140_000;

/// How many audit records one bounded migration sweep converts. Keeping this
/// small is the point: an upgrade must never do unbounded work.
const MIGRATION_BATCH_LIMIT: usize = 200;

/// Default and maximum page size for an audit read.
const AUDIT_PAGE_DEFAULT: u16 = 25;
const AUDIT_PAGE_MAX: u16 = 100;

/// How many stored records one audit read may examine.
///
/// Audit history is scoped by subject, so a page may have to walk past records
/// belonging to other scopes. This cap keeps that walk bounded, which is the
/// difference between a slow read and an unbounded scan in an update message.
const AUDIT_SCAN_BUDGET: usize = 512;

/// How many stored organization records one caller-scoped organization list may
/// examine.
///
/// Unlike a location or farm list, this one walks the shared organization map
/// and keeps only the records the caller may read, so its work is bounded
/// independently of the page size. The cursor is the last organization
/// examined, which is what lets a sparse caller resume without a second index.
const ORGANIZATION_SCAN_BUDGET: usize = 512;

// Stable memory IDs are durable schema. Never reuse or renumber an allocated ID.
mod memory_id {
    pub const PROFILES: u8 = 0;
    pub const ORGANIZATIONS: u8 = 1;
    pub const MEMBERSHIPS: u8 = 2;
    pub const IDEMPOTENCY_RECEIPTS: u8 = 3;
    pub const AUDIT_EVENTS: u8 = 4;
    pub const ORGANIZATION_COUNTER: u8 = 5;
    pub const AUDIT_COUNTER: u8 = 6;
    pub const MIGRATION_CURSOR: u8 = 7;
    pub const MIGRATION_TARGET_VERSION: u8 = 8;
    // Increment 4. Appended in order and never renumbered: a reused ID would read
    // another map's bytes and fail at decode time, which is a data loss that looks
    // like corruption.
    pub const LOCATIONS: u8 = 9;
    pub const FARMS: u8 = 10;
    pub const LOCATION_SLUGS: u8 = 11;
    pub const FARM_SLUGS: u8 = 12;
    pub const LOCATION_COUNTER: u8 = 13;
    pub const FARM_COUNTER: u8 = 14;
    // Phase 2 observation lifecycle. Appended after the registry IDs, never renumbered.
    pub const OBSERVATIONS: u8 = 15;
    pub const OBSERVATION_COUNTER: u8 = 16;
    // Phase 2 encrypted evidence. Appended after the observation IDs.
    pub const OBSERVATION_PAYLOADS: u8 = 17;
    pub const OBSERVATION_PAYLOAD_IDS: u8 = 18;
    // Rework reason/attribution for the latest revision cycle.
    pub const OBSERVATION_REWORK: u8 = 19;
    // Production vetKD policy and its rolling cycle-budget usage.
    pub const VETKEY_CONFIG: u8 = 20;
    pub const VETKEY_USAGE: u8 = 21;
    // Controller-attested organization recovery policies.
    pub const RECOVERY_POLICIES: u8 = 22;
    // Phase 3 metric registry, computation runs, values and id counter.
    pub const METRIC_DEFINITIONS: u8 = 23;
    pub const METRIC_RUNS: u8 = 24;
    pub const METRIC_VALUES: u8 = 25;
    pub const METRIC_VALUE_COUNTER: u8 = 26;
    // Phase 4 content-addressed attestation intents. The claim digest is the
    // id, so one metric/context has one intent and no counter map is needed.
    pub const ATTESTATION_INTENTS: u8 = 27;
    // Controller-only Celo/EAS/schema/signer configuration for the RPC read
    // path. It contains no API keys or other secrets.
    pub const ATTESTATION_CHAIN_CONFIG: u8 = 28;
    // Threshold-ECDSA signer identity and one-in-flight-transaction marker.
    pub const ATTESTATION_SIGNER_STATE: u8 = 29;
    // Exact signed transactions, keyed by organization and intent id.
    pub const ATTESTATION_SIGNED_TRANSACTIONS: u8 = 30;
    // Submission/confirmation state for those signed transactions.
    pub const ATTESTATION_SUBMISSIONS: u8 = 31;
    // Phase 5 governance circles. Appended after the attestation IDs, never renumbered.
    pub const GOVERNANCE_CIRCLES: u8 = 32;
    // Phase 5 governance roles. Appended after the circle ID, never renumbered.
    pub const GOVERNANCE_ROLES: u8 = 33;
    // Phase 5 governance role assignments. Appended, never renumbered.
    pub const GOVERNANCE_ASSIGNMENTS: u8 = 34;
    // Phase 5 governance authority domains. Appended, never renumbered.
    pub const GOVERNANCE_AUTHORITY_DOMAINS: u8 = 35;
    // Phase 5 governance tensions. Appended, never renumbered.
    pub const GOVERNANCE_TENSIONS: u8 = 36;
    // Phase 5 governance proposals. Appended, never renumbered.
    pub const GOVERNANCE_PROPOSALS: u8 = 37;
    // Phase 5 proposal objections. Appended, never renumbered.
    pub const GOVERNANCE_OBJECTIONS: u8 = 38;
    // Phase 5 proposal reviews. Appended, never renumbered.
    pub const GOVERNANCE_REVIEWS: u8 = 39;
    // Phase 5 append-only proposal decision history. Appended, never renumbered.
    pub const GOVERNANCE_DECISIONS: u8 = 40;
    // Phase 5 durable workflow schedules. Appended, never renumbered.
    pub const WORKFLOW_SCHEDULES: u8 = 41;
    // Phase 5 durable workflow outbox event intents. Appended, never renumbered.
    pub const WORKFLOW_OUTBOX: u8 = 42;
    // Phase 5 supervised agent registrations. Appended, never renumbered.
    pub const AGENT_REGISTRATIONS: u8 = 43;
    // Phase 5 organization-scoped agent delegations. Appended, never renumbered.
    pub const AGENT_DELEGATIONS: u8 = 44;
    // Phase 5 supervised agent tasks. Appended, never renumbered.
    pub const AGENT_TASKS: u8 = 45;
    // Phase 5 append-only agent action history. Appended, never renumbered.
    pub const AGENT_ACTIONS: u8 = 46;
    // Phase 6 durable farm operations. Appended, never renumbered.
    pub const FARM_ACTIVITY: u8 = 47;
    // Phase 6 inventory + append-only inventory event ledger.
    pub const INVENTORY_ITEMS: u8 = 48;
    pub const INVENTORY_EVENTS: u8 = 49;
    // Phase 6 harvest + independent verification + provenance.
    pub const HARVEST: u8 = 50;
    // Phase 6 traceability + append-only provenance.
    pub const TRACEABILITY_BATCHES: u8 = 51;
    pub const TRACEABILITY_EVENTS: u8 = 52;
    // Phase 6 true-cost ledger + allocations + controls.
    pub const TRUE_COST_LEDGER: u8 = 53;
    pub const TRUE_COST_ALLOCATIONS: u8 = 54;
    pub const TRUE_COST_CONTROLS: u8 = 55;
    // Phase 7 geospatial polygons. Appended, never renumbered.
    pub const GEO_POLYGONS: u8 = 56;
    // Phase 7 operations moved to the extracted `kokonut_ops` canister.
    // The ID stays reserved and must never be reused by a core map.
    #[allow(dead_code)]
    pub const RESOURCE_BUDGETS: u8 = 57;
    // Phase 7 Forms canister delegation. Appended, never renumbered.
    pub const FORMS_CANISTER: u8 = 58;
    // Phase 7 Completion integration-canister delegation. Appended.
    pub const INTEGRATION_CANISTERS: u8 = 59;
    // Phase 8 T5 living-wage benchmarks and one-active-per-location index.
    pub const LIVING_WAGE_BENCHMARKS: u8 = 60;
    pub const LIVING_WAGE_ACTIVE_LOCATIONS: u8 = 61;
    // Phase 8 OD-09 procurement supplier profiles, assessments and per-supplier index.
    pub const SUPPLIER_PROFILES: u8 = 62;
    pub const SUPPLIER_QUALITY_ASSESSMENTS: u8 = 63;
    pub const SUPPLIER_ASSESSMENT_BY_SUPPLIER: u8 = 64;
    // Phase 8 OD-09 solution identity, canonical-key index, lifecycle events and per-solution index.
    pub const SOLUTIONS: u8 = 65;
    pub const SOLUTION_CANONICAL_KEYS: u8 = 66;
    pub const SOLUTION_LIFECYCLE_EVENTS: u8 = 67;
    pub const SOLUTION_EVENTS_BY_SOLUTION: u8 = 68;
    // Phase 8 OD-03 bio-factory phase 1 source records.
    pub const BIO_RECIPES: u8 = 69;
    pub const BIO_FACTORY_BATCHES: u8 = 70;
    pub const BIO_INPUT_PROVENANCE: u8 = 71;
    // Phase 8 OD-03 bio-factory phase 2 source records.
    pub const BIO_FACTORY_DISTRIBUTIONS: u8 = 72;
    pub const BIO_FACTORY_QUALITY_TESTS: u8 = 73;
    // Phase 8 T5 worker-safety observations. Appended, never renumbered.
    pub const WORKER_SAFETY_OBSERVATIONS: u8 = 74;
    // Phase 8 T5 materiality assessments. Appended, never renumbered.
    pub const MATERIALITY_ASSESSMENTS: u8 = 75;
    // Phase 8 T5 LCA assessments. Appended, never renumbered.
    pub const LCA_ASSESSMENTS: u8 = 76;
    // Phase 8 Wave 3 IH3 harvest handling records. Appended, never renumbered.
    pub const HARVEST_HANDLING_RECORDS: u8 = 77;
    // Phase 9 Traceability R6b record lifecycle status state. Appended, never renumbered.
    pub const TRACEABILITY_RECORD_STATUSES: u8 = 78;
    // Phase 9 Inventory IH3b-1 organic certification/transition/checklist/readiness records.
    pub const ORGANIC_CERTIFICATION_RECORDS: u8 = 79;
    pub const ORGANIC_TRANSITION_PLANS: u8 = 80;
    pub const ORGANIC_COMPLIANCE_CHECKLISTS: u8 = 81;
    pub const ORGANIC_READINESS_ASSESSMENTS: u8 = 82;
    // Phase 9 Inventory IH3b-2 prohibited substance, buffer zone and input audit records.
    pub const PROHIBITED_SUBSTANCE_RECORDS: u8 = 83;
    pub const BUFFER_ZONES: u8 = 84;
    pub const ORGANIC_INPUT_AUDITS: u8 = 85;
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum IntegrationDomain {
    Strategy,
    Analytics,
    Field,
    Import,
    Provider,
}

impl IntegrationDomain {
    fn code(self) -> u8 {
        match self {
            Self::Strategy => 0,
            Self::Analytics => 1,
            Self::Field => 2,
            Self::Import => 3,
            Self::Provider => 4,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Strategy => "strategy",
            Self::Analytics => "analytics",
            Self::Field => "field",
            Self::Import => "import",
            Self::Provider => "provider",
        }
    }
}

#[derive(CandidType, Deserialize, Debug)]
pub struct Profile {
    pub principal_id: Principal,
    pub created_at_ns: u64,
}

#[derive(CandidType, Deserialize, Debug, Clone, Eq, PartialEq)]
pub struct Organization {
    pub id: String,
    pub name: String,
    pub owner: Principal,
    pub created_at_ns: u64,
}

#[derive(CandidType, Deserialize, Debug, Clone, Eq, PartialEq)]
pub struct Membership {
    pub organization_id: String,
    pub principal_id: Principal,
    /// Typed, not `text`: the Candid interface now carries the role a membership
    /// actually has, so a reader cannot mistake a string for authority.
    pub role: MembershipRole,
    pub created_at_ns: u64,
}

/// A bounded page of an organization's members.
#[derive(CandidType, Deserialize, Debug, Eq, PartialEq)]
pub struct MembershipPage {
    pub entries: Vec<Membership>,
    pub next_after_principal: Option<Principal>,
    /// How many stored records the call examined to build this page.
    pub scanned: u32,
}

/// The membership a revocation removed, kept so a replay returns the same
/// record after the membership itself is gone.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct MembershipRevokedReceipt {
    organization_id: String,
    principal_id: Principal,
    role: MembershipRole,
    created_at_ns: u64,
}

#[derive(CandidType, Deserialize, Debug, Eq, PartialEq)]
pub enum CoreError {
    AnonymousCaller,
    InvalidInput(String),
    NotFound,
    AlreadyExists,
    IdempotencyConflict,
    StorageError,
    UnsupportedRecordVersion(u16),
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct VetKeyConfig {
    pub key_name: String,
    pub production_mode: bool,
    pub max_cycles_per_derivation: u64,
    pub max_cycles_per_window: u64,
    pub window_seconds: u64,
}

impl Default for VetKeyConfig {
    fn default() -> Self {
        Self {
            key_name: OBSERVATION_PAYLOAD_KEY_NAME.to_owned(),
            production_mode: false,
            max_cycles_per_derivation: 30_000_000_000,
            max_cycles_per_window: 1_000_000_000_000,
            window_seconds: 86_400,
        }
    }
}

impl VetKeyConfig {
    fn validate(&self) -> Result<(), String> {
        if !matches!(
            self.key_name.as_str(),
            "test_key_1" | "dfx_test_key" | "key_1"
        ) {
            return Err("key name must be test_key_1, dfx_test_key or key_1".to_owned());
        }
        if self.production_mode && self.key_name != "key_1" {
            return Err("production mode requires key_1".to_owned());
        }
        if self.window_seconds == 0 {
            return Err("window_seconds must be greater than zero".to_owned());
        }
        if self.max_cycles_per_derivation == 0 || self.max_cycles_per_window == 0 {
            return Err("cycle budgets must be greater than zero".to_owned());
        }
        if self.max_cycles_per_derivation > self.max_cycles_per_window {
            return Err("max_cycles_per_derivation cannot exceed max_cycles_per_window".to_owned());
        }
        Ok(())
    }
}

#[derive(CandidType, Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct VetKeyUsage {
    pub window_started_at_ns: u64,
    pub cycles_reserved: u64,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct VetKeyPolicyView {
    pub config: VetKeyConfig,
    pub usage: VetKeyUsage,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum MetricValueStatus {
    Draft,
    Verified,
    /// Append-only rejection; no hidden renumber/rewrite; rework requires a
    /// fresh `compute_metric`, not reopening this value.
    Rejected,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct MetricComputationRequest {
    pub organization_id: String,
    pub location_id: String,
    pub metric_key: String,
    pub formula_version: u32,
    pub period_start_ns: Option<u64>,
    pub period_end_ns: Option<u64>,
    pub input: MetricInput,
    pub public_consent: bool,
    pub public_summary: Option<String>,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct MetricValue {
    pub id: String,
    pub organization_id: String,
    pub location_id: String,
    pub metric_key: String,
    pub formula_version: u32,
    pub input: MetricInput,
    pub input_digest: String,
    pub value: Option<i64>,
    pub unit: MetricUnit,
    pub scale: u8,
    pub period_start_ns: Option<u64>,
    pub period_end_ns: Option<u64>,
    pub public_consent: bool,
    pub public_summary: Option<String>,
    pub computed_by: Principal,
    pub computed_at_ns: u64,
    pub status: MetricValueStatus,
    pub reviewed_by: Option<Principal>,
    pub reviewed_at_ns: Option<u64>,
    pub review_reason: Option<String>,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct MetricValuePage {
    pub entries: Vec<MetricValue>,
    pub next_after_value_id: Option<String>,
    pub scanned: u32,
}

/// Allowlisted public projection. It intentionally has no input, source
/// records, creator, reviewer, consent or private metadata fields.
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PublicMetricValue {
    pub metric_key: String,
    pub formula_version: u32,
    pub value: Option<i64>,
    pub unit: MetricUnit,
    pub scale: u8,
    pub period_start_ns: Option<u64>,
    pub period_end_ns: Option<u64>,
    pub input_digest: String,
    pub public_summary: String,
    pub reviewed_at_ns: u64,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct MetricAttestationRequest {
    pub organization_id: String,
    pub value_id: String,
    pub chain_id: u64,
    pub eas_address: String,
    pub resolver_address: String,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum AttestationIntentStatus {
    Approved,
    Signed,
    Submitted,
    Confirmed,
    Failed,
    Ambiguous,
    Reorged,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct MetricAttestationIntent {
    pub id: String,
    pub organization_id: String,
    pub location_id: String,
    pub value_id: String,
    pub metric_key: String,
    pub formula_version: u32,
    pub value: i64,
    pub unit: MetricUnit,
    pub scale: u8,
    pub period_start_ns: u64,
    pub period_end_ns: u64,
    pub input_digest: String,
    pub public_summary: String,
    pub reviewed_by: Principal,
    pub reviewed_at_ns: u64,
    pub publisher: Principal,
    pub chain_id: u64,
    pub eas_address: String,
    pub resolver_address: String,
    pub schema_uid: String,
    pub claim_digest: String,
    pub eas_data: Vec<u8>,
    pub status: AttestationIntentStatus,
    pub created_at_ns: u64,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct MetricAttestationIntentPage {
    pub entries: Vec<MetricAttestationIntent>,
    pub next_after_intent_id: Option<String>,
    pub scanned: u32,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct AttestationChainConfigInput {
    pub chain_id: u64,
    pub rpc_url: String,
    pub evm_rpc_canister: Principal,
    pub eas_address: String,
    pub schema_registry_address: String,
    pub resolver_address: String,
    pub resolver_owner: String,
    pub eas_code_hash: String,
    pub schema_registry_code_hash: String,
    pub resolver_code_hash: String,
    pub required_confirmations: u32,
    pub production_mode: bool,
    pub key_name: String,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct AttestationChainConfig {
    pub chain_id: u64,
    pub rpc_url: String,
    pub evm_rpc_canister: Principal,
    pub eas_address: String,
    pub schema_registry_address: String,
    pub resolver_address: String,
    pub resolver_owner: String,
    pub schema_uid: String,
    pub eas_code_hash: String,
    pub schema_registry_code_hash: String,
    pub resolver_code_hash: String,
    pub required_confirmations: u32,
    pub production_mode: bool,
    pub key_name: String,
    pub chain_verified: bool,
    pub eas_code_verified: bool,
    pub schema_registry_code_verified: bool,
    pub resolver_code_verified: bool,
    pub schema_verified: bool,
    pub resolver_verified: bool,
    pub verified: bool,
    pub updated_at_ns: u64,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct AttestationSignerView {
    pub chain_id: u64,
    pub key_name: String,
    pub derivation_path: Vec<Vec<u8>>,
    pub public_key: Vec<u8>,
    pub address: String,
    pub pending_intent_id: Option<String>,
    pub updated_at_ns: u64,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct AttestationAttesterStatus {
    pub chain_id: u64,
    pub resolver_address: String,
    pub signer_address: String,
    pub allowed: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct AttestationSignerState {
    chain_id: u64,
    key_name: String,
    derivation_path: Vec<Vec<u8>>,
    public_key: Vec<u8>,
    address: String,
    pending_intent_id: Option<String>,
    updated_at_ns: u64,
}

impl AttestationSignerState {
    fn view(&self) -> AttestationSignerView {
        AttestationSignerView {
            chain_id: self.chain_id,
            key_name: self.key_name.clone(),
            derivation_path: self.derivation_path.clone(),
            public_key: self.public_key.clone(),
            address: self.address.clone(),
            pending_intent_id: self.pending_intent_id.clone(),
            updated_at_ns: self.updated_at_ns,
        }
    }
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct AttestationSigningRequest {
    pub organization_id: String,
    pub intent_id: String,
    pub gas_limit: u64,
    pub max_fee_per_gas_wei: u64,
    pub max_priority_fee_per_gas_wei: u64,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SignedAttestationTransaction {
    pub organization_id: String,
    pub intent_id: String,
    pub chain_id: u64,
    pub signer_address: String,
    pub destination: String,
    pub nonce: u64,
    pub gas_limit: u64,
    pub max_fee_per_gas_wei: u64,
    pub max_priority_fee_per_gas_wei: u64,
    pub value_wei: u64,
    pub data_digest: String,
    pub signing_hash: String,
    pub signature: String,
    pub recovery_id: u8,
    pub transaction_hash: String,
    pub raw_transaction: Vec<u8>,
    pub signed_at_ns: u64,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum AttestationSubmissionStatus {
    Submitted,
    Confirmed,
    Failed,
    Ambiguous,
    Reorged,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct AttestationSubmission {
    pub organization_id: String,
    pub intent_id: String,
    pub transaction_hash: String,
    pub status: AttestationSubmissionStatus,
    pub block_number: Option<u64>,
    pub block_hash: Option<String>,
    pub attestation_uid: Option<String>,
    pub failure: Option<String>,
    pub first_submitted_at_ns: u64,
    pub last_checked_at_ns: u64,
    pub confirmed_at_ns: Option<u64>,
    pub attempts: u32,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct MetricRunRecord {
    value_id: String,
    organization_id: String,
    location_id: String,
    computed_by: Principal,
    run: ComputationRun,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct MetricComputationReceipt {
    request_digest: String,
    value_id: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct MetricReviewReceipt {
    value_id: String,
    reason: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct MetricAttestationReceipt {
    request_digest: String,
    intent_id: String,
}

type ApiResult<T> = Result<T, CoreError>;

#[derive(Clone)]
struct StableBytes(Vec<u8>);

impl Storable for StableBytes {
    fn to_bytes(&self) -> std::borrow::Cow<'_, [u8]> {
        std::borrow::Cow::Borrowed(&self.0)
    }

    fn from_bytes(bytes: std::borrow::Cow<'_, [u8]>) -> Self {
        Self(bytes.into_owned())
    }

    fn into_bytes(self) -> Vec<u8> {
        self.0
    }

    const BOUND: Bound = Bound::Bounded {
        max_size: MAX_STABLE_RECORD_BYTES as u32,
        is_fixed_size: false,
    };
}

thread_local! {
    static MEMORY_MANAGER: RefCell<MemoryManager<DefaultMemoryImpl>> =
        RefCell::new(MemoryManager::init(DefaultMemoryImpl::default()));

    static PROFILES: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::PROFILES)
    );
    static ORGANIZATIONS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::ORGANIZATIONS)
    );
    static MEMBERSHIPS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::MEMBERSHIPS)
    );
    static IDEMPOTENCY_RECEIPTS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::IDEMPOTENCY_RECEIPTS)
    );
    static AUDIT_EVENTS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::AUDIT_EVENTS)
    );
    static ORGANIZATION_COUNTER: RefCell<StableCell<u64, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableCell::init(manager.borrow().get(MemoryId::new(memory_id::ORGANIZATION_COUNTER)), 0))
    );
    static AUDIT_COUNTER: RefCell<StableCell<u64, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableCell::init(manager.borrow().get(MemoryId::new(memory_id::AUDIT_COUNTER)), 0))
    );
    // Durable migration progress. `MIGRATION_CURSOR` stores the last migrated
    // audit sequence plus one, so the stored value 0 means "nothing migrated"
    // and sequence 0 stays distinguishable. Both cells survive an upgrade.
    static MIGRATION_CURSOR: RefCell<StableCell<u64, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableCell::init(manager.borrow().get(MemoryId::new(memory_id::MIGRATION_CURSOR)), 0))
    );
    static MIGRATION_TARGET_VERSION: RefCell<StableCell<u64, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableCell::init(manager.borrow().get(MemoryId::new(memory_id::MIGRATION_TARGET_VERSION)), 0))
    );
    static LOCATIONS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::LOCATIONS)
    );
    static FARMS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::FARMS)
    );
    // Slug indexes exist so uniqueness is a key lookup rather than a scan. A scan would
    // make the cost of a create grow with the number of records already stored, which is
    // an unbounded update-message cost on a canister that is supposed to stay bounded.
    static LOCATION_SLUGS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::LOCATION_SLUGS)
    );
    static FARM_SLUGS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::FARM_SLUGS)
    );
    static LOCATION_COUNTER: RefCell<StableCell<u64, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableCell::init(manager.borrow().get(MemoryId::new(memory_id::LOCATION_COUNTER)), 0))
    );
    static FARM_COUNTER: RefCell<StableCell<u64, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableCell::init(manager.borrow().get(MemoryId::new(memory_id::FARM_COUNTER)), 0))
    );
    static OBSERVATIONS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::OBSERVATIONS)
    );
    static OBSERVATION_COUNTER: RefCell<StableCell<u64, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableCell::init(manager.borrow().get(MemoryId::new(memory_id::OBSERVATION_COUNTER)), 0))
    );
    static OBSERVATION_PAYLOADS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::OBSERVATION_PAYLOADS)
    );
    static OBSERVATION_PAYLOAD_IDS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::OBSERVATION_PAYLOAD_IDS)
    );
    static OBSERVATION_REWORK: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::OBSERVATION_REWORK)
    );
    static VETKEY_CONFIG: RefCell<StableCell<StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableCell::init(
            manager.borrow().get(MemoryId::new(memory_id::VETKEY_CONFIG)),
            StableBytes(encode_record(&VetKeyConfig::default()).expect("encode default vetKey config")),
        ))
    );
    static VETKEY_USAGE: RefCell<StableCell<StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableCell::init(
            manager.borrow().get(MemoryId::new(memory_id::VETKEY_USAGE)),
            StableBytes(encode_record(&VetKeyUsage::default()).expect("encode default vetKey usage")),
        ))
    );
    static RECOVERY_POLICIES: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::RECOVERY_POLICIES)
    );
    static METRIC_DEFINITIONS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::METRIC_DEFINITIONS)
    );
    static METRIC_RUNS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::METRIC_RUNS)
    );
    static METRIC_VALUES: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::METRIC_VALUES)
    );
    static METRIC_VALUE_COUNTER: RefCell<StableCell<u64, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableCell::init(manager.borrow().get(MemoryId::new(memory_id::METRIC_VALUE_COUNTER)), 0))
    );
    static ATTESTATION_INTENTS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::ATTESTATION_INTENTS)
    );
    static ATTESTATION_CHAIN_CONFIG: RefCell<StableCell<StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableCell::init(manager.borrow().get(MemoryId::new(memory_id::ATTESTATION_CHAIN_CONFIG)), StableBytes(Vec::new())))
    );
    static ATTESTATION_SIGNER_STATE: RefCell<StableCell<StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableCell::init(manager.borrow().get(MemoryId::new(memory_id::ATTESTATION_SIGNER_STATE)), StableBytes(Vec::new())))
    );
    static ATTESTATION_SIGNED_TRANSACTIONS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::ATTESTATION_SIGNED_TRANSACTIONS)
    );
    static ATTESTATION_SUBMISSIONS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::ATTESTATION_SUBMISSIONS)
    );
    // Phase 5 durable governance circles and roles. Appended stable memory IDs.
    static GOVERNANCE_CIRCLES: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::GOVERNANCE_CIRCLES)
    );
    static GOVERNANCE_ROLES: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::GOVERNANCE_ROLES)
    );
    // Phase 5 durable governance assignments. Appended stable memory ID.
    static GOVERNANCE_ASSIGNMENTS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::GOVERNANCE_ASSIGNMENTS)
    );
    // Phase 5 durable governance authority domains. Appended stable memory ID.
    static GOVERNANCE_AUTHORITY_DOMAINS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::GOVERNANCE_AUTHORITY_DOMAINS)
    );
    // Phase 5 durable governance tensions. Appended stable memory ID.
    static GOVERNANCE_TENSIONS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::GOVERNANCE_TENSIONS)
    );
    // Phase 5 durable governance proposals. Appended stable memory ID.
    static GOVERNANCE_PROPOSALS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::GOVERNANCE_PROPOSALS)
    );
    // Phase 5 durable proposal objections. Appended stable memory ID.
    static GOVERNANCE_OBJECTIONS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::GOVERNANCE_OBJECTIONS)
    );
    // Phase 5 durable proposal reviews. Appended stable memory ID.
    static GOVERNANCE_REVIEWS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::GOVERNANCE_REVIEWS)
    );
    // Phase 5 append-only proposal decision history. Appended stable memory ID.
    static GOVERNANCE_DECISIONS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::GOVERNANCE_DECISIONS)
    );
    // Phase 5 durable workflow schedules. Appended stable memory ID.
    static WORKFLOW_SCHEDULES: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::WORKFLOW_SCHEDULES)
    );
    // Phase 5 durable workflow outbox event intents. Appended stable memory ID.
    static WORKFLOW_OUTBOX: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::WORKFLOW_OUTBOX)
    );
    // Phase 5 supervised agent registrations. Appended stable memory ID.
    static AGENT_REGISTRATIONS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::AGENT_REGISTRATIONS)
    );
    // Phase 5 organization-scoped agent delegations. Appended stable memory ID.
    static AGENT_DELEGATIONS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::AGENT_DELEGATIONS)
    );
    // Phase 5 supervised agent tasks. Appended stable memory ID.
    static AGENT_TASKS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::AGENT_TASKS)
    );
    // Phase 5 append-only agent action history. Appended stable memory ID.
    static AGENT_ACTIONS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::AGENT_ACTIONS)
    );
    // Phase 6 durable farm activity. Appended stable memory ID 47.
    static FARM_ACTIVITY: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::FARM_ACTIVITY)
    );
    static INVENTORY_ITEMS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::INVENTORY_ITEMS)
    );
    static INVENTORY_EVENTS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::INVENTORY_EVENTS)
    );
    static HARVEST: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::HARVEST)
    );
    static TRACEABILITY_BATCHES: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::TRACEABILITY_BATCHES)
    );
    static TRACEABILITY_EVENTS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::TRACEABILITY_EVENTS)
    );
    static TRUE_COST_LEDGER: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::TRUE_COST_LEDGER)
    );
    static TRUE_COST_ALLOCATIONS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::TRUE_COST_ALLOCATIONS)
    );
    static TRUE_COST_CONTROLS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::TRUE_COST_CONTROLS)
    );
    static FORMS_CANISTER: RefCell<StableCell<Principal, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableCell::init(manager.borrow().get(MemoryId::new(memory_id::FORMS_CANISTER)), Principal::anonymous()))
    );
    static GEO_POLYGONS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        new_record_map(memory_id::GEO_POLYGONS)
    );
    static INTEGRATION_CANISTERS: RefCell<StableBTreeMap<u8, Principal, Memory>> = RefCell::new(
        new_principal_map(memory_id::INTEGRATION_CANISTERS)
    );
    static LIVING_WAGE_BENCHMARKS: RefCell<StableBTreeMap<String, StableBytes, Memory>> =
        RefCell::new(new_record_map(memory_id::LIVING_WAGE_BENCHMARKS));
    static LIVING_WAGE_ACTIVE_LOCATIONS: RefCell<StableBTreeMap<String, StableBytes, Memory>> =
        RefCell::new(new_record_map(memory_id::LIVING_WAGE_ACTIVE_LOCATIONS));
    static SUPPLIER_PROFILES: RefCell<StableBTreeMap<String, StableBytes, Memory>> =
        RefCell::new(new_record_map(memory_id::SUPPLIER_PROFILES));
    static SUPPLIER_QUALITY_ASSESSMENTS: RefCell<StableBTreeMap<String, StableBytes, Memory>> =
        RefCell::new(new_record_map(memory_id::SUPPLIER_QUALITY_ASSESSMENTS));
    static SUPPLIER_ASSESSMENT_BY_SUPPLIER: RefCell<StableBTreeMap<String, StableBytes, Memory>> =
        RefCell::new(new_record_map(memory_id::SUPPLIER_ASSESSMENT_BY_SUPPLIER));
    static SOLUTIONS: RefCell<StableBTreeMap<String, StableBytes, Memory>> =
        RefCell::new(new_record_map(memory_id::SOLUTIONS));
    static SOLUTION_CANONICAL_KEYS: RefCell<StableBTreeMap<String, StableBytes, Memory>> =
        RefCell::new(new_record_map(memory_id::SOLUTION_CANONICAL_KEYS));
    static SOLUTION_LIFECYCLE_EVENTS: RefCell<StableBTreeMap<String, StableBytes, Memory>> =
        RefCell::new(new_record_map(memory_id::SOLUTION_LIFECYCLE_EVENTS));
    static SOLUTION_EVENTS_BY_SOLUTION: RefCell<StableBTreeMap<String, StableBytes, Memory>> =
        RefCell::new(new_record_map(memory_id::SOLUTION_EVENTS_BY_SOLUTION));
    static BIO_RECIPES: RefCell<StableBTreeMap<String, StableBytes, Memory>> =
        RefCell::new(new_record_map(memory_id::BIO_RECIPES));
    static BIO_FACTORY_BATCHES: RefCell<StableBTreeMap<String, StableBytes, Memory>> =
        RefCell::new(new_record_map(memory_id::BIO_FACTORY_BATCHES));
    static BIO_INPUT_PROVENANCE: RefCell<StableBTreeMap<String, StableBytes, Memory>> =
        RefCell::new(new_record_map(memory_id::BIO_INPUT_PROVENANCE));
    static BIO_FACTORY_DISTRIBUTIONS: RefCell<StableBTreeMap<String, StableBytes, Memory>> =
        RefCell::new(new_record_map(memory_id::BIO_FACTORY_DISTRIBUTIONS));
    static BIO_FACTORY_QUALITY_TESTS: RefCell<StableBTreeMap<String, StableBytes, Memory>> =
        RefCell::new(new_record_map(memory_id::BIO_FACTORY_QUALITY_TESTS));
    static WORKER_SAFETY_OBSERVATIONS: RefCell<StableBTreeMap<String, StableBytes, Memory>> =
        RefCell::new(new_record_map(memory_id::WORKER_SAFETY_OBSERVATIONS));
    static MATERIALITY_ASSESSMENTS: RefCell<StableBTreeMap<String, StableBytes, Memory>> =
        RefCell::new(new_record_map(memory_id::MATERIALITY_ASSESSMENTS));
    static LCA_ASSESSMENTS: RefCell<StableBTreeMap<String, StableBytes, Memory>> =
        RefCell::new(new_record_map(memory_id::LCA_ASSESSMENTS));
    static HARVEST_HANDLING_RECORDS: RefCell<StableBTreeMap<String, StableBytes, Memory>> =
        RefCell::new(new_record_map(memory_id::HARVEST_HANDLING_RECORDS));
    static TRACEABILITY_RECORD_STATUSES: RefCell<StableBTreeMap<String, StableBytes, Memory>> =
        RefCell::new(new_record_map(memory_id::TRACEABILITY_RECORD_STATUSES));
    static ORGANIC_CERTIFICATION_RECORDS: RefCell<StableBTreeMap<String, StableBytes, Memory>> =
        RefCell::new(new_record_map(memory_id::ORGANIC_CERTIFICATION_RECORDS));
    static ORGANIC_TRANSITION_PLANS: RefCell<StableBTreeMap<String, StableBytes, Memory>> =
        RefCell::new(new_record_map(memory_id::ORGANIC_TRANSITION_PLANS));
    static ORGANIC_COMPLIANCE_CHECKLISTS: RefCell<StableBTreeMap<String, StableBytes, Memory>> =
        RefCell::new(new_record_map(memory_id::ORGANIC_COMPLIANCE_CHECKLISTS));
    static ORGANIC_READINESS_ASSESSMENTS: RefCell<StableBTreeMap<String, StableBytes, Memory>> =
        RefCell::new(new_record_map(memory_id::ORGANIC_READINESS_ASSESSMENTS));
    static PROHIBITED_SUBSTANCE_RECORDS: RefCell<StableBTreeMap<String, StableBytes, Memory>> =
        RefCell::new(new_record_map(memory_id::PROHIBITED_SUBSTANCE_RECORDS));
    static BUFFER_ZONES: RefCell<StableBTreeMap<String, StableBytes, Memory>> =
        RefCell::new(new_record_map(memory_id::BUFFER_ZONES));
    static ORGANIC_INPUT_AUDITS: RefCell<StableBTreeMap<String, StableBytes, Memory>> =
        RefCell::new(new_record_map(memory_id::ORGANIC_INPUT_AUDITS));
}

type StableRecordMap = RefCell<StableBTreeMap<String, StableBytes, Memory>>;

fn new_record_map(id: u8) -> StableBTreeMap<String, StableBytes, Memory> {
    MEMORY_MANAGER.with(|manager| StableBTreeMap::init(manager.borrow().get(MemoryId::new(id))))
}

fn new_principal_map(id: u8) -> StableBTreeMap<u8, Principal, Memory> {
    MEMORY_MANAGER.with(|manager| StableBTreeMap::init(manager.borrow().get(MemoryId::new(id))))
}

fn record_map_get(map: &'static LocalKey<StableRecordMap>, key: &String) -> Option<StableBytes> {
    map.with(|map| map.borrow().get(key))
}

fn record_map_contains(map: &'static LocalKey<StableRecordMap>, key: &String) -> bool {
    map.with(|map| map.borrow().contains_key(key))
}

fn record_map_put(map: &'static LocalKey<StableRecordMap>, key: String, bytes: Vec<u8>) {
    map.with(|map| {
        map.borrow_mut().insert(key, StableBytes(bytes));
    });
}

fn record_map_remove(map: &'static LocalKey<StableRecordMap>, key: &str) {
    map.with(|map| {
        map.borrow_mut().remove(&key.to_owned());
    });
}

fn encode_record<T: Serialize>(payload: &T) -> ApiResult<Vec<u8>> {
    encode(payload).map_err(storage_error)
}

/// Strict read: a record that is not at the current version is an error, never
/// a reinterpretation. Migration happens in `post_upgrade`, not on read.
fn decode<T: DeserializeOwned>(bytes: &[u8]) -> ApiResult<T> {
    decode_current(bytes).map_err(storage_error)
}

/// Canister log output. `ic0` traps when called off the IC runtime, so host
/// unit tests run the same code path with the log suppressed rather than
/// forking the logic under `cfg(test)`.
fn log(message: String) {
    #[cfg(target_arch = "wasm32")]
    ic_cdk::api::debug_print(message);
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = message;
    }
}

fn storage_error(error: kokonut_storage::StorageError) -> CoreError {
    match error {
        kokonut_storage::StorageError::UnsupportedVersion(version) => {
            CoreError::UnsupportedRecordVersion(version)
        }
        _ => CoreError::StorageError,
    }
}

fn authenticated_caller() -> ApiResult<Principal> {
    let caller = api::msg_caller();
    if caller == Principal::anonymous() {
        return Err(CoreError::AnonymousCaller);
    }
    Ok(caller)
}

fn membership_key(organization_id: &str, principal: Principal) -> String {
    format!("{organization_id}:{}", principal.to_text())
}

fn audit_key(sequence: u64) -> String {
    format!("{sequence:020}")
}

fn to_profile(profile: StoredProfile) -> Profile {
    Profile {
        principal_id: profile.principal,
        created_at_ns: profile.created_at_ns,
    }
}

fn to_organization(organization: StoredOrganization) -> Organization {
    Organization {
        id: organization.id,
        name: organization.name,
        owner: organization.owner,
        created_at_ns: organization.created_at_ns,
    }
}

fn to_membership(membership: StoredMembership) -> Membership {
    Membership {
        organization_id: membership.organization_id,
        principal_id: membership.principal,
        role: membership.role,
        created_at_ns: membership.created_at_ns,
    }
}

#[query]
fn whoami() -> Principal {
    api::msg_caller()
}

fn authenticated_human_update_caller(idempotency_key: &str) -> ApiResult<Principal> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    validate_idempotency_key(idempotency_key)?;
    Ok(caller)
}

fn authenticated_update_caller(idempotency_key: &str) -> ApiResult<Principal> {
    let caller = authenticated_caller()?;
    validate_idempotency_key(idempotency_key)?;
    Ok(caller)
}

fn require_capability(
    caller: Principal,
    organization_id: &str,
    capability: Capability,
) -> ApiResult<()> {
    let organization = load_organization(organization_id)?;
    let membership = load_membership(organization_id, caller)?;
    if !may_access_organization(caller, &organization, membership.as_ref(), capability) {
        return Err(CoreError::NotFound);
    }
    Ok(())
}

#[update]
fn create_my_profile() -> ApiResult<Profile> {
    let caller = authenticated_caller()?;
    let key = caller.to_text();
    if record_map_contains(&PROFILES, &key) {
        return Err(CoreError::AlreadyExists);
    }
    let now = api::time();
    let profile = StoredProfile {
        principal: caller,
        created_at_ns: now,
    };
    let bytes = encode_record(&profile)?;
    let audit = kokonut_identity::AuditEvent {
        sequence: AUDIT_COUNTER.with(|counter| *counter.borrow().get()),
        actor: caller,
        action: "profile_created".to_owned(),
        subject: AuditSubject::profile(caller),
        occurred_at_ns: now,
    };
    let audit_bytes = encode_record(&audit)?;
    let sequence = audit.sequence;
    let next = sequence.checked_add(1).ok_or(CoreError::StorageError)?;

    // All fallible serialization and counter checks happen before the first map write.
    AUDIT_COUNTER.with(|counter| counter.borrow_mut().set(next));
    record_map_put(&PROFILES, key, bytes);
    AUDIT_EVENTS.with(|events| {
        events
            .borrow_mut()
            .insert(audit_key(sequence), StableBytes(audit_bytes));
    });
    Ok(to_profile(profile))
}

#[update]
fn get_my_profile() -> ApiResult<Profile> {
    let caller = authenticated_caller()?;
    let key = caller.to_text();
    let bytes = record_map_get(&PROFILES, &key).ok_or(CoreError::NotFound)?;
    decode::<StoredProfile>(&bytes.0).map(to_profile)
}

#[update]
fn create_organization(name: String, idempotency_key: String) -> ApiResult<Organization> {
    let caller = authenticated_caller()?;
    let name = name.trim().to_owned();
    if name.is_empty() || name.len() > MAX_NAME_BYTES {
        return Err(CoreError::InvalidInput(
            "name must contain 1–120 UTF-8 bytes".to_owned(),
        ));
    }
    if idempotency_key.len() < 8
        || idempotency_key.len() > MAX_IDEMPOTENCY_KEY_BYTES
        || !idempotency_key
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte))
    {
        return Err(CoreError::InvalidInput(
            "idempotency key must be 8–128 ASCII letters, digits, '-', '_' or '.'".to_owned(),
        ));
    }

    let principal_key = caller.to_text();
    if !record_map_contains(&PROFILES, &principal_key) {
        return Err(CoreError::NotFound);
    }
    let receipt_key = format!("{}:{idempotency_key}", principal_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: OrganizationCreatedReceipt = decode(&bytes.0)?;
        if receipt.request_name != name {
            return Err(CoreError::IdempotencyConflict);
        }
        return get_organization_for_owner(&receipt.organization_id, caller);
    }

    let current = ORGANIZATION_COUNTER.with(|counter| *counter.borrow().get());
    let next = current.checked_add(1).ok_or(CoreError::StorageError)?;
    let id = format!("org-{current:016x}");
    let now = api::time();
    let organization = StoredOrganization {
        id: id.clone(),
        name,
        owner: caller,
        created_at_ns: now,
    };
    let membership = StoredMembership {
        organization_id: id.clone(),
        principal: caller,
        role: MembershipRole::Owner,
        created_at_ns: now,
    };
    let receipt = OrganizationCreatedReceipt {
        request_name: organization.name.clone(),
        organization_id: id.clone(),
    };
    let organization_bytes = encode_record(&organization)?;
    let membership_bytes = encode_record(&membership)?;
    let receipt_bytes = encode_record(&receipt)?;
    let audit = kokonut_identity::AuditEvent {
        sequence: AUDIT_COUNTER.with(|counter| *counter.borrow().get()),
        actor: caller,
        action: "organization_created".to_owned(),
        subject: AuditSubject::organization(id.clone()),
        occurred_at_ns: now,
    };
    let audit_bytes = encode_record(&audit)?;
    let next_audit = audit
        .sequence
        .checked_add(1)
        .ok_or(CoreError::StorageError)?;

    // A single update message is the atomic boundary for org + owner + receipt + audit.
    ORGANIZATION_COUNTER.with(|counter| counter.borrow_mut().set(next));
    AUDIT_COUNTER.with(|counter| counter.borrow_mut().set(next_audit));
    ORGANIZATIONS.with(|organizations| {
        organizations
            .borrow_mut()
            .insert(id.clone(), StableBytes(organization_bytes));
    });
    MEMBERSHIPS.with(|memberships| {
        memberships
            .borrow_mut()
            .insert(membership_key(&id, caller), StableBytes(membership_bytes));
    });
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    AUDIT_EVENTS.with(|events| {
        events
            .borrow_mut()
            .insert(audit_key(audit.sequence), StableBytes(audit_bytes));
    });
    Ok(to_organization(organization))
}

#[update]
fn get_my_organization(organization_id: String) -> ApiResult<Organization> {
    let caller = authenticated_caller()?;
    let bytes = record_map_get(&ORGANIZATIONS, &organization_id).ok_or(CoreError::NotFound)?;
    let organization: StoredOrganization = decode(&bytes.0)?;
    let membership_bytes = MEMBERSHIPS.with(|memberships| {
        memberships
            .borrow()
            .get(&membership_key(&organization_id, caller))
    });
    let membership = membership_bytes
        .as_ref()
        .map(|bytes| decode::<StoredMembership>(&bytes.0))
        .transpose()?;
    if !may_read_organization(caller, &organization, membership.as_ref()) {
        return Err(CoreError::NotFound);
    }
    Ok(to_organization(organization))
}

#[update]
fn get_my_membership(organization_id: String) -> ApiResult<Membership> {
    let caller = authenticated_caller()?;
    let key = membership_key(&organization_id, caller);
    let bytes = record_map_get(&MEMBERSHIPS, &key).ok_or(CoreError::NotFound)?;
    decode::<StoredMembership>(&bytes.0).map(to_membership)
}

fn get_organization_for_owner(organization_id: &str, caller: Principal) -> ApiResult<Organization> {
    let bytes = record_map_get(&ORGANIZATIONS, &organization_id.to_owned())
        .ok_or(CoreError::StorageError)?;
    let organization: StoredOrganization = decode(&bytes.0)?;
    if organization.owner != caller {
        return Err(CoreError::NotFound);
    }
    Ok(to_organization(organization))
}

/// One audit record as exposed to an authorized reader.
#[derive(CandidType, Deserialize, Debug, Eq, PartialEq)]
pub struct AuditEntry {
    pub sequence: u64,
    pub actor: Principal,
    pub action: String,
    pub subject_kind: String,
    pub subject_id: String,
    pub occurred_at_ns: u64,
}

/// A bounded page of audit history.
///
/// `next_after_sequence` is the cursor to pass as `after_sequence` on the next
/// call, or `None` when the end of the log was reached. It advances by the last
/// record *examined*, not the last record *returned*, so a caller cannot stall
/// when a page happens to contain few matches.
#[derive(CandidType, Deserialize, Debug, Eq, PartialEq)]
pub struct AuditPage {
    pub entries: Vec<AuditEntry>,
    pub next_after_sequence: Option<u64>,
    /// How many stored records the call examined to build this page.
    pub scanned: u32,
}

/// A bounded page of the organizations the caller may read.
///
/// The cursor is the last organization *examined*, not the last one returned:
/// a caller whose organizations are sparse in the shared map must still be able
/// to resume after a page that contains fewer than `limit` entries.
#[derive(CandidType, Deserialize, Debug, Eq, PartialEq)]
pub struct OrganizationPage {
    pub entries: Vec<Organization>,
    pub next_after_organization_id: Option<String>,
    /// How many stored records the call examined to build this page.
    pub scanned: u32,
}

/// A bounded page of one organization's locations.
#[derive(CandidType, Deserialize, Debug, PartialEq)]
pub struct LocationPage {
    pub entries: Vec<Location>,
    pub next_after_location_id: Option<String>,
    /// How many stored records the call examined to build this page.
    pub scanned: u32,
}

/// A bounded page of one organization's farms.
#[derive(CandidType, Deserialize, Debug, PartialEq)]
pub struct FarmPage {
    pub entries: Vec<Farm>,
    pub next_after_farm_id: Option<String>,
    /// How many stored records the call examined to build this page.
    pub scanned: u32,
}

/// The farm half of an atomic location-and-farm setup.
///
/// It has no organization or location id: both are derived from the location
/// created in the same call, so a caller cannot name a foreign parent.
#[derive(CandidType, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FarmSetupInput {
    pub name: String,
    pub slug: String,
}

/// One atomic location-and-farm setup request.
#[derive(CandidType, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LocationFarmSetupInput {
    pub location: LocationInput,
    pub farm: FarmSetupInput,
}

/// The two records created by one atomic setup.
#[derive(CandidType, Deserialize, Debug, PartialEq)]
pub struct LocationFarmSetup {
    pub location: Location,
    pub farm: Farm,
}

/// Idempotency receipt for the atomic setup. The slugs are the request identity,
/// matching the single-record create methods: a replay with the same key and
/// slugs returns the original pair, and a different request conflicts.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct LocationFarmSetupReceipt {
    organization_id: String,
    location_slug: String,
    farm_slug: String,
    location_id: String,
    farm_id: String,
}

/// Observable storage state. Exposes no record content, only versions and the
/// migration frontier, so operators can see whether a build is mid-migration.
#[derive(CandidType, Deserialize, Debug, Eq, PartialEq)]
pub struct StorageState {
    pub current_record_version: u16,
    pub first_supported_version: u16,
    pub migration_target_version: u16,
    /// `None` when no record has been migrated by a sweep yet.
    pub migrated_through_sequence: Option<u64>,
}

#[query]
fn storage_state() -> StorageState {
    StorageState {
        current_record_version: kokonut_storage::CURRENT_RECORD_VERSION,
        first_supported_version: kokonut_storage::FIRST_SUPPORTED_VERSION,
        migration_target_version: MIGRATION_TARGET_VERSION.with(|cell| *cell.borrow().get()) as u16,
        migrated_through_sequence: read_cursor(),
    }
}

/// Returns the last successfully migrated sequence.
///
/// The cell stores `sequence + 1` so that `0` can mean "no sweep has run".
/// Undoing that offset here keeps the stored encoding in one place.
fn read_cursor() -> Option<u64> {
    let stored = MIGRATION_CURSOR.with(|cell| *cell.borrow().get());
    stored.checked_sub(1)
}

fn write_cursor(sequence: Option<u64>) {
    let stored = sequence.map(|sequence| sequence + 1).unwrap_or(0);
    MIGRATION_CURSOR.with(|cell| {
        cell.borrow_mut().set(stored);
    });
}

fn migration_progress() -> MigrationProgress {
    MigrationProgress {
        target_version: MIGRATION_TARGET_VERSION.with(|cell| *cell.borrow().get()) as u16,
        through_sequence: read_cursor(),
    }
}

/// Fetches up to `limit` audit records ordered after `after`.
///
/// Audit keys are zero-padded sequence numbers, so byte order equals sequence
/// order and a range scan is a correct, bounded page.
fn fetch_audit_batch(after: Option<u64>, limit: usize) -> Vec<(u64, Vec<u8>)> {
    AUDIT_EVENTS.with(|events| {
        let events = events.borrow();
        let page: Vec<(String, StableBytes)> = match after {
            Some(sequence) => events
                .range(audit_key(sequence + 1)..)
                .take(limit)
                .map(|entry| (entry.key().clone(), entry.value().clone()))
                .collect(),
            None => events
                .iter()
                .take(limit)
                .map(|entry| (entry.key().clone(), entry.value().clone()))
                .collect(),
        };
        page.into_iter()
            .filter_map(|(key, bytes)| key.parse::<u64>().ok().map(|sequence| (sequence, bytes.0)))
            .collect()
    })
}

fn store_migrated_audit(sequence: u64, bytes: &[u8]) {
    AUDIT_EVENTS.with(|events| {
        events
            .borrow_mut()
            .insert(audit_key(sequence), StableBytes(bytes.to_vec()));
    });
}

fn subject_kind_label(kind: kokonut_identity::AuditSubjectKind) -> String {
    use kokonut_identity::AuditSubjectKind;
    match kind {
        AuditSubjectKind::Profile => "profile",
        AuditSubjectKind::Organization => "organization",
        AuditSubjectKind::Membership => "membership",
        AuditSubjectKind::Location => "location",
        AuditSubjectKind::Farm => "farm",
        AuditSubjectKind::Observation => "observation",
        AuditSubjectKind::Other => "other",
        AuditSubjectKind::MetricValue => "metric_value",
        AuditSubjectKind::AttestationIntent => "attestation_intent",
        AuditSubjectKind::Circle => "circle",
        AuditSubjectKind::Role => "role",
        AuditSubjectKind::Assignment => "assignment",
        AuditSubjectKind::AuthorityDomain => "authority_domain",
        AuditSubjectKind::Tension => "tension",
        AuditSubjectKind::Proposal => "proposal",
        AuditSubjectKind::ProposalObjection => "proposal_objection",
        AuditSubjectKind::ProposalReview => "proposal_review",
        AuditSubjectKind::ProposalDecision => "proposal_decision",
        AuditSubjectKind::Agent => "agent",
        AuditSubjectKind::AgentDelegation => "agent_delegation",
        AuditSubjectKind::AgentTask => "agent_task",
        AuditSubjectKind::AgentAction => "agent_action",
        AuditSubjectKind::FarmActivity => "farm_activity",
    }
    .to_owned()
}

fn to_audit_entry(event: &kokonut_identity::AuditEvent) -> AuditEntry {
    AuditEntry {
        sequence: event.sequence,
        actor: event.actor,
        action: event.action.clone(),
        subject_kind: subject_kind_label(event.subject.kind),
        subject_id: event.subject.id.clone(),
        occurred_at_ns: event.occurred_at_ns,
    }
}

fn resolve_page_limit(limit: Option<u16>) -> ApiResult<usize> {
    match limit {
        None => Ok(usize::from(AUDIT_PAGE_DEFAULT)),
        Some(0) => Err(CoreError::InvalidInput(
            "limit must be between 1 and 100".to_owned(),
        )),
        Some(requested) if requested > AUDIT_PAGE_MAX => Err(CoreError::InvalidInput(format!(
            "limit must be between 1 and {AUDIT_PAGE_MAX}"
        ))),
        Some(requested) => Ok(usize::from(requested)),
    }
}

/// Walks the audit log from `after`, returning the records `visible` accepts.
///
/// Every stored record is decoded strictly. A record that is not at the current
/// version fails the read rather than being skipped: an audit page that quietly
/// omits history would be worse than one that reports an incomplete migration.
fn scan_audit<F>(after: Option<u64>, limit: usize, mut visible: F) -> ApiResult<AuditPage>
where
    F: FnMut(&kokonut_identity::AuditEvent) -> bool,
{
    let mut entries: Vec<AuditEntry> = Vec::new();
    let mut cursor = after;
    let mut scanned: usize = 0;
    let mut reached_end = false;
    let mut more_pending = false;

    while scanned < AUDIT_SCAN_BUDGET && entries.len() < limit {
        let request = AUDIT_SCAN_BUDGET - scanned;
        let batch = fetch_audit_batch(cursor, request);
        if batch.is_empty() {
            reached_end = true;
            break;
        }

        let batch_len = batch.len();
        let mut consumed = 0usize;
        for (sequence, bytes) in batch {
            if entries.len() >= limit || scanned >= AUDIT_SCAN_BUDGET {
                break;
            }
            consumed += 1;
            scanned += 1;
            cursor = Some(sequence);
            let event: kokonut_identity::AuditEvent = decode(&bytes)?;
            if visible(&event) {
                entries.push(to_audit_entry(&event));
            }
        }

        if consumed < batch_len {
            more_pending = true;
        }
        if batch_len < request {
            reached_end = true;
            break;
        }
        if more_pending {
            break;
        }
    }

    let next_after_sequence = if reached_end && !more_pending {
        None
    } else {
        cursor
    };
    Ok(AuditPage {
        entries,
        next_after_sequence,
        scanned: scanned as u32,
    })
}

#[cfg(feature = "budget-instrumentation")]
fn phase5_budget(label: &str, instructions_before: u64, stable_pages_before: u64) {
    let instructions_after = api::instruction_counter();
    let stable_pages_after = ic_cdk::stable::stable_size();
    log(format!(
        "phase5_budget label={label} instructions={} stable_pages_before={stable_pages_before} stable_pages_after={stable_pages_after} stable_pages_delta={}",
        instructions_after.saturating_sub(instructions_before),
        stable_pages_after.saturating_sub(stable_pages_before),
    ));
}

#[cfg(feature = "budget-instrumentation")]
fn phase5_instructions_before() -> u64 {
    api::instruction_counter()
}

#[cfg(feature = "budget-instrumentation")]
fn phase5_stable_pages_before() -> u64 {
    ic_cdk::stable::stable_size()
}
#[cfg(feature = "budget-instrumentation")]
fn phase6_budget(label: &str, instructions_before: u64, stable_pages_before: u64) {
    let instructions_after = api::instruction_counter();
    let stable_pages_after = ic_cdk::stable::stable_size();
    log(format!(
        "phase6_budget label={label} instructions={} stable_pages_before={stable_pages_before} stable_pages_after={stable_pages_after} stable_pages_delta={}",
        instructions_after.saturating_sub(instructions_before),
        stable_pages_after.saturating_sub(stable_pages_before),
    ));
}

#[cfg(feature = "budget-instrumentation")]
fn phase6_instructions_before() -> u64 {
    api::instruction_counter()
}

#[cfg(feature = "budget-instrumentation")]
fn phase6_stable_pages_before() -> u64 {
    ic_cdk::stable::stable_size()
}
#[cfg(feature = "budget-instrumentation")]
fn phase7_budget(label: &str, instructions_before: u64, stable_pages_before: u64) {
    let instructions_after = api::instruction_counter();
    let stable_pages_after = ic_cdk::stable::stable_size();
    log(format!(
        "phase7_budget label={label} instructions={} stable_pages_before={stable_pages_before} stable_pages_after={stable_pages_after} stable_pages_delta={}",
        instructions_after.saturating_sub(instructions_before),
        stable_pages_after.saturating_sub(stable_pages_before),
    ));
}

#[cfg(feature = "budget-instrumentation")]
fn phase7_instructions_before() -> u64 {
    api::instruction_counter()
}

#[cfg(feature = "budget-instrumentation")]
fn phase7_stable_pages_before() -> u64 {
    ic_cdk::stable::stable_size()
}

fn event_concerns_organization(
    event: &kokonut_identity::AuditEvent,
    organization_id: &str,
) -> bool {
    use kokonut_identity::AuditSubjectKind;
    match event.subject.kind {
        AuditSubjectKind::Organization => event.subject.id == organization_id,
        AuditSubjectKind::Observation
        | AuditSubjectKind::MetricValue
        | AuditSubjectKind::AttestationIntent
        // Governance circles/roles carry `{organization_id}/...` subject ids,
        // appended after the pre-existing kinds.
        | AuditSubjectKind::Circle
        | AuditSubjectKind::Role
        // Governance assignments/authority domains carry `{organization_id}/...`
        // subject ids, appended after the pre-existing kinds.
        | AuditSubjectKind::Assignment
        | AuditSubjectKind::AuthorityDomain
        // Governance tensions share the `{organization_id}/{key}` convention.
        | AuditSubjectKind::Tension
        // Proposal records + append-only decisions share `{organization_id}/...`.
        | AuditSubjectKind::Proposal
        | AuditSubjectKind::ProposalObjection
        | AuditSubjectKind::ProposalReview
        | AuditSubjectKind::ProposalDecision
        | AuditSubjectKind::AgentDelegation
        | AuditSubjectKind::AgentTask
        | AuditSubjectKind::AgentAction
        | AuditSubjectKind::FarmActivity => {
            event.subject.id.starts_with(&format!("{organization_id}/"))
        }
        _ => false,
    }
}

fn event_concerns_principal(event: &kokonut_identity::AuditEvent, caller: Principal) -> bool {
    use kokonut_identity::AuditSubjectKind;
    // "About me" is records I produced plus records about my own profile. A
    // record about another organization is not visible here even when this
    // caller appears as an actor in it.
    event.actor == caller
        || (matches!(event.subject.kind, AuditSubjectKind::Profile)
            && event.subject.id == caller.to_text())
}

/// Reads the audit history of one organization.
///
/// This is an update call, not a query: audit history is organization-private
/// and a query response can be observed or replayed outside the UI that
/// requested it (ADR-ICP-009). A caller without read authority receives
/// `NotFound` so the existence of an organization is not disclosed.
#[update]
fn list_organization_audit(
    organization_id: String,
    after_sequence: Option<u64>,
    limit: Option<u16>,
) -> ApiResult<AuditPage> {
    let caller = authenticated_caller()?;
    let limit = resolve_page_limit(limit)?;

    // Not `may_read_organization`: reading an organization's audit is its own
    // capability, so a caller allowed to read the organization is not thereby
    // allowed to read what happened inside it.
    require_capability(caller, &organization_id, Capability::ReadOrganizationAudit)?;

    scan_audit(after_sequence, limit, |event| {
        event_concerns_organization(event, &organization_id)
    })
}

/// Reads the caller's own audit history: records they produced and records about
/// their own profile. Also an update call, for the same reason.
#[update]
fn list_my_audit(after_sequence: Option<u64>, limit: Option<u16>) -> ApiResult<AuditPage> {
    let caller = authenticated_caller()?;
    let limit = resolve_page_limit(limit)?;
    // Ops configuration has no organization scope. A current, non-agent
    // controller may read the controller-wide ops audit trail, including
    // entries written by a predecessor controller. Non-controllers still see
    // only their own actor/profile history.
    let controller_ops_audit = ic_cdk::api::is_controller(&caller)
        && !record_map_contains(&AGENT_REGISTRATIONS, &agent_key(caller));

    scan_audit(after_sequence, limit, |event| {
        event_concerns_principal(event, caller)
            || (controller_ops_audit
                && event.subject.kind == kokonut_identity::AuditSubjectKind::Other
                && event.subject.id.starts_with("ops/"))
    })
}

/// Runs one bounded migration sweep.
///
/// Called from `post_upgrade`. It never migrates more than
/// `MIGRATION_BATCH_LIMIT` records, and the durable cursor advances only behind
/// records that were successfully rewritten, so an interrupted sweep resumes
/// where it stopped instead of restarting or skipping.
fn sweep_audit_records() -> Result<(), CoreError> {
    let steps = audit_migration_steps();
    let outcome = run_bounded_migration(
        migration_progress(),
        MIGRATION_BATCH_LIMIT,
        &steps,
        fetch_audit_batch,
        store_migrated_audit,
    )
    .map_err(storage_error)?;

    write_cursor(outcome.progress.through_sequence);
    MIGRATION_TARGET_VERSION.with(|cell| {
        cell.borrow_mut()
            .set(u64::from(outcome.progress.target_version));
    });

    log(format!(
        "storage migration: {} migrated, {} already current, through {:?}, complete={}",
        outcome.migrated,
        outcome.already_current,
        outcome.progress.through_sequence,
        outcome.complete
    ));
    Ok(())
}

// ---------------------------------------------------------------------------
// Phase 5 governance: durable circles and roles.
//
// The stable-memory maps hold the pure `kokonut_governance` records under
// appended IDs 32 (circles) and 33 (roles). The pure kernel owns validation and
// transitions; this section owns persistence, idempotency, audit and paged
// reads. Authority for writes comes from the governance capabilities added in
// the authorization PR; this section only stores what authorized callers submit.
// ---------------------------------------------------------------------------

#[derive(CandidType, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GovernanceCircleInput {
    pub organization_id: String,
    pub circle_key: String,
    pub name: String,
    pub purpose: String,
    pub description: Option<String>,
    pub parent_circle_key: Option<String>,
    pub scope_type: ScopeType,
    pub scope_id: Option<String>,
}

#[derive(CandidType, Deserialize, Debug, Eq, PartialEq)]
pub struct GovernanceCirclePage {
    pub entries: Vec<Circle>,
    pub next_after_circle_key: Option<String>,
    pub scanned: u32,
}

#[derive(CandidType, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GovernanceRoleInput {
    pub organization_id: String,
    pub circle_key: String,
    pub role_key: String,
    pub name: String,
    pub purpose: String,
    pub effective_from_ns: Option<u64>,
    pub effective_until_ns: Option<u64>,
}

#[derive(CandidType, Deserialize, Debug, Eq, PartialEq)]
pub struct GovernanceRolePage {
    pub entries: Vec<Role>,
    pub next_after_role_key: Option<String>,
    pub scanned: u32,
}

fn governance_input_error(error: kokonut_governance::GovernanceError) -> CoreError {
    CoreError::InvalidInput(error.message())
}

fn governance_circle_key(organization_id: &str, circle_key: &str) -> String {
    format!("govcircle:{organization_id}:{circle_key}")
}

fn governance_role_key(organization_id: &str, circle_key: &str, role_key: &str) -> String {
    format!("govrole:{organization_id}:{circle_key}:{role_key}")
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct GovernanceCircleReceipt {
    organization_id: String,
    circle_key: String,
    name: String,
    purpose: String,
    description: Option<String>,
    parent_circle_key: Option<String>,
    scope_type: ScopeType,
    scope_id: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct GovernanceRoleReceipt {
    organization_id: String,
    circle_key: String,
    role_key: String,
    name: String,
    purpose: String,
    effective_from_ns: Option<u64>,
    effective_until_ns: Option<u64>,
}

#[update]
fn create_governance_circle(
    input: GovernanceCircleInput,
    idempotency_key: String,
) -> ApiResult<Circle> {
    let caller = authenticated_update_caller(&idempotency_key)?;
    // NotFound, not Unauthorized: a caller outside the tenant learns nothing
    // about whether the circle exists.
    require_capability(caller, &input.organization_id, Capability::ManageGovernance)?;

    let receipt_key = receipt_key("governance_circle", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: GovernanceCircleReceipt = decode(&bytes.0)?;
        if receipt.organization_id != input.organization_id
            || receipt.circle_key != input.circle_key
            || receipt.name != input.name
            || receipt.purpose != input.purpose
            || receipt.description != input.description
            || receipt.parent_circle_key != input.parent_circle_key
            || receipt.scope_type != input.scope_type
            || receipt.scope_id != input.scope_id
        {
            return Err(CoreError::IdempotencyConflict);
        }
        let stored = GOVERNANCE_CIRCLES
            .with(|circles| {
                circles.borrow().get(&governance_circle_key(
                    &input.organization_id,
                    &input.circle_key,
                ))
            })
            .ok_or(CoreError::NotFound)?;
        return decode(&stored.0);
    }

    let key = governance_circle_key(&input.organization_id, &input.circle_key);
    if record_map_contains(&GOVERNANCE_CIRCLES, &key) {
        return Err(CoreError::AlreadyExists);
    }

    let now = api::time();
    // The pure kernel owns validation; construction returns a Draft circle.
    let circle = Circle::new(
        input.circle_key.clone(),
        input.name.clone(),
        input.purpose.clone(),
        input.description.clone(),
        input.parent_circle_key.clone(),
        input.scope_type,
        input.scope_id.clone(),
        caller,
        now,
    )
    .map_err(governance_input_error)?;
    let circle_bytes = encode_record(&circle)?;
    let receipt_bytes = encode_record(&GovernanceCircleReceipt {
        organization_id: input.organization_id.clone(),
        circle_key: input.circle_key.clone(),
        name: input.name.clone(),
        purpose: input.purpose.clone(),
        description: input.description.clone(),
        parent_circle_key: input.parent_circle_key.clone(),
        scope_type: input.scope_type,
        scope_id: input.scope_id.clone(),
    })?;

    record_map_put(
        &GOVERNANCE_CIRCLES,
        governance_circle_key(&input.organization_id, &input.circle_key),
        circle_bytes,
    );
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "governance_circle_created",
        AuditSubject::circle(format!("{}/{}", input.organization_id, input.circle_key)),
        now,
    )?;
    Ok(circle)
}

#[query]
fn get_governance_circle(organization_id: String, circle_key: String) -> ApiResult<Circle> {
    let caller = authenticated_caller()?;
    require_capability(caller, &organization_id, Capability::ReadGovernance)?;
    let stored = GOVERNANCE_CIRCLES
        .with(|circles| {
            circles
                .borrow()
                .get(&governance_circle_key(&organization_id, &circle_key))
        })
        .ok_or(CoreError::NotFound)?;
    decode(&stored.0)
}

#[query]
fn list_governance_circles(
    organization_id: String,
    after_circle_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<GovernanceCirclePage> {
    let caller = authenticated_caller()?;
    require_capability(caller, &organization_id, Capability::ReadGovernance)?;
    let limit = resolve_page_limit(limit)?;
    let prefix = format!("govcircle:{organization_id}:");
    let start = match after_circle_key.as_deref() {
        Some(after) => RangeBound::Excluded(governance_circle_key(&organization_id, after)),
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = GOVERNANCE_CIRCLES.with(|circles| {
        let circles = circles.borrow();
        circles
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<Circle>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_circle_key = if has_more {
        entries.last().map(|circle| circle.circle_key.clone())
    } else {
        None
    };
    Ok(GovernanceCirclePage {
        entries,
        next_after_circle_key,
        scanned,
    })
}

#[update]
fn create_governance_role(input: GovernanceRoleInput, idempotency_key: String) -> ApiResult<Role> {
    let caller = authenticated_update_caller(&idempotency_key)?;
    require_capability(caller, &input.organization_id, Capability::ManageGovernance)?;
    let stored = GOVERNANCE_CIRCLES
        .with(|circles| {
            circles.borrow().get(&governance_circle_key(
                &input.organization_id,
                &input.circle_key,
            ))
        })
        .ok_or(CoreError::NotFound)?;
    let _circle: Circle = decode(&stored.0)?;

    let receipt_key = receipt_key("governance_role", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: GovernanceRoleReceipt = decode(&bytes.0)?;
        if receipt.organization_id != input.organization_id
            || receipt.circle_key != input.circle_key
            || receipt.role_key != input.role_key
            || receipt.name != input.name
            || receipt.purpose != input.purpose
            || receipt.effective_from_ns != input.effective_from_ns
            || receipt.effective_until_ns != input.effective_until_ns
        {
            return Err(CoreError::IdempotencyConflict);
        }
        let stored = GOVERNANCE_ROLES
            .with(|roles| {
                roles.borrow().get(&governance_role_key(
                    &input.organization_id,
                    &input.circle_key,
                    &input.role_key,
                ))
            })
            .ok_or(CoreError::NotFound)?;
        return decode(&stored.0);
    }

    let key = governance_role_key(&input.organization_id, &input.circle_key, &input.role_key);
    if record_map_contains(&GOVERNANCE_ROLES, &key) {
        return Err(CoreError::AlreadyExists);
    }

    let now = api::time();
    // The pure kernel owns validation; construction returns a Draft role.
    let role = Role::new(
        input.role_key.clone(),
        input.name.clone(),
        input.purpose.clone(),
        input.circle_key.clone(),
        input.effective_from_ns,
        input.effective_until_ns,
        caller,
        now,
    )
    .map_err(governance_input_error)?;
    let role_bytes = encode_record(&role)?;
    let receipt_bytes = encode_record(&GovernanceRoleReceipt {
        organization_id: input.organization_id.clone(),
        circle_key: input.circle_key.clone(),
        role_key: input.role_key.clone(),
        name: input.name.clone(),
        purpose: input.purpose.clone(),
        effective_from_ns: input.effective_from_ns,
        effective_until_ns: input.effective_until_ns,
    })?;

    record_map_put(&GOVERNANCE_ROLES, key, role_bytes);
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "governance_role_created",
        AuditSubject::role(format!(
            "{}/{}/{}",
            input.organization_id, input.circle_key, input.role_key
        )),
        now,
    )?;
    Ok(role)
}

#[query]
fn get_governance_role(
    organization_id: String,
    circle_key: String,
    role_key: String,
) -> ApiResult<Role> {
    let caller = authenticated_caller()?;
    require_capability(caller, &organization_id, Capability::ReadGovernance)?;
    let stored = GOVERNANCE_ROLES
        .with(|roles| {
            roles.borrow().get(&governance_role_key(
                &organization_id,
                &circle_key,
                &role_key,
            ))
        })
        .ok_or(CoreError::NotFound)?;
    decode(&stored.0)
}

#[query]
fn list_governance_roles(
    organization_id: String,
    circle_key: String,
    after_role_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<GovernanceRolePage> {
    let caller = authenticated_caller()?;
    require_capability(caller, &organization_id, Capability::ReadGovernance)?;
    let limit = resolve_page_limit(limit)?;
    let prefix = format!("govrole:{organization_id}:{circle_key}:");
    let start = match after_role_key.as_deref() {
        Some(after) => {
            RangeBound::Excluded(governance_role_key(&organization_id, &circle_key, after))
        }
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = GOVERNANCE_ROLES.with(|roles| {
        let roles = roles.borrow();
        roles
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<Role>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_role_key = if has_more {
        entries.last().map(|role| role.role_key.clone())
    } else {
        None
    };
    Ok(GovernanceRolePage {
        entries,
        next_after_role_key,
        scanned,
    })
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct GovernanceTensionTransitionReceipt {
    organization_id: String,
    tension_key: String,
    reason: String,
    result: Tension,
}

#[update]
fn submit_governance_tension(
    organization_id: String,
    tension_key: String,
    reason: String,
    idempotency_key: String,
) -> ApiResult<Tension> {
    let caller = authenticated_update_caller(&idempotency_key)?;
    require_capability(caller, &organization_id, Capability::ManageGovernance)?;

    let receipt_key = receipt_key("governance_tension_submit", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: GovernanceTensionTransitionReceipt = decode(&bytes.0)?;
        if receipt.organization_id != organization_id
            || receipt.tension_key != tension_key
            || receipt.reason != reason
        {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }

    let key = governance_tension_key(&organization_id, &tension_key);
    let stored = record_map_get(&GOVERNANCE_TENSIONS, &key).ok_or(CoreError::NotFound)?;
    let mut tension: Tension = decode(&stored.0)?;
    let actor = ActorContext::human(caller).map_err(governance_transition_error)?;
    let now = api::time();
    tension
        .submit(&actor, now, &reason)
        .map_err(governance_transition_error)?;
    let result = tension.clone();
    let bytes = encode_record(&tension)?;
    record_map_put(&GOVERNANCE_TENSIONS, key, bytes);
    let receipt_bytes = encode_record(&GovernanceTensionTransitionReceipt {
        organization_id: organization_id.clone(),
        tension_key: tension_key.clone(),
        reason: reason.clone(),
        result: result.clone(),
    })?;
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "governance_tension_submitted",
        AuditSubject::tension(format!("{organization_id}/{tension_key}")),
        now,
    )?;
    Ok(result)
}

#[update]
fn triage_governance_tension(
    organization_id: String,
    tension_key: String,
    reason: String,
    idempotency_key: String,
) -> ApiResult<Tension> {
    let caller = authenticated_update_caller(&idempotency_key)?;
    require_capability(caller, &organization_id, Capability::ReviewGovernance)?;

    let receipt_key = receipt_key("governance_tension_triage", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: GovernanceTensionTransitionReceipt = decode(&bytes.0)?;
        if receipt.organization_id != organization_id
            || receipt.tension_key != tension_key
            || receipt.reason != reason
        {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }

    let key = governance_tension_key(&organization_id, &tension_key);
    let stored = record_map_get(&GOVERNANCE_TENSIONS, &key).ok_or(CoreError::NotFound)?;
    let mut tension: Tension = decode(&stored.0)?;
    let actor = ActorContext::human(caller).map_err(governance_transition_error)?;
    let now = api::time();
    tension
        .triage(&actor, now, &reason)
        .map_err(governance_transition_error)?;
    let result = tension.clone();
    let bytes = encode_record(&tension)?;
    record_map_put(&GOVERNANCE_TENSIONS, key, bytes);
    let receipt_bytes = encode_record(&GovernanceTensionTransitionReceipt {
        organization_id: organization_id.clone(),
        tension_key: tension_key.clone(),
        reason: reason.clone(),
        result: result.clone(),
    })?;
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "governance_tension_triaged",
        AuditSubject::tension(format!("{organization_id}/{tension_key}")),
        now,
    )?;
    Ok(result)
}

// ---------------------------------------------------------------------------
// Phase 5 PR #4: durable governance assignments + authority domains.
//
// Assignments record who holds a role and under what bounded window, recusal
// and separation-of-duties state; authority domains record bounded described
// authority attached to a role. Both are organization-scoped durable records;
// appended stable memory IDs 34/35. The pure `kokonut_governance` kernel owns
// validation and transitions; this section owns persistence, idempotency,
// audit and paged reads. Authority comes from `kokonut-policy` governance
// capabilities; authority *levels* grant no capability.
// ---------------------------------------------------------------------------

#[derive(CandidType, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GovernanceAssignmentInput {
    pub organization_id: String,
    pub assignment_key: String,
    pub circle_key: String,
    pub role_key: String,
    pub principal: Principal,
    pub assignment_type: AssignmentType,
    pub mandate: Option<String>,
    pub effective_from_ns: Option<u64>,
    pub effective_until_ns: Option<u64>,
}

#[derive(CandidType, Deserialize, Debug, Eq, PartialEq)]
pub struct GovernanceAssignmentPage {
    pub entries: Vec<Assignment>,
    pub next_after_assignment_key: Option<String>,
    pub scanned: u32,
}

#[derive(CandidType, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GovernanceAuthorityDomainInput {
    pub organization_id: String,
    pub domain_key: String,
    pub role_key: String,
    pub domain_type: String,
    pub authority_level: AuthorityLevel,
    pub requires_human_approval: bool,
}

#[derive(CandidType, Deserialize, Debug, Eq, PartialEq)]
pub struct GovernanceAuthorityDomainPage {
    pub entries: Vec<AuthorityDomain>,
    pub next_after_domain_key: Option<String>,
    pub scanned: u32,
}

/// Durable assignment envelope. `circle_key` disambiguates which per-circle
/// role `Assignment::role_key` names; the pure kernel record cannot carry it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct StoredGovernanceAssignment {
    circle_key: String,
    assignment: Assignment,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct GovernanceAssignmentReceipt {
    organization_id: String,
    assignment_key: String,
    circle_key: String,
    role_key: String,
    principal: Principal,
    assignment_type: AssignmentType,
    mandate: Option<String>,
    effective_from_ns: Option<u64>,
    effective_until_ns: Option<u64>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct GovernanceAssignmentActivationReceipt {
    organization_id: String,
    assignment_key: String,
    reason: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct GovernanceAuthorityDomainReceipt {
    organization_id: String,
    domain_key: String,
    role_key: String,
    domain_type: String,
    authority_level: AuthorityLevel,
    requires_human_approval: bool,
}

fn governance_assignment_key(organization_id: &str, assignment_key: &str) -> String {
    format!("govassign:{organization_id}:{assignment_key}")
}

fn governance_authority_domain_key(organization_id: &str, domain_key: &str) -> String {
    format!("govdomain:{organization_id}:{domain_key}")
}

fn governance_transition_error(error: kokonut_governance::GovernanceError) -> CoreError {
    CoreError::InvalidInput(error.message())
}

#[update]
fn create_governance_assignment(
    input: GovernanceAssignmentInput,
    idempotency_key: String,
) -> ApiResult<Assignment> {
    let caller = authenticated_update_caller(&idempotency_key)?;
    require_capability(caller, &input.organization_id, Capability::ManageGovernance)?;

    if input.principal == Principal::anonymous() {
        return Err(CoreError::InvalidInput(
            "principal must identify a real principal".to_owned(),
        ));
    }

    // The assignment names a role; the per-circle role key must exist in the
    // named circle within this organization. Circle/role key reuse across
    // organizations or circles is disjoint.
    let circle_map_key = governance_circle_key(&input.organization_id, &input.circle_key);
    if !record_map_contains(&GOVERNANCE_CIRCLES, &circle_map_key) {
        return Err(CoreError::NotFound);
    }
    let role_map_key =
        governance_role_key(&input.organization_id, &input.circle_key, &input.role_key);
    if !record_map_contains(&GOVERNANCE_ROLES, &role_map_key) {
        return Err(CoreError::NotFound);
    }

    let receipt_key = receipt_key("governance_assignment", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: GovernanceAssignmentReceipt = decode(&bytes.0)?;
        if receipt.organization_id != input.organization_id
            || receipt.assignment_key != input.assignment_key
            || receipt.circle_key != input.circle_key
            || receipt.role_key != input.role_key
            || receipt.principal != input.principal
            || receipt.assignment_type != input.assignment_type
            || receipt.mandate != input.mandate
            || receipt.effective_from_ns != input.effective_from_ns
            || receipt.effective_until_ns != input.effective_until_ns
        {
            return Err(CoreError::IdempotencyConflict);
        }
        let stored = GOVERNANCE_ASSIGNMENTS
            .with(|assignments| {
                assignments.borrow().get(&governance_assignment_key(
                    &input.organization_id,
                    &input.assignment_key,
                ))
            })
            .ok_or(CoreError::NotFound)?;
        let stored: StoredGovernanceAssignment = decode(&stored.0)?;
        return Ok(stored.assignment);
    }

    let key = governance_assignment_key(&input.organization_id, &input.assignment_key);
    if record_map_contains(&GOVERNANCE_ASSIGNMENTS, &key) {
        return Err(CoreError::AlreadyExists);
    }

    let now = api::time();
    let assignment = Assignment::new(
        input.assignment_key.clone(),
        input.role_key.clone(),
        input.principal,
        input.assignment_type,
        caller,
        input.mandate.clone(),
        input.effective_from_ns,
        input.effective_until_ns,
        now,
    )
    .map_err(governance_input_error)?;
    let stored = StoredGovernanceAssignment {
        circle_key: input.circle_key.clone(),
        assignment: assignment.clone(),
    };
    let stored_bytes = encode_record(&stored)?;
    let receipt_bytes = encode_record(&GovernanceAssignmentReceipt {
        organization_id: input.organization_id.clone(),
        assignment_key: input.assignment_key.clone(),
        circle_key: input.circle_key.clone(),
        role_key: input.role_key.clone(),
        principal: input.principal,
        assignment_type: input.assignment_type,
        mandate: input.mandate.clone(),
        effective_from_ns: input.effective_from_ns,
        effective_until_ns: input.effective_until_ns,
    })?;

    GOVERNANCE_ASSIGNMENTS.with(|assignments| {
        assignments
            .borrow_mut()
            .insert(key, StableBytes(stored_bytes));
    });
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "governance_assignment_created",
        AuditSubject::assignment(format!(
            "{}/{}",
            input.organization_id, input.assignment_key
        )),
        now,
    )?;
    Ok(assignment)
}

#[query]
fn get_governance_assignment(
    organization_id: String,
    assignment_key: String,
) -> ApiResult<Assignment> {
    let caller = authenticated_caller()?;
    require_capability(caller, &organization_id, Capability::ReadGovernance)?;
    let stored = GOVERNANCE_ASSIGNMENTS
        .with(|assignments| {
            assignments.borrow().get(&governance_assignment_key(
                &organization_id,
                &assignment_key,
            ))
        })
        .ok_or(CoreError::NotFound)?;
    let stored: StoredGovernanceAssignment = decode(&stored.0)?;
    Ok(stored.assignment)
}

#[query]
fn list_governance_assignments(
    organization_id: String,
    after_assignment_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<GovernanceAssignmentPage> {
    let caller = authenticated_caller()?;
    require_capability(caller, &organization_id, Capability::ReadGovernance)?;
    let limit = resolve_page_limit(limit)?;
    let prefix = format!("govassign:{organization_id}:");
    let start = match after_assignment_key.as_deref() {
        Some(after) => RangeBound::Excluded(governance_assignment_key(&organization_id, after)),
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = GOVERNANCE_ASSIGNMENTS.with(|assignments| {
        let assignments = assignments.borrow();
        assignments
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<StoredGovernanceAssignment>(&bytes.0).map(|stored| stored.assignment))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_assignment_key = if has_more {
        entries
            .last()
            .map(|assignment| assignment.assignment_key.clone())
    } else {
        None
    };
    Ok(GovernanceAssignmentPage {
        entries,
        next_after_assignment_key,
        scanned,
    })
}

/// `Proposed -> Active`, with independent human approval, separation of
/// duties, clear recusal, valid effective window and active role/circle.
/// Canister authority (`ReviewGovernance`) is checked first; the pure kernel
/// re-checks lifecycle invariants.
#[update]
fn activate_governance_assignment(
    organization_id: String,
    assignment_key: String,
    reason: String,
    idempotency_key: String,
) -> ApiResult<Assignment> {
    let caller = authenticated_update_caller(&idempotency_key)?;
    require_capability(caller, &organization_id, Capability::ReviewGovernance)?;

    let receipt_key = receipt_key("governance_assignment_activation", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: GovernanceAssignmentActivationReceipt = decode(&bytes.0)?;
        if receipt.organization_id != organization_id
            || receipt.assignment_key != assignment_key
            || receipt.reason != reason
        {
            return Err(CoreError::IdempotencyConflict);
        }
        let stored = GOVERNANCE_ASSIGNMENTS
            .with(|assignments| {
                assignments.borrow().get(&governance_assignment_key(
                    &organization_id,
                    &assignment_key,
                ))
            })
            .ok_or(CoreError::NotFound)?;
        let stored: StoredGovernanceAssignment = decode(&stored.0)?;
        return Ok(stored.assignment);
    }

    let key = governance_assignment_key(&organization_id, &assignment_key);
    let stored_bytes = record_map_get(&GOVERNANCE_ASSIGNMENTS, &key).ok_or(CoreError::NotFound)?;
    let mut stored: StoredGovernanceAssignment = decode(&stored_bytes.0)?;

    let role_map_key = governance_role_key(
        &organization_id,
        &stored.circle_key,
        &stored.assignment.role_key,
    );
    let stored_role =
        record_map_get(&GOVERNANCE_ROLES, &role_map_key).ok_or(CoreError::NotFound)?;
    let role: Role = decode(&stored_role.0)?;
    let circle_map_key = governance_circle_key(&organization_id, &stored.circle_key);
    let stored_circle =
        record_map_get(&GOVERNANCE_CIRCLES, &circle_map_key).ok_or(CoreError::NotFound)?;
    let circle: Circle = decode(&stored_circle.0)?;

    let actor = ActorContext::human(caller).map_err(governance_transition_error)?;
    let now = api::time();
    stored
        .assignment
        .activate(&actor, role.status, circle.status, now, &reason)
        .map_err(governance_transition_error)?;
    stored.assignment.approved_by = Some(caller);

    let new_stored_bytes = encode_record(&stored)?;
    let receipt_bytes = encode_record(&GovernanceAssignmentActivationReceipt {
        organization_id: organization_id.clone(),
        assignment_key: assignment_key.clone(),
        reason: reason.clone(),
    })?;

    GOVERNANCE_ASSIGNMENTS.with(|assignments| {
        assignments
            .borrow_mut()
            .insert(key, StableBytes(new_stored_bytes));
    });
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "governance_assignment_activated",
        AuditSubject::assignment(format!("{organization_id}/{assignment_key}")),
        now,
    )?;
    Ok(stored.assignment.clone())
}

#[update]
fn create_governance_authority_domain(
    input: GovernanceAuthorityDomainInput,
    idempotency_key: String,
) -> ApiResult<AuthorityDomain> {
    let caller = authenticated_update_caller(&idempotency_key)?;
    require_capability(caller, &input.organization_id, Capability::ManageGovernance)?;

    let receipt_key = receipt_key("governance_authority_domain", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: GovernanceAuthorityDomainReceipt = decode(&bytes.0)?;
        if receipt.organization_id != input.organization_id
            || receipt.domain_key != input.domain_key
            || receipt.role_key != input.role_key
            || receipt.domain_type != input.domain_type
            || receipt.authority_level != input.authority_level
            || receipt.requires_human_approval != input.requires_human_approval
        {
            return Err(CoreError::IdempotencyConflict);
        }
        let stored = GOVERNANCE_AUTHORITY_DOMAINS
            .with(|domains| {
                domains.borrow().get(&governance_authority_domain_key(
                    &input.organization_id,
                    &input.domain_key,
                ))
            })
            .ok_or(CoreError::NotFound)?;
        return decode(&stored.0);
    }

    let key = governance_authority_domain_key(&input.organization_id, &input.domain_key);
    if record_map_contains(&GOVERNANCE_AUTHORITY_DOMAINS, &key) {
        return Err(CoreError::AlreadyExists);
    }

    let now = api::time();
    let domain = AuthorityDomain::new(
        input.domain_key.clone(),
        input.role_key.clone(),
        input.domain_type.clone(),
        input.authority_level,
        input.requires_human_approval,
        now,
    )
    .map_err(governance_input_error)?;
    let domain_bytes = encode_record(&domain)?;
    let receipt_bytes = encode_record(&GovernanceAuthorityDomainReceipt {
        organization_id: input.organization_id.clone(),
        domain_key: input.domain_key.clone(),
        role_key: input.role_key.clone(),
        domain_type: input.domain_type.clone(),
        authority_level: input.authority_level,
        requires_human_approval: input.requires_human_approval,
    })?;

    record_map_put(&GOVERNANCE_AUTHORITY_DOMAINS, key, domain_bytes);
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "governance_authority_domain_created",
        AuditSubject::authority_domain(format!("{}/{}", input.organization_id, input.domain_key)),
        now,
    )?;
    Ok(domain)
}

#[query]
fn get_governance_authority_domain(
    organization_id: String,
    domain_key: String,
) -> ApiResult<AuthorityDomain> {
    let caller = authenticated_caller()?;
    require_capability(caller, &organization_id, Capability::ReadGovernance)?;
    let stored = GOVERNANCE_AUTHORITY_DOMAINS
        .with(|domains| {
            domains.borrow().get(&governance_authority_domain_key(
                &organization_id,
                &domain_key,
            ))
        })
        .ok_or(CoreError::NotFound)?;
    decode(&stored.0)
}

#[query]
fn list_governance_authority_domains(
    organization_id: String,
    after_domain_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<GovernanceAuthorityDomainPage> {
    let caller = authenticated_caller()?;
    require_capability(caller, &organization_id, Capability::ReadGovernance)?;
    let limit = resolve_page_limit(limit)?;
    let prefix = format!("govdomain:{organization_id}:");
    let start = match after_domain_key.as_deref() {
        Some(after) => {
            RangeBound::Excluded(governance_authority_domain_key(&organization_id, after))
        }
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = GOVERNANCE_AUTHORITY_DOMAINS.with(|domains| {
        let domains = domains.borrow();
        domains
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<AuthorityDomain>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_domain_key = if has_more {
        entries.last().map(|domain| domain.domain_key.clone())
    } else {
        None
    };
    Ok(GovernanceAuthorityDomainPage {
        entries,
        next_after_domain_key,
        scanned,
    })
}

// ---------------------------------------------------------------------------
// Phase 5 PR #5: durable governance tensions.
//
// Organization-scoped tension records (problem/solution patterns, ownership,
// triage/deferral/resolution fields, bounded links) on appended stable memory
// ID 36. The pure `kokonut_governance::Tension` kernel owns validation and
// lifecycle transitions; canister `create` persists `Draft` records; canister
// lifecycle wiring arrives with the tension transitions PR. `ManageGovernance`
// creates; `ReadGovernance` reads; missing and foreign are `NotFound`.
// ---------------------------------------------------------------------------

#[derive(CandidType, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GovernanceTensionInput {
    pub organization_id: String,
    pub tension_key: String,
    pub title: String,
    pub description: Option<String>,
    pub tension_type: TensionType,
    pub severity: u8,
    pub urgency: u8,
    pub owner_principal: Option<Principal>,
    pub owner_role_key: Option<String>,
    pub links: Vec<TensionLink>,
}

#[derive(CandidType, Deserialize, Debug, Eq, PartialEq)]
pub struct GovernanceTensionPage {
    pub entries: Vec<Tension>,
    pub next_after_tension_key: Option<String>,
    pub scanned: u32,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct GovernanceTensionReceipt {
    organization_id: String,
    tension_key: String,
    title: String,
    description: Option<String>,
    tension_type: TensionType,
    severity: u8,
    urgency: u8,
    owner_principal: Option<Principal>,
    owner_role_key: Option<String>,
    links: Vec<TensionLink>,
}

fn governance_tension_key(organization_id: &str, tension_key: &str) -> String {
    format!("govtension:{organization_id}:{tension_key}")
}

#[update]
fn create_governance_tension(
    input: GovernanceTensionInput,
    idempotency_key: String,
) -> ApiResult<Tension> {
    let caller = authenticated_update_caller(&idempotency_key)?;
    require_capability(caller, &input.organization_id, Capability::ManageGovernance)?;

    let receipt_key = receipt_key("governance_tension", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: GovernanceTensionReceipt = decode(&bytes.0)?;
        if receipt.organization_id != input.organization_id
            || receipt.tension_key != input.tension_key
            || receipt.title != input.title
            || receipt.description != input.description
            || receipt.tension_type != input.tension_type
            || receipt.severity != input.severity
            || receipt.urgency != input.urgency
            || receipt.owner_principal != input.owner_principal
            || receipt.owner_role_key != input.owner_role_key
            || receipt.links != input.links
        {
            return Err(CoreError::IdempotencyConflict);
        }
        let stored = GOVERNANCE_TENSIONS
            .with(|tensions| {
                tensions.borrow().get(&governance_tension_key(
                    &input.organization_id,
                    &input.tension_key,
                ))
            })
            .ok_or(CoreError::NotFound)?;
        return decode(&stored.0);
    }

    let key = governance_tension_key(&input.organization_id, &input.tension_key);
    if record_map_contains(&GOVERNANCE_TENSIONS, &key) {
        return Err(CoreError::AlreadyExists);
    }

    let now = api::time();
    let tension = Tension::new(
        input.tension_key.clone(),
        input.title.clone(),
        input.description.clone(),
        input.tension_type,
        input.severity,
        input.urgency,
        input.owner_principal,
        input.owner_role_key.clone(),
        caller,
        now,
        input.links.clone(),
    )
    .map_err(governance_input_error)?;
    let tension_bytes = encode_record(&tension)?;
    let receipt_bytes = encode_record(&GovernanceTensionReceipt {
        organization_id: input.organization_id.clone(),
        tension_key: input.tension_key.clone(),
        title: input.title.clone(),
        description: input.description.clone(),
        tension_type: input.tension_type,
        severity: input.severity,
        urgency: input.urgency,
        owner_principal: input.owner_principal,
        owner_role_key: input.owner_role_key.clone(),
        links: input.links.clone(),
    })?;

    GOVERNANCE_TENSIONS.with(|tensions| {
        tensions
            .borrow_mut()
            .insert(key, StableBytes(tension_bytes));
    });
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "governance_tension_created",
        AuditSubject::tension(format!("{}/{}", input.organization_id, input.tension_key)),
        now,
    )?;
    Ok(tension)
}

#[query]
fn get_governance_tension(organization_id: String, tension_key: String) -> ApiResult<Tension> {
    let caller = authenticated_caller()?;
    require_capability(caller, &organization_id, Capability::ReadGovernance)?;
    let stored = GOVERNANCE_TENSIONS
        .with(|tensions| {
            tensions
                .borrow()
                .get(&governance_tension_key(&organization_id, &tension_key))
        })
        .ok_or(CoreError::NotFound)?;
    decode(&stored.0)
}

#[query]
fn list_governance_tensions(
    organization_id: String,
    after_tension_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<GovernanceTensionPage> {
    let caller = authenticated_caller()?;
    require_capability(caller, &organization_id, Capability::ReadGovernance)?;
    let limit = resolve_page_limit(limit)?;
    let prefix = format!("govtension:{organization_id}:");
    let start = match after_tension_key.as_deref() {
        Some(after) => RangeBound::Excluded(governance_tension_key(&organization_id, after)),
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = GOVERNANCE_TENSIONS.with(|tensions| {
        let tensions = tensions.borrow();
        tensions
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<Tension>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_tension_key = if has_more {
        entries.last().map(|tension| tension.tension_key.clone())
    } else {
        None
    };
    Ok(GovernanceTensionPage {
        entries,
        next_after_tension_key,
        scanned,
    })
}

// ---------------------------------------------------------------------------
// Phase 5 PR #6: proposals, objections, reviews + append-only decision history.
//
// Organization-scoped proposal records on appended stable memory IDs 37–40.
// Pure `kokonut_governance` types own validation + lifecycle; canister owns
// persistence, objection/review gates, idempotency, audit, decision history
// + paging. `ManageGovernance` + `ReviewGovernance` authority; creator/
// proposer cannot review or approve own record; self-approval fails closed;
// material + material-harm + consent objections + required harm/minority
// reviews block approval; `Implemented` requires human approval + bounded
// implementation summary + reference. `Rejected`, `Superseded`, `Cancelled`.
// ---------------------------------------------------------------------------

#[derive(CandidType, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GovernanceProposalInput {
    pub organization_id: String,
    pub proposal_key: String,
    pub title: String,
    pub description: Option<String>,
    pub proposal_type: ProposalType,
    pub circle_key: Option<String>,
    pub role_key: Option<String>,
    pub source_tension_key: Option<String>,
    pub required_reviews: Vec<ReviewType>,
}

#[derive(CandidType, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GovernanceObjectionInput {
    pub organization_id: String,
    pub proposal_key: String,
    pub objection_key: String,
    pub objection_type: ObjectionType,
    pub reason: String,
    pub evidence: Vec<String>,
}

#[derive(CandidType, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GovernanceReviewInput {
    pub organization_id: String,
    pub proposal_key: String,
    pub review_key: String,
    pub review_type: ReviewType,
    pub status: ReviewStatus,
    pub reason: String,
    pub evidence: Vec<String>,
}

#[derive(CandidType, Deserialize, Debug, Eq, PartialEq)]
pub struct GovernanceProposalPage {
    pub entries: Vec<Proposal>,
    pub next_after_proposal_key: Option<String>,
    pub scanned: u32,
}

#[derive(CandidType, Deserialize, Debug, Eq, PartialEq)]
pub struct GovernanceObjectionPage {
    pub entries: Vec<ProposalObjection>,
    pub next_after_objection_key: Option<String>,
    pub scanned: u32,
}

#[derive(CandidType, Deserialize, Debug, Eq, PartialEq)]
pub struct GovernanceReviewPage {
    pub entries: Vec<ProposalReview>,
    pub next_after_review_key: Option<String>,
    pub scanned: u32,
}

#[derive(CandidType, Deserialize, Debug, Eq, PartialEq)]
pub struct GovernanceDecisionPage {
    pub entries: Vec<ProposalDecision>,
    pub next_after_decision_key: Option<String>,
    pub scanned: u32,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct GovernanceProposalReceipt {
    organization_id: String,
    proposal_key: String,
    title: String,
    description: Option<String>,
    proposal_type: ProposalType,
    circle_key: Option<String>,
    role_key: Option<String>,
    source_tension_key: Option<String>,
    required_reviews: Vec<ReviewType>,
    result: Proposal,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct GovernanceProposalTransitionReceipt {
    organization_id: String,
    proposal_key: String,
    reason: String,
    result: Proposal,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct GovernanceProposalApproveReceipt {
    organization_id: String,
    proposal_key: String,
    reason: String,
    evidence: Vec<String>,
    result: Proposal,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct GovernanceProposalImplementReceipt {
    organization_id: String,
    proposal_key: String,
    implementation_summary: String,
    implementation_reference: String,
    reason: String,
    result: Proposal,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct GovernanceObjectionReceipt {
    organization_id: String,
    proposal_key: String,
    objection_key: String,
    objection_type: ObjectionType,
    reason: String,
    evidence: Vec<String>,
    result: ProposalObjection,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct GovernanceObjectionResolveReceipt {
    organization_id: String,
    proposal_key: String,
    objection_key: String,
    resolution_summary: String,
    reason: String,
    result: ProposalObjection,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct GovernanceObjectionWithdrawReceipt {
    organization_id: String,
    proposal_key: String,
    objection_key: String,
    reason: String,
    result: ProposalObjection,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct GovernanceReviewReceipt {
    organization_id: String,
    proposal_key: String,
    review_key: String,
    review_type: ReviewType,
    status: ReviewStatus,
    reason: String,
    evidence: Vec<String>,
    result: ProposalReview,
}

fn governance_proposal_key(organization_id: &str, proposal_key: &str) -> String {
    format!("govproposal:{organization_id}:{proposal_key}")
}

fn governance_objection_key(
    organization_id: &str,
    proposal_key: &str,
    objection_key: &str,
) -> String {
    format!("govobjection:{organization_id}:{proposal_key}:{objection_key}")
}

fn governance_review_key(organization_id: &str, proposal_key: &str, review_key: &str) -> String {
    format!("govreview:{organization_id}:{proposal_key}:{review_key}")
}

fn governance_objection_prefix(organization_id: &str, proposal_key: &str) -> String {
    format!("govobjection:{organization_id}:{proposal_key}:")
}

fn governance_review_prefix(organization_id: &str, proposal_key: &str) -> String {
    format!("govreview:{organization_id}:{proposal_key}:")
}

fn governance_decision_key(organization_id: &str, proposal_key: &str, sequence: u64) -> String {
    format!("govdecision:{organization_id}:{proposal_key}:{sequence:012}")
}

fn governance_decision_prefix(organization_id: &str, proposal_key: &str) -> String {
    format!("govdecision:{organization_id}:{proposal_key}:")
}

fn checked_evidence(evidence: &[String]) -> ApiResult<()> {
    if evidence.len() > kokonut_governance::model::MAX_LIST_LIMIT {
        return Err(CoreError::InvalidInput(
            "too many evidence references".to_owned(),
        ));
    }
    for item in evidence {
        if item.is_empty()
            || item.len() > kokonut_governance::model::MAX_KEY_BYTES
            || !item.is_ascii()
        {
            return Err(CoreError::InvalidInput(
                "evidence references must be non-empty bounded ASCII".to_owned(),
            ));
        }
    }
    Ok(())
}

fn load_governance_proposal(organization_id: &str, proposal_key: &str) -> ApiResult<Proposal> {
    let stored = GOVERNANCE_PROPOSALS
        .with(|proposals| {
            proposals
                .borrow()
                .get(&governance_proposal_key(organization_id, proposal_key))
        })
        .ok_or(CoreError::NotFound)?;
    decode(&stored.0)
}

fn save_governance_proposal(
    organization_id: &str,
    proposal_key: &str,
    proposal: &Proposal,
) -> ApiResult<()> {
    let bytes = encode_record(proposal)?;
    record_map_put(
        &GOVERNANCE_PROPOSALS,
        governance_proposal_key(organization_id, proposal_key),
        bytes,
    );
    Ok(())
}

fn append_proposal_decision(
    organization_id: &str,
    proposal_key: &str,
    decision_type: ProposalDecisionType,
    actor: Principal,
    reason: &str,
    evidence: Vec<String>,
    occurred_at_ns: u64,
) -> ApiResult<()> {
    checked_evidence(&evidence)?;
    let prefix = governance_decision_prefix(organization_id, proposal_key);
    let sequence = GOVERNANCE_DECISIONS.with(|decisions| {
        let decisions = decisions.borrow();
        decisions
            .range((RangeBound::Included(prefix.clone()), RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .count() as u64
    });
    let decision_key = format!("{sequence:012}");
    let record = ProposalDecision {
        decision_key: decision_key.clone(),
        proposal_key: proposal_key.to_owned(),
        decision_type,
        actor,
        reason: reason.to_owned(),
        evidence,
        occurred_at_ns,
    };
    let bytes = encode_record(&record)?;
    record_map_put(
        &GOVERNANCE_DECISIONS,
        governance_decision_key(organization_id, proposal_key, sequence),
        bytes,
    );
    record_audit(
        actor,
        "governance_proposal_decision",
        AuditSubject::proposal_decision(format!("{organization_id}/{proposal_key}/{decision_key}")),
        occurred_at_ns,
    )?;
    Ok(())
}

fn proposal_approval_gates(
    organization_id: &str,
    proposal_key: &str,
    required_reviews: &[ReviewType],
) -> ProposalApprovalGates {
    let objection_prefix = governance_objection_prefix(organization_id, proposal_key);
    let objections: Vec<ProposalObjection> = GOVERNANCE_OBJECTIONS
        .with(|objections| {
            let objections = objections.borrow();
            objections
                .range((
                    RangeBound::Included(objection_prefix.clone()),
                    RangeBound::Unbounded,
                ))
                .take_while(|entry| entry.key().starts_with(&objection_prefix))
                .map(|entry| entry.value().clone())
                .collect::<Vec<StableBytes>>()
        })
        .into_iter()
        .filter_map(|bytes| decode::<ProposalObjection>(&bytes.0).ok())
        .collect();

    let review_prefix = governance_review_prefix(organization_id, proposal_key);
    let reviews: Vec<ProposalReview> = GOVERNANCE_REVIEWS
        .with(|reviews| {
            let reviews = reviews.borrow();
            reviews
                .range((
                    RangeBound::Included(review_prefix.clone()),
                    RangeBound::Unbounded,
                ))
                .take_while(|entry| entry.key().starts_with(&review_prefix))
                .map(|entry| entry.value().clone())
                .collect::<Vec<StableBytes>>()
        })
        .into_iter()
        .filter_map(|bytes| decode::<ProposalReview>(&bytes.0).ok())
        .collect();

    let has_open_material_objection = objections.iter().any(|objection| {
        objection.status == kokonut_governance::ObjectionStatus::Open
            && objection.objection_type.blocks_approval()
    });
    let has_open_material_harm_objection = objections.iter().any(|objection| {
        objection.status == kokonut_governance::ObjectionStatus::Open
            && objection.objection_type == ObjectionType::MaterialHarm
    });
    let has_open_consent_objection = objections.iter().any(|objection| {
        objection.status == kokonut_governance::ObjectionStatus::Open
            && objection.objection_type == ObjectionType::Consent
    });
    let required_reviews_unresolved = !required_reviews.iter().all(|review_type| {
        reviews.iter().any(|review| {
            review.review_type == *review_type && review.status == ReviewStatus::Satisfied
        })
    });

    ProposalApprovalGates {
        has_open_material_objection,
        has_open_material_harm_objection,
        has_open_consent_objection,
        required_reviews_unresolved,
    }
}

#[update]
fn create_governance_proposal(
    input: GovernanceProposalInput,
    idempotency_key: String,
) -> ApiResult<Proposal> {
    let caller = authenticated_update_caller(&idempotency_key)?;
    require_capability(caller, &input.organization_id, Capability::ManageGovernance)?;
    checked_evidence(&[])?;

    let receipt_key = receipt_key("governance_proposal", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: GovernanceProposalReceipt = decode(&bytes.0)?;
        if receipt.organization_id != input.organization_id
            || receipt.proposal_key != input.proposal_key
            || receipt.title != input.title
            || receipt.description != input.description
            || receipt.proposal_type != input.proposal_type
            || receipt.circle_key != input.circle_key
            || receipt.role_key != input.role_key
            || receipt.source_tension_key != input.source_tension_key
            || receipt.required_reviews != input.required_reviews
        {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }

    let key = governance_proposal_key(&input.organization_id, &input.proposal_key);
    if record_map_contains(&GOVERNANCE_PROPOSALS, &key) {
        return Err(CoreError::AlreadyExists);
    }

    let now = api::time();
    let proposal = Proposal::new(
        input.proposal_key.clone(),
        input.title.clone(),
        input.description.clone(),
        input.proposal_type,
        caller,
        input.circle_key.clone(),
        input.role_key.clone(),
        input.source_tension_key.clone(),
        input.required_reviews.clone(),
        now,
    )
    .map_err(governance_input_error)?;
    let receipt_bytes = encode_record(&GovernanceProposalReceipt {
        organization_id: input.organization_id.clone(),
        proposal_key: input.proposal_key.clone(),
        title: input.title.clone(),
        description: input.description.clone(),
        proposal_type: input.proposal_type,
        circle_key: input.circle_key.clone(),
        role_key: input.role_key.clone(),
        source_tension_key: input.source_tension_key.clone(),
        required_reviews: input.required_reviews.clone(),
        result: proposal.clone(),
    })?;
    let proposal_bytes = encode_record(&proposal)?;

    GOVERNANCE_PROPOSALS.with(|proposals| {
        proposals
            .borrow_mut()
            .insert(key, StableBytes(proposal_bytes));
    });
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    let proposal_ref = format!("{}/{}", input.organization_id, input.proposal_key);
    record_audit(
        caller,
        "governance_proposal_created",
        AuditSubject::proposal(proposal_ref.clone()),
        now,
    )?;
    append_proposal_decision(
        &input.organization_id,
        &input.proposal_key,
        ProposalDecisionType::Created,
        caller,
        "created",
        Vec::new(),
        now,
    )?;
    Ok(proposal)
}

#[query]
fn get_governance_proposal(organization_id: String, proposal_key: String) -> ApiResult<Proposal> {
    let caller = authenticated_caller()?;
    require_capability(caller, &organization_id, Capability::ReadGovernance)?;
    load_governance_proposal(&organization_id, &proposal_key)
}

#[query]
fn list_governance_proposals(
    organization_id: String,
    after_proposal_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<GovernanceProposalPage> {
    #[cfg(feature = "budget-instrumentation")]
    let __phase5_instr_before = phase5_instructions_before();
    #[cfg(feature = "budget-instrumentation")]
    let __phase5_stable_before = phase5_stable_pages_before();
    let caller = authenticated_caller()?;
    require_capability(caller, &organization_id, Capability::ReadGovernance)?;
    let limit = resolve_page_limit(limit)?;
    let prefix = format!("govproposal:{organization_id}:");
    let start = match after_proposal_key.as_deref() {
        Some(after) => RangeBound::Excluded(governance_proposal_key(&organization_id, after)),
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = GOVERNANCE_PROPOSALS.with(|proposals| {
        let proposals = proposals.borrow();
        proposals
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<Proposal>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_proposal_key = if has_more {
        entries.last().map(|proposal| proposal.proposal_key.clone())
    } else {
        None
    };
    #[cfg(feature = "budget-instrumentation")]
    phase5_budget(
        "governance_list",
        __phase5_instr_before,
        __phase5_stable_before,
    );
    Ok(GovernanceProposalPage {
        entries,
        next_after_proposal_key,
        scanned,
    })
}

#[update]
fn submit_governance_proposal(
    organization_id: String,
    proposal_key: String,
    reason: String,
    idempotency_key: String,
) -> ApiResult<Proposal> {
    let caller = authenticated_update_caller(&idempotency_key)?;
    require_capability(caller, &organization_id, Capability::ManageGovernance)?;

    let receipt_key = receipt_key("governance_proposal_submit", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: GovernanceProposalTransitionReceipt = decode(&bytes.0)?;
        if receipt.organization_id != organization_id
            || receipt.proposal_key != proposal_key
            || receipt.reason != reason
        {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }

    let mut proposal = load_governance_proposal(&organization_id, &proposal_key)?;
    let actor = ActorContext::human(caller).map_err(governance_transition_error)?;
    let now = api::time();
    proposal
        .submit(&actor, now, &reason)
        .map_err(governance_transition_error)?;
    let result = proposal.clone();
    save_governance_proposal(&organization_id, &proposal_key, &proposal)?;
    let receipt_bytes = encode_record(&GovernanceProposalTransitionReceipt {
        organization_id: organization_id.clone(),
        proposal_key: proposal_key.clone(),
        reason: reason.clone(),
        result: result.clone(),
    })?;
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    let subject = format!("{organization_id}/{proposal_key}");
    record_audit(
        caller,
        "governance_proposal_submitted",
        AuditSubject::proposal(subject),
        now,
    )?;
    append_proposal_decision(
        &organization_id,
        &proposal_key,
        ProposalDecisionType::Submitted,
        caller,
        &reason,
        Vec::new(),
        now,
    )?;
    Ok(result)
}

#[update]
fn start_governance_proposal_review(
    organization_id: String,
    proposal_key: String,
    reason: String,
    idempotency_key: String,
) -> ApiResult<Proposal> {
    let caller = authenticated_update_caller(&idempotency_key)?;
    require_capability(caller, &organization_id, Capability::ReviewGovernance)?;

    let receipt_key = receipt_key("governance_proposal_start_review", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: GovernanceProposalTransitionReceipt = decode(&bytes.0)?;
        if receipt.organization_id != organization_id
            || receipt.proposal_key != proposal_key
            || receipt.reason != reason
        {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }

    let mut proposal = load_governance_proposal(&organization_id, &proposal_key)?;
    let actor = ActorContext::human(caller).map_err(governance_transition_error)?;
    let now = api::time();
    proposal
        .start_review(&actor, now, &reason)
        .map_err(governance_transition_error)?;
    let result = proposal.clone();
    save_governance_proposal(&organization_id, &proposal_key, &proposal)?;
    let receipt_bytes = encode_record(&GovernanceProposalTransitionReceipt {
        organization_id: organization_id.clone(),
        proposal_key: proposal_key.clone(),
        reason: reason.clone(),
        result: result.clone(),
    })?;
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    let subject = format!("{organization_id}/{proposal_key}");
    record_audit(
        caller,
        "governance_proposal_review_started",
        AuditSubject::proposal(subject),
        now,
    )?;
    append_proposal_decision(
        &organization_id,
        &proposal_key,
        ProposalDecisionType::ReviewStarted,
        caller,
        &reason,
        Vec::new(),
        now,
    )?;
    Ok(result)
}

#[update]
fn approve_governance_proposal(
    organization_id: String,
    proposal_key: String,
    reason: String,
    evidence: Vec<String>,
    idempotency_key: String,
) -> ApiResult<Proposal> {
    #[cfg(feature = "budget-instrumentation")]
    let __phase5_instr_before = phase5_instructions_before();
    #[cfg(feature = "budget-instrumentation")]
    let __phase5_stable_before = phase5_stable_pages_before();
    let caller = authenticated_update_caller(&idempotency_key)?;
    require_capability(caller, &organization_id, Capability::ReviewGovernance)?;
    checked_evidence(&evidence)?;

    let receipt_key = receipt_key("governance_proposal_approve", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: GovernanceProposalApproveReceipt = decode(&bytes.0)?;
        if receipt.organization_id != organization_id
            || receipt.proposal_key != proposal_key
            || receipt.reason != reason
            || receipt.evidence != evidence
        {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }

    let mut proposal = load_governance_proposal(&organization_id, &proposal_key)?;
    let gates =
        proposal_approval_gates(&organization_id, &proposal_key, &proposal.required_reviews);
    let actor = ActorContext::human(caller).map_err(governance_transition_error)?;
    let now = api::time();
    proposal
        .approve(&actor, gates, now, &reason)
        .map_err(governance_transition_error)?;
    let result = proposal.clone();
    save_governance_proposal(&organization_id, &proposal_key, &proposal)?;
    let receipt_bytes = encode_record(&GovernanceProposalApproveReceipt {
        organization_id: organization_id.clone(),
        proposal_key: proposal_key.clone(),
        reason: reason.clone(),
        evidence: evidence.clone(),
        result: result.clone(),
    })?;
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    let subject = format!("{organization_id}/{proposal_key}");
    // Phase 5 PR9: atomic domain update + event intent. An approved proposal
    // writes a bounded notification/external-action intent in the same
    // canister update; no external effect is performed; PR10/PR11 dispatch
    // + reconcile. Replayed approvals cannot duplicate intent by event key.
    let _ = append_governance_workflow_event(
        &organization_id,
        &proposal_key,
        "approved",
        &reason,
        now,
    )?;
    record_audit(
        caller,
        "governance_proposal_approved",
        AuditSubject::proposal(subject),
        now,
    )?;
    append_proposal_decision(
        &organization_id,
        &proposal_key,
        ProposalDecisionType::Approved,
        caller,
        &reason,
        evidence,
        now,
    )?;
    #[cfg(feature = "budget-instrumentation")]
    phase5_budget(
        "governance_transition_approved",
        __phase5_instr_before,
        __phase5_stable_before,
    );
    Ok(result)
}

#[update]
fn reject_governance_proposal(
    organization_id: String,
    proposal_key: String,
    reason: String,
    idempotency_key: String,
) -> ApiResult<Proposal> {
    let caller = authenticated_update_caller(&idempotency_key)?;
    require_capability(caller, &organization_id, Capability::ReviewGovernance)?;

    let receipt_key = receipt_key("governance_proposal_reject", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: GovernanceProposalTransitionReceipt = decode(&bytes.0)?;
        if receipt.organization_id != organization_id
            || receipt.proposal_key != proposal_key
            || receipt.reason != reason
        {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }

    let mut proposal = load_governance_proposal(&organization_id, &proposal_key)?;
    let actor = ActorContext::human(caller).map_err(governance_transition_error)?;
    let now = api::time();
    proposal
        .reject(&actor, now, &reason)
        .map_err(governance_transition_error)?;
    let result = proposal.clone();
    save_governance_proposal(&organization_id, &proposal_key, &proposal)?;
    let receipt_bytes = encode_record(&GovernanceProposalTransitionReceipt {
        organization_id: organization_id.clone(),
        proposal_key: proposal_key.clone(),
        reason: reason.clone(),
        result: result.clone(),
    })?;
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    let subject = format!("{organization_id}/{proposal_key}");
    record_audit(
        caller,
        "governance_proposal_rejected",
        AuditSubject::proposal(subject),
        now,
    )?;
    append_proposal_decision(
        &organization_id,
        &proposal_key,
        ProposalDecisionType::Rejected,
        caller,
        &reason,
        Vec::new(),
        now,
    )?;
    Ok(result)
}

#[update]
fn implement_governance_proposal(
    organization_id: String,
    proposal_key: String,
    implementation_summary: String,
    implementation_reference: String,
    reason: String,
    idempotency_key: String,
) -> ApiResult<Proposal> {
    let caller = authenticated_update_caller(&idempotency_key)?;
    require_capability(caller, &organization_id, Capability::ReviewGovernance)?;

    let receipt_key = receipt_key("governance_proposal_implement", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: GovernanceProposalImplementReceipt = decode(&bytes.0)?;
        if receipt.organization_id != organization_id
            || receipt.proposal_key != proposal_key
            || receipt.implementation_summary != implementation_summary
            || receipt.implementation_reference != implementation_reference
            || receipt.reason != reason
        {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }

    let mut proposal = load_governance_proposal(&organization_id, &proposal_key)?;
    let gates =
        proposal_approval_gates(&organization_id, &proposal_key, &proposal.required_reviews);
    let actor = ActorContext::human(caller).map_err(governance_transition_error)?;
    let now = api::time();
    proposal
        .implement(
            &actor,
            gates,
            &implementation_summary,
            &implementation_reference,
            now,
            &reason,
        )
        .map_err(governance_transition_error)?;
    let result = proposal.clone();
    save_governance_proposal(&organization_id, &proposal_key, &proposal)?;
    let receipt_bytes = encode_record(&GovernanceProposalImplementReceipt {
        organization_id: organization_id.clone(),
        proposal_key: proposal_key.clone(),
        implementation_summary: implementation_summary.clone(),
        implementation_reference: implementation_reference.clone(),
        reason: reason.clone(),
        result: result.clone(),
    })?;
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    let subject = format!("{organization_id}/{proposal_key}");
    record_audit(
        caller,
        "governance_proposal_implemented",
        AuditSubject::proposal(subject),
        now,
    )?;
    append_proposal_decision(
        &organization_id,
        &proposal_key,
        ProposalDecisionType::Implemented,
        caller,
        &reason,
        vec![implementation_reference.clone()],
        now,
    )?;
    Ok(result)
}

#[update]
fn supersede_governance_proposal(
    organization_id: String,
    proposal_key: String,
    reason: String,
    idempotency_key: String,
) -> ApiResult<Proposal> {
    let caller = authenticated_update_caller(&idempotency_key)?;
    require_capability(caller, &organization_id, Capability::ManageGovernance)?;

    let receipt_key = receipt_key("governance_proposal_supersede", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: GovernanceProposalTransitionReceipt = decode(&bytes.0)?;
        if receipt.organization_id != organization_id
            || receipt.proposal_key != proposal_key
            || receipt.reason != reason
        {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }

    let mut proposal = load_governance_proposal(&organization_id, &proposal_key)?;
    let actor = ActorContext::human(caller).map_err(governance_transition_error)?;
    let now = api::time();
    proposal
        .supersede(&actor, now, &reason)
        .map_err(governance_transition_error)?;
    let result = proposal.clone();
    save_governance_proposal(&organization_id, &proposal_key, &proposal)?;
    let receipt_bytes = encode_record(&GovernanceProposalTransitionReceipt {
        organization_id: organization_id.clone(),
        proposal_key: proposal_key.clone(),
        reason: reason.clone(),
        result: result.clone(),
    })?;
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    let subject = format!("{organization_id}/{proposal_key}");
    record_audit(
        caller,
        "governance_proposal_superseded",
        AuditSubject::proposal(subject),
        now,
    )?;
    append_proposal_decision(
        &organization_id,
        &proposal_key,
        ProposalDecisionType::Superseded,
        caller,
        &reason,
        Vec::new(),
        now,
    )?;
    Ok(result)
}

#[update]
fn cancel_governance_proposal(
    organization_id: String,
    proposal_key: String,
    reason: String,
    idempotency_key: String,
) -> ApiResult<Proposal> {
    let caller = authenticated_update_caller(&idempotency_key)?;
    require_capability(caller, &organization_id, Capability::ManageGovernance)?;

    let receipt_key = receipt_key("governance_proposal_cancel", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: GovernanceProposalTransitionReceipt = decode(&bytes.0)?;
        if receipt.organization_id != organization_id
            || receipt.proposal_key != proposal_key
            || receipt.reason != reason
        {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }

    let mut proposal = load_governance_proposal(&organization_id, &proposal_key)?;
    let actor = ActorContext::human(caller).map_err(governance_transition_error)?;
    let now = api::time();
    proposal
        .cancel(&actor, now, &reason)
        .map_err(governance_transition_error)?;
    let result = proposal.clone();
    save_governance_proposal(&organization_id, &proposal_key, &proposal)?;
    let receipt_bytes = encode_record(&GovernanceProposalTransitionReceipt {
        organization_id: organization_id.clone(),
        proposal_key: proposal_key.clone(),
        reason: reason.clone(),
        result: result.clone(),
    })?;
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    let subject = format!("{organization_id}/{proposal_key}");
    record_audit(
        caller,
        "governance_proposal_cancelled",
        AuditSubject::proposal(subject),
        now,
    )?;
    append_proposal_decision(
        &organization_id,
        &proposal_key,
        ProposalDecisionType::Cancelled,
        caller,
        &reason,
        Vec::new(),
        now,
    )?;
    Ok(result)
}

#[update]
fn raise_governance_objection(
    input: GovernanceObjectionInput,
    idempotency_key: String,
) -> ApiResult<ProposalObjection> {
    let caller = authenticated_update_caller(&idempotency_key)?;
    require_capability(caller, &input.organization_id, Capability::ReviewGovernance)?;
    checked_evidence(&input.evidence)?;

    // Proposal must exist in this organization; objections attach to it.
    let _proposal = load_governance_proposal(&input.organization_id, &input.proposal_key)?;

    let receipt_key = receipt_key("governance_proposal_objection", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: GovernanceObjectionReceipt = decode(&bytes.0)?;
        if receipt.organization_id != input.organization_id
            || receipt.proposal_key != input.proposal_key
            || receipt.objection_key != input.objection_key
            || receipt.objection_type != input.objection_type
            || receipt.reason != input.reason
            || receipt.evidence != input.evidence
        {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }

    let key = governance_objection_key(
        &input.organization_id,
        &input.proposal_key,
        &input.objection_key,
    );
    if record_map_contains(&GOVERNANCE_OBJECTIONS, &key) {
        return Err(CoreError::AlreadyExists);
    }

    let now = api::time();
    let objection = ProposalObjection::new(
        input.objection_key.clone(),
        input.proposal_key.clone(),
        caller,
        input.objection_type,
        input.reason.clone(),
        input.evidence.clone(),
        now,
    )
    .map_err(governance_input_error)?;
    let objection_bytes = encode_record(&objection)?;
    let receipt_bytes = encode_record(&GovernanceObjectionReceipt {
        organization_id: input.organization_id.clone(),
        proposal_key: input.proposal_key.clone(),
        objection_key: input.objection_key.clone(),
        objection_type: input.objection_type,
        reason: input.reason.clone(),
        evidence: input.evidence.clone(),
        result: objection.clone(),
    })?;

    GOVERNANCE_OBJECTIONS.with(|objections| {
        objections
            .borrow_mut()
            .insert(key, StableBytes(objection_bytes));
    });
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    let subject = format!(
        "{}/{}/{}",
        input.organization_id, input.proposal_key, input.objection_key
    );
    record_audit(
        caller,
        "governance_objection_raised",
        AuditSubject::proposal_objection(subject),
        now,
    )?;
    append_proposal_decision(
        &input.organization_id,
        &input.proposal_key,
        ProposalDecisionType::ObjectionRaised,
        caller,
        &input.reason,
        input.evidence.clone(),
        now,
    )?;
    Ok(objection)
}

#[query]
fn list_governance_objections(
    organization_id: String,
    proposal_key: String,
    after_objection_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<GovernanceObjectionPage> {
    let caller = authenticated_caller()?;
    require_capability(caller, &organization_id, Capability::ReadGovernance)?;
    // Proposal scope check + missing==foreign hiding.
    let _proposal = load_governance_proposal(&organization_id, &proposal_key)?;
    let limit = resolve_page_limit(limit)?;
    let prefix = governance_objection_prefix(&organization_id, &proposal_key);
    let start = match after_objection_key.as_deref() {
        Some(after) => RangeBound::Excluded(governance_objection_key(
            &organization_id,
            &proposal_key,
            after,
        )),
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = GOVERNANCE_OBJECTIONS.with(|objections| {
        let objections = objections.borrow();
        objections
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<ProposalObjection>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_objection_key = if has_more {
        entries
            .last()
            .map(|objection| objection.objection_key.clone())
    } else {
        None
    };
    Ok(GovernanceObjectionPage {
        entries,
        next_after_objection_key,
        scanned,
    })
}

#[update]
fn resolve_governance_objection(
    organization_id: String,
    proposal_key: String,
    objection_key: String,
    resolution_summary: String,
    reason: String,
    idempotency_key: String,
) -> ApiResult<ProposalObjection> {
    let caller = authenticated_update_caller(&idempotency_key)?;
    require_capability(caller, &organization_id, Capability::ReviewGovernance)?;

    let receipt_key = receipt_key("governance_objection_resolve", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: GovernanceObjectionResolveReceipt = decode(&bytes.0)?;
        if receipt.organization_id != organization_id
            || receipt.proposal_key != proposal_key
            || receipt.objection_key != objection_key
            || receipt.resolution_summary != resolution_summary
            || receipt.reason != reason
        {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }

    let proposal = load_governance_proposal(&organization_id, &proposal_key)?;
    let key = governance_objection_key(&organization_id, &proposal_key, &objection_key);
    let stored = record_map_get(&GOVERNANCE_OBJECTIONS, &key).ok_or(CoreError::NotFound)?;
    let mut objection: ProposalObjection = decode(&stored.0)?;
    let actor = ActorContext::human(caller).map_err(governance_transition_error)?;
    let now = api::time();
    objection
        .resolve(
            &actor,
            proposal.proposed_by,
            &resolution_summary,
            now,
            &reason,
        )
        .map_err(governance_transition_error)?;
    let result = objection.clone();
    let bytes = encode_record(&objection)?;
    record_map_put(&GOVERNANCE_OBJECTIONS, key, bytes);
    let receipt_bytes = encode_record(&GovernanceObjectionResolveReceipt {
        organization_id: organization_id.clone(),
        proposal_key: proposal_key.clone(),
        objection_key: objection_key.clone(),
        resolution_summary: resolution_summary.clone(),
        reason: reason.clone(),
        result: result.clone(),
    })?;
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    let subject = format!("{organization_id}/{proposal_key}/{objection_key}");
    record_audit(
        caller,
        "governance_objection_resolved",
        AuditSubject::proposal_objection(subject),
        now,
    )?;
    append_proposal_decision(
        &organization_id,
        &proposal_key,
        ProposalDecisionType::ObjectionResolved,
        caller,
        &reason,
        Vec::new(),
        now,
    )?;
    Ok(result)
}

#[update]
fn withdraw_governance_objection(
    organization_id: String,
    proposal_key: String,
    objection_key: String,
    reason: String,
    idempotency_key: String,
) -> ApiResult<ProposalObjection> {
    let caller = authenticated_update_caller(&idempotency_key)?;
    require_capability(caller, &organization_id, Capability::ReviewGovernance)?;

    let receipt_key = receipt_key("governance_objection_withdraw", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: GovernanceObjectionWithdrawReceipt = decode(&bytes.0)?;
        if receipt.organization_id != organization_id
            || receipt.proposal_key != proposal_key
            || receipt.objection_key != objection_key
            || receipt.reason != reason
        {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }

    let key = governance_objection_key(&organization_id, &proposal_key, &objection_key);
    let stored = record_map_get(&GOVERNANCE_OBJECTIONS, &key).ok_or(CoreError::NotFound)?;
    let mut objection: ProposalObjection = decode(&stored.0)?;
    let actor = ActorContext::human(caller).map_err(governance_transition_error)?;
    let now = api::time();
    objection
        .withdraw(&actor, now, &reason)
        .map_err(governance_transition_error)?;
    let result = objection.clone();
    let bytes = encode_record(&objection)?;
    record_map_put(&GOVERNANCE_OBJECTIONS, key, bytes);
    let receipt_bytes = encode_record(&GovernanceObjectionWithdrawReceipt {
        organization_id: organization_id.clone(),
        proposal_key: proposal_key.clone(),
        objection_key: objection_key.clone(),
        reason: reason.clone(),
        result: result.clone(),
    })?;
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    let subject = format!("{organization_id}/{proposal_key}/{objection_key}");
    record_audit(
        caller,
        "governance_objection_withdrawn",
        AuditSubject::proposal_objection(subject),
        now,
    )?;
    append_proposal_decision(
        &organization_id,
        &proposal_key,
        ProposalDecisionType::ObjectionWithdrawn,
        caller,
        &reason,
        Vec::new(),
        now,
    )?;
    Ok(result)
}

#[update]
fn record_governance_review(
    input: GovernanceReviewInput,
    idempotency_key: String,
) -> ApiResult<ProposalReview> {
    let caller = authenticated_update_caller(&idempotency_key)?;
    require_capability(caller, &input.organization_id, Capability::ReviewGovernance)?;
    checked_evidence(&input.evidence)?;
    if input.status == ReviewStatus::Pending {
        return Err(CoreError::InvalidInput(
            "record_governance_review records a finalized review".to_owned(),
        ));
    }

    let proposal = load_governance_proposal(&input.organization_id, &input.proposal_key)?;
    if proposal.proposed_by == caller {
        return Err(CoreError::InvalidInput(
            "a creator/proposer cannot review or approve the same record".to_owned(),
        ));
    }

    let receipt_key = receipt_key("governance_proposal_review", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: GovernanceReviewReceipt = decode(&bytes.0)?;
        if receipt.organization_id != input.organization_id
            || receipt.proposal_key != input.proposal_key
            || receipt.review_key != input.review_key
            || receipt.review_type != input.review_type
            || receipt.status != input.status
            || receipt.reason != input.reason
            || receipt.evidence != input.evidence
        {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }

    let key = governance_review_key(
        &input.organization_id,
        &input.proposal_key,
        &input.review_key,
    );
    if record_map_contains(&GOVERNANCE_REVIEWS, &key) {
        return Err(CoreError::AlreadyExists);
    }

    let now = api::time();
    let review = ProposalReview::new(
        input.review_key.clone(),
        input.proposal_key.clone(),
        caller,
        input.review_type,
        input.status,
        input.reason.clone(),
        input.evidence.clone(),
        now,
    )
    .map_err(governance_input_error)?;
    let review_bytes = encode_record(&review)?;
    let receipt_bytes = encode_record(&GovernanceReviewReceipt {
        organization_id: input.organization_id.clone(),
        proposal_key: input.proposal_key.clone(),
        review_key: input.review_key.clone(),
        review_type: input.review_type,
        status: input.status,
        reason: input.reason.clone(),
        evidence: input.evidence.clone(),
        result: review.clone(),
    })?;

    record_map_put(&GOVERNANCE_REVIEWS, key, review_bytes);
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    let subject = format!(
        "{}/{}/{}",
        input.organization_id, input.proposal_key, input.review_key
    );
    record_audit(
        caller,
        "governance_review_recorded",
        AuditSubject::proposal_review(subject),
        now,
    )?;
    append_proposal_decision(
        &input.organization_id,
        &input.proposal_key,
        ProposalDecisionType::ReviewRecorded,
        caller,
        &input.reason,
        input.evidence.clone(),
        now,
    )?;
    Ok(review)
}

#[query]
fn list_governance_reviews(
    organization_id: String,
    proposal_key: String,
    after_review_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<GovernanceReviewPage> {
    let caller = authenticated_caller()?;
    require_capability(caller, &organization_id, Capability::ReadGovernance)?;
    let _proposal = load_governance_proposal(&organization_id, &proposal_key)?;
    let limit = resolve_page_limit(limit)?;
    let prefix = governance_review_prefix(&organization_id, &proposal_key);
    let start = match after_review_key.as_deref() {
        Some(after) => RangeBound::Excluded(governance_review_key(
            &organization_id,
            &proposal_key,
            after,
        )),
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = GOVERNANCE_REVIEWS.with(|reviews| {
        let reviews = reviews.borrow();
        reviews
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<ProposalReview>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_review_key = if has_more {
        entries.last().map(|review| review.review_key.clone())
    } else {
        None
    };
    Ok(GovernanceReviewPage {
        entries,
        next_after_review_key,
        scanned,
    })
}

#[query]
fn list_governance_decisions(
    organization_id: String,
    proposal_key: String,
    after_decision_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<GovernanceDecisionPage> {
    let caller = authenticated_caller()?;
    require_capability(caller, &organization_id, Capability::ReadGovernance)?;
    let _proposal = load_governance_proposal(&organization_id, &proposal_key)?;
    let limit = resolve_page_limit(limit)?;
    let prefix = governance_decision_prefix(&organization_id, &proposal_key);
    let start = match after_decision_key.as_deref() {
        Some(after) => RangeBound::Excluded(format!("{prefix}{after}")),
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = GOVERNANCE_DECISIONS.with(|decisions| {
        let decisions = decisions.borrow();
        decisions
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<ProposalDecision>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_decision_key = if has_more {
        entries.last().map(|decision| decision.decision_key.clone())
    } else {
        None
    };
    Ok(GovernanceDecisionPage {
        entries,
        next_after_decision_key,
        scanned,
    })
}

// ---------------------------------------------------------------------------
// Phase 5 PR #9: durable workflow schedules + timer recovery + atomic
// domain/event intent. Appended stable memory IDs 41 (schedules) + 42
// (outbox). Pure `kokonut_workflow` kernel owns validation + state machines;
// canister owns persistence, idempotency, audit + paging. Timers only
// trigger; persisted schedules + outbox are authoritative. No dispatcher /
// delivery reconciliation (PR10); no external effects; no arbitrary workflow
// language; no production claims.
// ---------------------------------------------------------------------------

/// Maximum number of schedule records one bounded sweep examines; at most
/// `MAX_WORKFLOW_SWEEP` due events are emitted per timer tick. `rearm` keeps
/// remaining due work discoverable.
pub const MAX_WORKFLOW_SWEEP: usize = 50;

#[derive(CandidType, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GovernanceWorkflowScheduleInput {
    pub run_id: String,
    pub definition_id: String,
    pub due_at_ns: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct StoredWorkflowSchedule {
    run: kokonut_workflow::WorkflowRun,
    event_emitted: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct WorkflowScheduleReceipt {
    organization_id: String,
    run_id: String,
    definition_id: String,
    due_at_ns: u64,
    result_run_id: String,
}

#[derive(CandidType, Deserialize, Debug, Eq, PartialEq)]
pub struct WorkflowSchedulePage {
    pub entries: Vec<kokonut_workflow::WorkflowRun>,
    pub next_after_run_id: Option<String>,
    pub scanned: u32,
}

#[derive(CandidType, Deserialize, Debug, Eq, PartialEq)]
pub struct WorkflowOutboxPage {
    pub entries: Vec<kokonut_workflow::OutboxEvent>,
    pub next_after_event_id: Option<String>,
    pub scanned: u32,
}

fn workflow_schedule_key(organization_id: &str, run_id: &str) -> String {
    format!("workflowschedule:{organization_id}:{run_id}")
}

fn workflow_outbox_key(organization_id: &str, event_id: &str) -> String {
    format!("workflowoutbox:{organization_id}:{event_id}")
}

fn checked_workflow_id(value: &str, field: &str) -> ApiResult<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() || trimmed.len() > kokonut_workflow::MAX_ID_BYTES {
        return Err(CoreError::InvalidInput(format!(
            "{field} must be non-empty and bounded by {} bytes",
            kokonut_workflow::MAX_ID_BYTES
        )));
    }
    Ok(trimmed.to_owned())
}

fn workflow_retry_policy() -> kokonut_workflow::RetryPolicy {
    kokonut_workflow::RetryPolicy::new(3, 1_000_000_000, 60_000_000_000)
        .expect("static retry policy is valid")
}

#[allow(clippy::too_many_arguments)]
fn insert_workflow_outbox_event(
    organization_id: &str,
    event_id: &str,
    payload_digest: &str,
    originating_workflow: Option<String>,
    source_table: Option<&str>,
    source_id: Option<&str>,
    due_at_ns: u64,
    created_at_ns: u64,
) -> ApiResult<bool> {
    let key = workflow_outbox_key(organization_id, event_id);
    if record_map_contains(&WORKFLOW_OUTBOX, &key) {
        return Ok(false);
    }
    let event = kokonut_workflow::OutboxEvent::new(
        event_id,
        organization_id,
        event_id,
        1,
        payload_digest,
        originating_workflow,
        workflow_retry_policy(),
        due_at_ns,
        created_at_ns,
    )
    .map_err(workflow_error_to_core)?
    .with_source_lineage(
        source_table.map(str::to_owned),
        source_id.map(str::to_owned),
    )
    .map_err(workflow_error_to_core)?;
    let bytes = encode_record(&event)?;
    record_map_put(&WORKFLOW_OUTBOX, key, bytes);
    Ok(true)
}

fn workflow_error_to_core(error: kokonut_workflow::WorkflowError) -> CoreError {
    CoreError::InvalidInput(error.message())
}

#[update]
fn schedule_workflow_run(
    organization_id: String,
    input: GovernanceWorkflowScheduleInput,
    idempotency_key: String,
) -> ApiResult<kokonut_workflow::WorkflowRun> {
    let caller = authenticated_update_caller(&idempotency_key)?;
    require_capability(caller, &organization_id, Capability::ManageGovernance)?;

    let run_id = checked_workflow_id(&input.run_id, "run_id")?;
    let definition_id = checked_workflow_id(&input.definition_id, "definition_id")?;
    let key = workflow_schedule_key(&organization_id, &run_id);

    let receipt_key = receipt_key("workflow_schedule", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: WorkflowScheduleReceipt = decode(&bytes.0)?;
        if receipt.organization_id != organization_id
            || receipt.run_id != run_id
            || receipt.definition_id != definition_id
            || receipt.due_at_ns != input.due_at_ns
        {
            return Err(CoreError::IdempotencyConflict);
        }
        let stored = record_map_get(&WORKFLOW_SCHEDULES, &key).ok_or(CoreError::NotFound)?;
        let stored: StoredWorkflowSchedule = decode(&stored.0)?;
        return Ok(stored.run);
    }

    if record_map_contains(&WORKFLOW_SCHEDULES, &key) {
        return Err(CoreError::AlreadyExists);
    }

    let now = api::time();
    let run = kokonut_workflow::WorkflowRun::scheduled(
        run_id.clone(),
        definition_id.clone(),
        organization_id.clone(),
        input.due_at_ns,
        now,
    )
    .map_err(workflow_error_to_core)?;
    let stored = StoredWorkflowSchedule {
        run: run.clone(),
        event_emitted: false,
    };
    let stored_bytes = encode_record(&stored)?;
    let receipt_bytes = encode_record(&WorkflowScheduleReceipt {
        organization_id: organization_id.clone(),
        run_id: run_id.clone(),
        definition_id,
        due_at_ns: input.due_at_ns,
        result_run_id: run_id.clone(),
    })?;

    // Domain schedule + durable event scheduling intent commit in one update;
    // `process_due_workflow_schedules` atomically emits event intent when due.
    WORKFLOW_SCHEDULES.with(|schedules| {
        schedules
            .borrow_mut()
            .insert(key, StableBytes(stored_bytes));
    });
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "workflow_schedule_created",
        AuditSubject::proposal(format!("{organization_id}/workflow/{run_id}")),
        now,
    )?;
    rearm_workflow_timer();
    Ok(run)
}

#[query]
fn list_workflow_schedules(
    organization_id: String,
    after_run_id: Option<String>,
    limit: Option<u16>,
) -> ApiResult<WorkflowSchedulePage> {
    let caller = authenticated_caller()?;
    require_capability(caller, &organization_id, Capability::ReadGovernance)?;
    let limit = resolve_page_limit(limit)?;
    let prefix = format!("workflowschedule:{organization_id}:");
    let start = match after_run_id.as_deref() {
        Some(after) => RangeBound::Excluded(workflow_schedule_key(&organization_id, after)),
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = WORKFLOW_SCHEDULES.with(|schedules| {
        let schedules = schedules.borrow();
        schedules
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<StoredWorkflowSchedule>(&bytes.0).map(|stored| stored.run))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_run_id = if has_more {
        entries.last().map(|run| run.run_id.clone())
    } else {
        None
    };
    Ok(WorkflowSchedulePage {
        entries,
        next_after_run_id,
        scanned,
    })
}

#[query]
fn list_workflow_outbox(
    organization_id: String,
    after_event_id: Option<String>,
    limit: Option<u16>,
) -> ApiResult<WorkflowOutboxPage> {
    let caller = authenticated_caller()?;
    require_capability(caller, &organization_id, Capability::ReadGovernance)?;
    let limit = resolve_page_limit(limit)?;
    let prefix = format!("workflowoutbox:{organization_id}:");
    let start = match after_event_id.as_deref() {
        Some(after) => RangeBound::Excluded(workflow_outbox_key(&organization_id, after)),
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = WORKFLOW_OUTBOX.with(|outbox| {
        let outbox = outbox.borrow();
        outbox
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<kokonut_workflow::OutboxEvent>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_event_id = if has_more {
        entries.last().map(|event| event.event_id.clone())
    } else {
        None
    };
    Ok(WorkflowOutboxPage {
        entries,
        next_after_event_id,
        scanned,
    })
}

/// Bounded sweep: finds due schedules + emits event intents atomically;
/// returns count emitted. Never assumes delivery; dispatcher reconciliation
/// is PR10. Idempotent event key prevents duplicate intents on replay.
pub fn process_due_workflow_schedules() -> u32 {
    let now = api::time();
    let prefix = "workflowschedule:".to_owned();
    let candidates: Vec<(String, StoredWorkflowSchedule)> = WORKFLOW_SCHEDULES.with(|schedules| {
        let schedules = schedules.borrow();
        schedules
            .range((RangeBound::Included(prefix.clone()), RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(MAX_WORKFLOW_SWEEP)
            .filter_map(|entry| {
                decode::<StoredWorkflowSchedule>(&entry.value().0)
                    .ok()
                    .map(|stored| (entry.key().clone(), stored))
            })
            .collect()
    });

    let mut emitted: u32 = 0;
    for (key, mut stored) in candidates {
        if emitted as usize >= MAX_WORKFLOW_SWEEP {
            break;
        }
        if stored.event_emitted || stored.run.due_at_ns > now {
            continue;
        }
        // `stored.run.status` Pending + `due_at_ns <= now`; emit + mark.
        let rest = key.strip_prefix("workflowschedule:").unwrap_or("");
        let organization_id = rest.split(':').next().unwrap_or("").to_owned();
        let event_id = format!("workflow_run_{}", stored.run.run_id);
        let payload_digest = format!("{}/{}/event-intent", organization_id, stored.run.run_id);
        let inserted = insert_workflow_outbox_event(
            &organization_id,
            &event_id,
            &payload_digest,
            stored
                .run
                .terminal_outcome
                .clone()
                .or(Some(stored.run.definition_id.clone())),
            Some("workflow_schedule"),
            Some(stored.run.run_id.as_str()),
            now,
            now,
        )
        .unwrap_or(false);
        // Mark `event_emitted` even when `inserted == false`, because the
        // event key already exists (replay/missed-work sweep after upgrade).
        stored.event_emitted = true;
        stored.run.status = kokonut_workflow::OutboxStatus::Delivered;
        stored.run.terminal_outcome = Some(if inserted {
            "event_intent_emitted".to_owned()
        } else {
            "event_intent_already_present".to_owned()
        });
        stored.run.updated_at_ns = now;
        if let Ok(bytes) = encode_record(&stored) {
            record_map_put(&WORKFLOW_SCHEDULES, key, bytes);
        }
        if inserted {
            emitted += 1;
        }
    }
    emitted
}

/// Earliest eligible due time among un-emitted schedules, or `None`.
fn next_workflow_due_at_ns() -> Option<u64> {
    let prefix = "workflowschedule:".to_owned();
    WORKFLOW_SCHEDULES.with(|schedules| {
        let schedules = schedules.borrow();
        schedules
            .range((RangeBound::Included(prefix.clone()), RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .filter_map(|entry| decode::<StoredWorkflowSchedule>(&entry.value().0).ok())
            .filter(|stored| !stored.event_emitted)
            .map(|stored| stored.run.due_at_ns)
            .min()
    })
}

/// Re-arm the canister global timer for the earliest persisted schedule;
/// `global_timer_set(0)` disables when nothing is eligible. Persisted state
/// is authoritative; timers only trigger.
pub fn rearm_workflow_timer() {
    match next_workflow_due_at_ns() {
        Some(due_at_ns) => {
            api::global_timer_set(due_at_ns);
        }
        None => {
            api::global_timer_set(0);
        }
    }
}

/// `post_upgrade`: reconstruct timers + bounded missed-work sweep from
/// persisted schedules; nothing depends on timer registration surviving.
pub fn recover_workflow_timers() {
    #[cfg(feature = "budget-instrumentation")]
    let __phase5_instr_before = phase5_instructions_before();
    #[cfg(feature = "budget-instrumentation")]
    let __phase5_stable_before = phase5_stable_pages_before();
    process_due_workflow_schedules();
    rearm_workflow_timer();
    #[cfg(feature = "budget-instrumentation")]
    phase5_budget(
        "timer_recovery",
        __phase5_instr_before,
        __phase5_stable_before,
    );
}

/// Atomically append a governance notification / external-action intent.
/// Used by `approve_governance_proposal`; no external effect is performed
/// here; PR11 supplies a deterministic adapter; PR10 dispatches. Event key is
/// tenant-scoped + namespaced; replays do not duplicate intent.
pub fn append_governance_workflow_event(
    organization_id: &str,
    proposal_key: &str,
    kind: &str,
    reason: &str,
    occurred_at_ns: u64,
) -> ApiResult<bool> {
    let event_id = format!("governance_proposal_{kind}_{proposal_key}");
    let payload_digest =
        sha256_hex(format!("{organization_id}/{proposal_key}/{kind}/{reason}").as_bytes());
    insert_workflow_outbox_event(
        organization_id,
        &event_id,
        &payload_digest,
        Some(format!("governance_proposal:{proposal_key}")),
        Some("governance_proposal"),
        Some(proposal_key),
        occurred_at_ns,
        occurred_at_ns,
    )
}

// ---------------------------------------------------------------------------
// Phase 5 PR #10: durable outbox dispatcher.
//
// Leased claims; durable attempts + outcomes; bounded retry; dead letter;
// poison isolation; reclaim; explicitly authorized replay + discard (+
// audit); consumer idempotency. Built on `kokonut_workflow::OutboxEvent`
// pure transitions + appended PR9 `WORKFLOW_OUTBOX`. Claims are atomic;
// replayed / retried / reclaimed events cannot create a second business
// effect *on their own*; consumers de-duplicate by tenant-scoped event ID +
// idempotency key; external effects are reconciled, never assumed. No
// external provider; no arbitrary action; no production claims.
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct WorkflowOutboxTransitionReceipt {
    organization_id: String,
    event_id: String,
    action: String,
    request_digest: String,
    result: kokonut_workflow::OutboxEvent,
}

fn workflow_outbox_find(
    organization_id: &str,
    event_id: &str,
) -> ApiResult<(String, kokonut_workflow::OutboxEvent)> {
    let key = workflow_outbox_key(organization_id, event_id);
    let stored = record_map_get(&WORKFLOW_OUTBOX, &key).ok_or(CoreError::NotFound)?;
    let event: kokonut_workflow::OutboxEvent = decode(&stored.0)?;
    Ok((key, event))
}

fn workflow_outbox_save(key: String, event: &kokonut_workflow::OutboxEvent) -> ApiResult<()> {
    let bytes = encode_record(event)?;
    record_map_put(&WORKFLOW_OUTBOX, key, bytes);
    Ok(())
}

fn workflow_receipt_check(
    caller: Principal,
    action: &str,
    organization_id: &str,
    event_id: &str,
    request_digest: &str,
    idempotency_key: &str,
) -> ApiResult<Option<kokonut_workflow::OutboxEvent>> {
    let receipt_key = receipt_key(action, caller, idempotency_key);
    let stored = idempotency_receipt_bytes(&receipt_key);
    let Some(bytes) = stored else {
        return Ok(None);
    };
    let receipt: WorkflowOutboxTransitionReceipt = decode(&bytes.0)?;
    if receipt.organization_id != organization_id
        || receipt.event_id != event_id
        || receipt.action != action
        || receipt.request_digest != request_digest
    {
        return Err(CoreError::IdempotencyConflict);
    }
    Ok(Some(receipt.result))
}

fn workflow_receipt_store(
    caller: Principal,
    action: &str,
    organization_id: &str,
    event_id: &str,
    request_digest: &str,
    idempotency_key: &str,
    result: &kokonut_workflow::OutboxEvent,
) -> ApiResult<()> {
    let receipt_key = receipt_key(action, caller, idempotency_key);
    let bytes = encode_record(&WorkflowOutboxTransitionReceipt {
        organization_id: organization_id.to_owned(),
        event_id: event_id.to_owned(),
        action: action.to_owned(),
        request_digest: request_digest.to_owned(),
        result: result.clone(),
    })?;
    insert_idempotency_receipt(receipt_key, bytes);
    Ok(())
}

/// `Claim` eligible due events (`Pending`, `RetryScheduled`, expired
/// `Leased`, excluding terminal + poisoned + max attempts) with durable
/// leases. Bounded `limit`. `lease_owner`, `lease_token`, `lease_duration`;
/// `LeaseExpired` reclaim; stale tokens can't complete. Atomic per event.
/// Returns claimed events. Consumer reads `event.dedupe_key()`.
#[update]
fn claim_workflow_outbox(
    organization_id: String,
    lease_owner: String,
    lease_token: String,
    lease_duration_ns: u64,
    limit: Option<u16>,
) -> ApiResult<Vec<kokonut_workflow::OutboxEvent>> {
    let caller = authenticated_caller()?;
    require_capability(caller, &organization_id, Capability::ManageGovernance)?;
    let lease_owner = checked_workflow_id(&lease_owner, "lease_owner")?;
    let lease_token = checked_workflow_id(&lease_token, "lease_token")?;
    if lease_duration_ns == 0 {
        return Err(CoreError::InvalidInput(
            "lease_duration_ns must be at least 1".to_owned(),
        ));
    }
    let limit = resolve_page_limit(limit)?.min(MAX_WORKFLOW_SWEEP);

    let prefix = format!("workflowoutbox:{organization_id}:");
    let now = api::time();

    // Bounded scan; `claim` re-checks eligibility + reclaim + max attempts.
    let candidates: Vec<(String, kokonut_workflow::OutboxEvent)> = WORKFLOW_OUTBOX.with(|outbox| {
        let outbox = outbox.borrow();
        outbox
            .range((RangeBound::Included(prefix.clone()), RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(MAX_WORKFLOW_SWEEP * 4)
            .filter_map(|entry| {
                decode::<kokonut_workflow::OutboxEvent>(&entry.value().0)
                    .ok()
                    .map(|event| (entry.key().clone(), event))
            })
            .collect()
    });

    let mut claimed: Vec<kokonut_workflow::OutboxEvent> = Vec::new();
    for (key, mut event) in candidates {
        if claimed.len() >= limit {
            break;
        }
        match event.claim(&lease_owner, &lease_token, now, lease_duration_ns) {
            Ok(()) => {
                let event_snapshot = event.clone();
                workflow_outbox_save(key, &event)?;
                claimed.push(event_snapshot);
            }
            Err(kokonut_workflow::WorkflowError::MaxAttemptsExceeded)
            | Err(kokonut_workflow::WorkflowError::Poisoned) => {
                // `claim` may have moved expired max-attempt events to
                // `DeadLettered`; persist that + continue isolation.
                let event_snapshot = event.clone();
                workflow_outbox_save(key, &event)?;
                let _ = event_snapshot;
                continue;
            }
            Err(_) => continue,
        }
    }
    Ok(claimed)
}

/// `Leased -> Delivered`, terminal; matching `lease_owner` + `lease_token`.
/// Idempotent replay returns original result; changed replay conflicts.
/// `external` delivery/confirmation itself is reconciled by adapter (PR11);
/// canister never *assumes* external success — `mark_delivered` requires the
/// dispatcher report it.
#[update]
fn mark_workflow_outbox_delivered(
    organization_id: String,
    event_id: String,
    lease_owner: String,
    lease_token: String,
    idempotency_key: String,
) -> ApiResult<kokonut_workflow::OutboxEvent> {
    let caller = authenticated_update_caller(&idempotency_key)?;
    require_capability(caller, &organization_id, Capability::ManageGovernance)?;
    let event_id = checked_workflow_id(&event_id, "event_id")?;
    let lease_owner = checked_workflow_id(&lease_owner, "lease_owner")?;
    let lease_token = checked_workflow_id(&lease_token, "lease_token")?;

    let action = "workflow_outbox_delivered";
    let request_digest = sha256_hex(format!("{lease_owner}/{lease_token}").as_bytes());
    if let Some(result) = workflow_receipt_check(
        caller,
        action,
        &organization_id,
        &event_id,
        &request_digest,
        &idempotency_key,
    )? {
        return Ok(result);
    }

    let (key, mut event) = workflow_outbox_find(&organization_id, &event_id)?;
    let now = api::time();
    event
        .mark_delivered(&lease_owner, &lease_token, now)
        .map_err(workflow_error_to_core)?;
    let result = event.clone();
    workflow_outbox_save(key, &event)?;
    workflow_receipt_store(
        caller,
        action,
        &organization_id,
        &event_id,
        &request_digest,
        &idempotency_key,
        &result,
    )?;
    record_audit(
        caller,
        action,
        AuditSubject::proposal(format!("{organization_id}/workflow/{event_id}")),
        now,
    )?;
    Ok(result)
}

/// `Leased -> RetryScheduled`, or `Leased -> DeadLettered` when attempts
/// are exceeded; bounded `error`; bounded backoff; matching lease.
#[update]
fn mark_workflow_outbox_failed(
    organization_id: String,
    event_id: String,
    lease_owner: String,
    lease_token: String,
    error: String,
    idempotency_key: String,
) -> ApiResult<kokonut_workflow::OutboxEvent> {
    let caller = authenticated_update_caller(&idempotency_key)?;
    require_capability(caller, &organization_id, Capability::ManageGovernance)?;
    let event_id = checked_workflow_id(&event_id, "event_id")?;
    let lease_owner = checked_workflow_id(&lease_owner, "lease_owner")?;
    let lease_token = checked_workflow_id(&lease_token, "lease_token")?;
    if error.len() > kokonut_workflow::MAX_REASON_BYTES {
        return Err(CoreError::InvalidInput("error is too long".to_owned()));
    }

    let action = "workflow_outbox_failed";
    let request_digest = sha256_hex(format!("{lease_owner}/{lease_token}/{error}").as_bytes());
    if let Some(result) = workflow_receipt_check(
        caller,
        action,
        &organization_id,
        &event_id,
        &request_digest,
        &idempotency_key,
    )? {
        return Ok(result);
    }

    let (key, mut event) = workflow_outbox_find(&organization_id, &event_id)?;
    let now = api::time();
    event
        .mark_failed(&lease_owner, &lease_token, &error, now)
        .map_err(workflow_error_to_core)?;
    let result = event.clone();
    workflow_outbox_save(key, &event)?;
    workflow_receipt_store(
        caller,
        action,
        &organization_id,
        &event_id,
        &request_digest,
        &idempotency_key,
        &result,
    )?;
    record_audit(
        caller,
        action,
        AuditSubject::proposal(format!("{organization_id}/workflow/{event_id}")),
        now,
    )?;
    Ok(result)
}

/// `Leased -> DeadLettered`, `poisoned`; poison-event isolation; cannot
/// block other events; no automatic retry; explicit replay/discard.
#[update]
fn mark_workflow_outbox_poisoned(
    organization_id: String,
    event_id: String,
    lease_owner: String,
    lease_token: String,
    reason: String,
    idempotency_key: String,
) -> ApiResult<kokonut_workflow::OutboxEvent> {
    let caller = authenticated_update_caller(&idempotency_key)?;
    require_capability(caller, &organization_id, Capability::ManageGovernance)?;
    let event_id = checked_workflow_id(&event_id, "event_id")?;
    let lease_owner = checked_workflow_id(&lease_owner, "lease_owner")?;
    let lease_token = checked_workflow_id(&lease_token, "lease_token")?;
    let reason = checked_workflow_id(&reason, "reason")?;

    let action = "workflow_outbox_poisoned";
    let request_digest = sha256_hex(format!("{lease_owner}/{lease_token}/{reason}").as_bytes());
    if let Some(result) = workflow_receipt_check(
        caller,
        action,
        &organization_id,
        &event_id,
        &request_digest,
        &idempotency_key,
    )? {
        return Ok(result);
    }

    let (key, mut event) = workflow_outbox_find(&organization_id, &event_id)?;
    let now = api::time();
    event
        .mark_poisoned(&lease_owner, &lease_token, &reason, now)
        .map_err(workflow_error_to_core)?;
    let result = event.clone();
    workflow_outbox_save(key, &event)?;
    workflow_receipt_store(
        caller,
        action,
        &organization_id,
        &event_id,
        &request_digest,
        &idempotency_key,
        &result,
    )?;
    record_audit(
        caller,
        action,
        AuditSubject::proposal(format!("{organization_id}/workflow/{event_id}")),
        now,
    )?;
    Ok(result)
}

/// `Leased -> DeadLettered`, terminal; **ambiguous or irreversible outcomes
/// require human intervention**; no automatic retry; explicit replay/discard.
#[update]
fn mark_workflow_outbox_requires_human(
    organization_id: String,
    event_id: String,
    lease_owner: String,
    lease_token: String,
    reason: String,
    idempotency_key: String,
) -> ApiResult<kokonut_workflow::OutboxEvent> {
    let caller = authenticated_update_caller(&idempotency_key)?;
    require_capability(caller, &organization_id, Capability::ManageGovernance)?;
    let event_id = checked_workflow_id(&event_id, "event_id")?;
    let lease_owner = checked_workflow_id(&lease_owner, "lease_owner")?;
    let lease_token = checked_workflow_id(&lease_token, "lease_token")?;
    let reason = checked_workflow_id(&reason, "reason")?;

    let action = "workflow_outbox_requires_human";
    let request_digest = sha256_hex(format!("{lease_owner}/{lease_token}/{reason}").as_bytes());
    if let Some(result) = workflow_receipt_check(
        caller,
        action,
        &organization_id,
        &event_id,
        &request_digest,
        &idempotency_key,
    )? {
        return Ok(result);
    }

    let (key, mut event) = workflow_outbox_find(&organization_id, &event_id)?;
    let now = api::time();
    event
        .mark_requires_human(&lease_owner, &lease_token, &reason, now)
        .map_err(workflow_error_to_core)?;
    let result = event.clone();
    workflow_outbox_save(key, &event)?;
    workflow_receipt_store(
        caller,
        action,
        &organization_id,
        &event_id,
        &request_digest,
        &idempotency_key,
        &result,
    )?;
    record_audit(
        caller,
        action,
        AuditSubject::proposal(format!("{organization_id}/workflow/{event_id}")),
        now,
    )?;
    Ok(result)
}

/// `Reclaim` expired `Leased -> RetryScheduled`, or `DeadLettered` if
/// attempts are exceeded. Terminal untouched. `LeaseHeld`. Bounded.
#[update]
fn reclaim_workflow_outbox_lease(
    organization_id: String,
    event_id: String,
    idempotency_key: String,
) -> ApiResult<kokonut_workflow::OutboxEvent> {
    let caller = authenticated_update_caller(&idempotency_key)?;
    require_capability(caller, &organization_id, Capability::ManageGovernance)?;
    let event_id = checked_workflow_id(&event_id, "event_id")?;

    let (key, mut event) = workflow_outbox_find(&organization_id, &event_id)?;
    let now = api::time();
    let reclaimed = event
        .reclaim_expired_lease(now)
        .map_err(workflow_error_to_core)?;
    let result = event.clone();
    if reclaimed {
        workflow_outbox_save(key, &event)?;
        record_audit(
            caller,
            "workflow_outbox_reclaimed",
            AuditSubject::proposal(format!("{organization_id}/workflow/{event_id}")),
            now,
        )?;
    }
    Ok(result)
}

/// `DeadLettered -> Discarded`, terminal; explicitly authorized + audited.
#[update]
fn discard_workflow_outbox_event(
    organization_id: String,
    event_id: String,
    reason: String,
    idempotency_key: String,
) -> ApiResult<kokonut_workflow::OutboxEvent> {
    let caller = authenticated_update_caller(&idempotency_key)?;
    require_capability(caller, &organization_id, Capability::ManageGovernance)?;
    let event_id = checked_workflow_id(&event_id, "event_id")?;
    let reason = checked_workflow_id(&reason, "reason")?;

    let action = "workflow_outbox_discarded";
    let request_digest = sha256_hex(reason.as_bytes());
    if let Some(result) = workflow_receipt_check(
        caller,
        action,
        &organization_id,
        &event_id,
        &request_digest,
        &idempotency_key,
    )? {
        return Ok(result);
    }

    let (key, mut event) = workflow_outbox_find(&organization_id, &event_id)?;
    let now = api::time();
    event
        .discard(&reason, now)
        .map_err(workflow_error_to_core)?;
    let result = event.clone();
    workflow_outbox_save(key, &event)?;
    workflow_receipt_store(
        caller,
        action,
        &organization_id,
        &event_id,
        &request_digest,
        &idempotency_key,
        &result,
    )?;
    record_audit(
        caller,
        action,
        AuditSubject::proposal(format!("{organization_id}/workflow/{event_id}")),
        now,
    )?;
    Ok(result)
}

/// `DeadLettered`/`Discarded -> Pending`, reset attempts + terminal +
/// poisoned + last-error + lease; `due_at=now`. **Separate, explicitly
/// authorized** `may_manage_governance` replay; audited; `reason`; not a
/// silent retry. Replayed events remain consumer-idempotent.
#[update]
fn replay_workflow_outbox_event(
    organization_id: String,
    event_id: String,
    reason: String,
    idempotency_key: String,
) -> ApiResult<kokonut_workflow::OutboxEvent> {
    #[cfg(feature = "budget-instrumentation")]
    let __phase5_instr_before = phase5_instructions_before();
    #[cfg(feature = "budget-instrumentation")]
    let __phase5_stable_before = phase5_stable_pages_before();
    let caller = authenticated_update_caller(&idempotency_key)?;
    require_capability(caller, &organization_id, Capability::ManageGovernance)?;
    let event_id = checked_workflow_id(&event_id, "event_id")?;
    let reason = checked_workflow_id(&reason, "reason")?;

    let action = "workflow_outbox_replayed";
    let request_digest = sha256_hex(reason.as_bytes());
    if let Some(result) = workflow_receipt_check(
        caller,
        action,
        &organization_id,
        &event_id,
        &request_digest,
        &idempotency_key,
    )? {
        return Ok(result);
    }

    let (key, mut event) = workflow_outbox_find(&organization_id, &event_id)?;
    let now = api::time();
    event.replay(now).map_err(workflow_error_to_core)?;
    let result = event.clone();
    workflow_outbox_save(key, &event)?;
    workflow_receipt_store(
        caller,
        action,
        &organization_id,
        &event_id,
        &request_digest,
        &idempotency_key,
        &result,
    )?;
    record_audit(
        caller,
        action,
        AuditSubject::proposal(format!("{organization_id}/workflow/{event_id}")),
        now,
    )?;
    // Re-arm in case schedules/outbox recovery needs it; no external effect.
    rearm_workflow_timer();
    #[cfg(feature = "budget-instrumentation")]
    phase5_budget(
        "outbox_replay",
        __phase5_instr_before,
        __phase5_stable_before,
    );
    Ok(result)
}

// ---------------------------------------------------------------------------
// Phase 5 PR #11: deterministic workflow adapters.
//
// Dispatches one eligible `WORKFLOW_OUTBOX` event through a closed,
// deterministic, local test-double adapter. No live provider; no email,
// webhook, chat, HTTP, chain call; no arbitrary HTTP/canister call/JSON-RPC;
// no external credentials. `AdapterRecord` returns source + version, action,
// payload digest, external reference (local-test://...), delivery/confirmation
// /failure, reconciliation + human disposition. Failure paths route PR10
// `mark_failed` (retry), `mark_poisoned`, `mark_requires_human`; `Confirmed`
// routes `mark_delivered`. Consumer remains idempotent; external effects are
// reconciled, not assumed. Ambiguous/irreversible `Unknown`, permanent
// failure, reconciliation conflicts + requires-human route to
// `mark_requires_human`, not auto-retry.
// ---------------------------------------------------------------------------

#[derive(CandidType, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkflowAdapterDispatch {
    pub event_id: String,
    pub outbox_event: kokonut_workflow::OutboxEvent,
    pub adapter_record: kokonut_workflow::adapter::AdapterRecord,
}

#[update]
fn dispatch_workflow_outbox_once(
    organization_id: String,
    lease_owner: String,
    lease_token: String,
    lease_duration_ns: u64,
) -> ApiResult<WorkflowAdapterDispatch> {
    let caller = authenticated_caller()?;
    require_capability(caller, &organization_id, Capability::ManageGovernance)?;
    let lease_owner = checked_workflow_id(&lease_owner, "lease_owner")?;
    let lease_token = checked_workflow_id(&lease_token, "lease_token")?;
    if lease_duration_ns == 0 {
        return Err(CoreError::InvalidInput(
            "lease_duration_ns must be at least 1".to_owned(),
        ));
    }

    let prefix = format!("workflowoutbox:{organization_id}:");
    let now = api::time();

    let candidates: Vec<(String, kokonut_workflow::OutboxEvent)> = WORKFLOW_OUTBOX.with(|outbox| {
        let outbox = outbox.borrow();
        outbox
            .range((RangeBound::Included(prefix.clone()), RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(MAX_WORKFLOW_SWEEP * 4)
            .filter_map(|entry| {
                decode::<kokonut_workflow::OutboxEvent>(&entry.value().0)
                    .ok()
                    .map(|event| (entry.key().clone(), event))
            })
            .collect()
    });

    let mut claimed_event: Option<(String, kokonut_workflow::OutboxEvent)> = None;
    for (key, mut event) in candidates {
        match event.claim(&lease_owner, &lease_token, now, lease_duration_ns) {
            Ok(()) => {
                workflow_outbox_save(key.clone(), &event)?;
                claimed_event = Some((key, event));
                break;
            }
            Err(kokonut_workflow::WorkflowError::MaxAttemptsExceeded)
            | Err(kokonut_workflow::WorkflowError::Poisoned) => {
                let _ = workflow_outbox_save(key, &event);
                continue;
            }
            Err(_) => continue,
        }
    }

    let (key, mut event) = claimed_event.ok_or(CoreError::NotFound)?;
    let event_id = event.event_id.clone();

    // Source record + version + action + payload digest come from the event;
    // payload is a closed `GovernanceNotification`. No arbitrary provider
    // input. PR9's approved proposal intents match `governance_proposal_*`.
    let proposal_key = event
        .event_id
        .strip_prefix("governance_proposal_approved_")
        .unwrap_or(event.event_id.as_str())
        .to_owned();
    let notification_kind = if event.event_id.starts_with("governance_proposal_approved_") {
        "approved".to_owned()
    } else {
        "workflow_run".to_owned()
    };
    let request = kokonut_workflow::adapter::governance_notification_request_from_outbox(
        &event,
        proposal_key,
        notification_kind,
        None,
    )
    .map_err(workflow_error_to_core)?;
    let response =
        kokonut_workflow::adapter::dispatch_deterministic_governance_notification(&request)
            .map_err(workflow_error_to_core)?;
    let adapter_record = response.record;

    let delivery_state = adapter_record.delivery_state;
    let failure_reason = adapter_record
        .failure_reason
        .clone()
        .unwrap_or_else(|| "adapter did not confirm".to_owned());
    match delivery_state {
        kokonut_workflow::adapter::AdapterDeliveryState::Confirmed => event
            .mark_delivered(&lease_owner, &lease_token, api::time())
            .map_err(workflow_error_to_core)?,
        kokonut_workflow::adapter::AdapterDeliveryState::RetryableFailure => event
            .mark_failed(&lease_owner, &lease_token, &failure_reason, api::time())
            .map_err(workflow_error_to_core)?,
        kokonut_workflow::adapter::AdapterDeliveryState::Poisoned => event
            .mark_poisoned(&lease_owner, &lease_token, &failure_reason, api::time())
            .map_err(workflow_error_to_core)?,
        kokonut_workflow::adapter::AdapterDeliveryState::PermanentFailure
        | kokonut_workflow::adapter::AdapterDeliveryState::RequiresHuman
        | kokonut_workflow::adapter::AdapterDeliveryState::Unknown => event
            .mark_requires_human(&lease_owner, &lease_token, &failure_reason, api::time())
            .map_err(workflow_error_to_core)?,
    }

    workflow_outbox_save(key, &event)?;
    let now = api::time();
    record_audit(
        caller,
        "workflow_adapter_dispatched",
        AuditSubject::proposal(format!("{organization_id}/workflow/{event_id}")),
        now,
    )?;

    Ok(WorkflowAdapterDispatch {
        event_id,
        outbox_event: event,
        adapter_record,
    })
}

// ---------------------------------------------------------------------------
// Phase 5 PR #12: supervised agent registry, manifests + scoped delegation.
//
// Appended stable memory IDs 43 (registrations) + 44 (delegations). Agent
// identity = cryptographic principal, not caller-supplied name. Controller-
// only registration. Organization-owner delegation; capabilities subset of
// closed manifest; `GovernanceSnapshotRead`, `GovernanceDraft`,
// `GovernanceDraftSubmit`; no `Verify`, `Publish`, `Attest`, `Approve`,
// `Spend`, arbitrary tools/URLs/code/credentials/model-provider keys;
// bounded schemas + resource limits; `manifest_version` + `manifest_hash`;
// `Active`,`Suspended`,`Revoked`; delegation `expires_at_ns`, revocation;
// self-grant denied; agent can't widen/renew; org + agent + capability
// re-check before every task/action (PR13); no automatic mapping from
// governance roles / authority domains. No agent secrets in canister
// memory.
// ---------------------------------------------------------------------------

fn agent_key(agent_principal: Principal) -> String {
    format!("agentregistration:{}", agent_principal.to_text())
}

fn agent_delegation_key(organization_id: &str, delegation_key: &str) -> String {
    format!("agentdelegation:{organization_id}:{delegation_key}")
}

fn agent_error(error: kokonut_agent::AgentError) -> CoreError {
    match error {
        kokonut_agent::AgentError::InvalidInput(message) => CoreError::InvalidInput(message),
        kokonut_agent::AgentError::Unauthorized
        | kokonut_agent::AgentError::SelfGrantDenied
        | kokonut_agent::AgentError::NotSubsetOfManifest
        | kokonut_agent::AgentError::CapabilityNotGranted
        | kokonut_agent::AgentError::Inactive
        | kokonut_agent::AgentError::Revoked
        | kokonut_agent::AgentError::Expired => CoreError::InvalidInput(error.message()),
        kokonut_agent::AgentError::NotFound | kokonut_agent::AgentError::SourceNotFound => {
            CoreError::NotFound
        }
        kokonut_agent::AgentError::AlreadyExists => CoreError::AlreadyExists,
        kokonut_agent::AgentError::IdempotencyConflict => CoreError::IdempotencyConflict,
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct AgentRegistrationReceipt {
    agent_principal: Principal,
    manifest_version: u32,
    manifest_hash: String,
    manifest: kokonut_agent::AgentManifest,
    result_id: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct AgentRevokeReceipt {
    agent_principal: Principal,
    result_status: kokonut_agent::AgentStatus,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct AgentDelegationReceipt {
    organization_id: String,
    delegation_key: String,
    agent_principal: Principal,
    capabilities: Vec<kokonut_agent::AgentCapability>,
    expires_at_ns: u64,
    result_key: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct AgentRevokeDelegationReceipt {
    organization_id: String,
    delegation_key: String,
    result_key: String,
}

#[derive(CandidType, Deserialize, Debug, Eq, PartialEq)]
pub struct AgentRegistrationPage {
    pub entries: Vec<kokonut_agent::AgentRegistration>,
    pub next_after_agent_principal: Option<String>,
    pub scanned: u32,
}

#[derive(CandidType, Deserialize, Debug, Eq, PartialEq)]
pub struct AgentDelegationPage {
    pub entries: Vec<kokonut_agent::AgentDelegation>,
    pub next_after_delegation_key: Option<String>,
    pub scanned: u32,
}

#[update]
fn register_agent(
    agent_principal: Principal,
    manifest: kokonut_agent::AgentManifest,
    idempotency_key: String,
) -> ApiResult<kokonut_agent::AgentRegistration> {
    let caller = authenticated_update_caller(&idempotency_key)?;
    // Controller-only registration. Agent cannot register/control itself; no
    // caller-supplied name; principal must not be anonymous; `caller` becomes
    // `controller`.
    if agent_principal == Principal::anonymous() || agent_principal == caller {
        return Err(CoreError::InvalidInput(
            "agent principal must be a real principal distinct from controller".to_owned(),
        ));
    }
    let manifest = manifest.checked().map_err(agent_error)?;

    let receipt_key = receipt_key("agent_registration", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: AgentRegistrationReceipt = decode(&bytes.0)?;
        let checked_manifest = manifest.clone();
        let _ = checked_manifest;
        if receipt.agent_principal != agent_principal
            || receipt.manifest_version != manifest.version
            || receipt.manifest != manifest
        {
            return Err(CoreError::IdempotencyConflict);
        }
        let stored = record_map_get(&AGENT_REGISTRATIONS, &agent_key(agent_principal))
            .ok_or(CoreError::NotFound)?;
        return decode(&stored.0);
    }

    let key = agent_key(agent_principal);
    if record_map_contains(&AGENT_REGISTRATIONS, &key) {
        return Err(CoreError::AlreadyExists);
    }

    let serialized_manifest = serde_json::to_vec(&manifest).map_err(|_| CoreError::StorageError)?;
    let manifest_hash = sha256_hex(&serialized_manifest);
    let registration = kokonut_agent::AgentRegistration {
        agent_principal,
        controller: caller,
        manifest_version: manifest.version,
        manifest_hash: manifest_hash.clone(),
        manifest: manifest.clone(),
        status: kokonut_agent::AgentStatus::Active,
        created_at_ns: api::time(),
    }
    .checked()
    .map_err(agent_error)?;
    let bytes = encode_record(&registration)?;
    let receipt_bytes = encode_record(&AgentRegistrationReceipt {
        agent_principal,
        manifest_version: registration.manifest_version,
        manifest_hash,
        manifest,
        result_id: key.clone(),
    })?;

    record_map_put(&AGENT_REGISTRATIONS, key, bytes);
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "agent_registered",
        AuditSubject::agent(agent_principal.to_text()),
        registration.created_at_ns,
    )?;
    Ok(registration)
}

#[query]
fn get_agent(agent_principal: Principal) -> ApiResult<kokonut_agent::AgentRegistration> {
    let caller = authenticated_caller()?;
    let stored = record_map_get(&AGENT_REGISTRATIONS, &agent_key(agent_principal))
        .ok_or(CoreError::NotFound)?;
    let registration: kokonut_agent::AgentRegistration = decode(&stored.0)?;
    // Controller + registered agents + organization-independent registry reads
    // are not public; repo gateway protected-by-default applies. We keep this
    // query restricted to controller + agent itself + any organization member
    // checking delegation separately. Denial reveals nothing extra.
    if registration.controller != caller && registration.agent_principal != caller {
        return Err(CoreError::NotFound);
    }
    Ok(registration)
}

#[query]
fn list_agents(
    after_agent_principal: Option<String>,
    limit: Option<u16>,
) -> ApiResult<AgentRegistrationPage> {
    let caller = authenticated_caller()?;
    let limit = resolve_page_limit(limit)?;
    let prefix = "agentregistration:".to_owned();
    let start = match after_agent_principal.as_deref() {
        Some(after) => RangeBound::Excluded(format!("{prefix}{after}")),
        None => RangeBound::Included(prefix.clone()),
    };
    // Bounded scan + per-caller filter *before* `take(limit + 1)`; only
    // registration controller sees its own agents in this phase.
    let scan_budget = MAX_WORKFLOW_SWEEP * 4;
    let mut matching: Vec<kokonut_agent::AgentRegistration> = Vec::new();
    let raw_batch: Vec<(String, StableBytes)> = AGENT_REGISTRATIONS.with(|registrations| {
        let registrations = registrations.borrow();
        registrations
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(scan_budget)
            .map(|entry| (entry.key().clone(), entry.value().clone()))
            .collect()
    });
    let mut last_scanned_key: Option<String> = None;
    for (key, bytes) in raw_batch {
        let key_suffix = key.strip_prefix(&prefix).unwrap_or("").to_owned();
        last_scanned_key = Some(key_suffix);
        let registration: kokonut_agent::AgentRegistration = decode(&bytes.0)?;
        if registration.controller == caller {
            matching.push(registration);
            if matching.len() > limit {
                break;
            }
        }
    }
    let scanned = matching.len() as u32;
    let has_more = matching.len() > limit;
    let entries = matching.into_iter().take(limit).collect::<Vec<_>>();
    let _ = last_scanned_key;
    let next_after_agent_principal = if has_more {
        entries
            .last()
            .map(|registration| registration.agent_principal.to_text())
    } else {
        None
    };
    Ok(AgentRegistrationPage {
        entries,
        next_after_agent_principal,
        scanned,
    })
}

#[update]
fn revoke_agent_registration(
    agent_principal: Principal,
    idempotency_key: String,
) -> ApiResult<kokonut_agent::AgentRegistration> {
    let caller = authenticated_update_caller(&idempotency_key)?;
    let key = agent_key(agent_principal);
    let stored = record_map_get(&AGENT_REGISTRATIONS, &key).ok_or(CoreError::NotFound)?;
    let mut registration: kokonut_agent::AgentRegistration = decode(&stored.0)?;
    if registration.controller != caller || caller == registration.agent_principal {
        return Err(CoreError::NotFound);
    }

    let receipt_key = receipt_key("agent_revoke_registration", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: AgentRevokeReceipt = decode(&bytes.0)?;
        if receipt.agent_principal != agent_principal {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(registration);
    }

    registration.status = kokonut_agent::AgentStatus::Revoked;
    let bytes = encode_record(&registration)?;
    let receipt_bytes = encode_record(&AgentRevokeReceipt {
        agent_principal,
        result_status: registration.status,
    })?;
    record_map_put(&AGENT_REGISTRATIONS, key, bytes);
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    let now = api::time();
    record_audit(
        caller,
        "agent_revoked",
        AuditSubject::agent(agent_principal.to_text()),
        now,
    )?;
    Ok(registration)
}

#[update]
fn delegate_agent_capabilities(
    organization_id: String,
    delegation_key: String,
    agent_principal: Principal,
    capabilities: Vec<kokonut_agent::AgentCapability>,
    expires_at_ns: u64,
    idempotency_key: String,
) -> ApiResult<kokonut_agent::AgentDelegation> {
    let caller = authenticated_update_caller(&idempotency_key)?;
    let organization = load_organization(&organization_id)?;
    if organization.owner != caller {
        return Err(CoreError::NotFound);
    }
    if caller == agent_principal {
        return Err(CoreError::InvalidInput(
            "an agent cannot grant, widen or renew its own capabilities".to_owned(),
        ));
    }
    let delegation_key = checked_workflow_id(&delegation_key, "delegation_key")?;

    let registration_stored = record_map_get(&AGENT_REGISTRATIONS, &agent_key(agent_principal))
        .ok_or(CoreError::NotFound)?;
    let registration: kokonut_agent::AgentRegistration = decode(&registration_stored.0)?;
    if registration.controller == agent_principal {
        return Err(CoreError::InvalidInput(
            "agent cannot control itself".to_owned(),
        ));
    }

    let receipt_key = receipt_key("agent_delegation", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: AgentDelegationReceipt = decode(&bytes.0)?;
        if receipt.organization_id != organization_id
            || receipt.delegation_key != delegation_key
            || receipt.agent_principal != agent_principal
            || receipt.capabilities != capabilities
            || receipt.expires_at_ns != expires_at_ns
        {
            return Err(CoreError::IdempotencyConflict);
        }
        let stored =
            record_map_get(&AGENT_DELEGATIONS, &receipt.result_key).ok_or(CoreError::NotFound)?;
        return decode(&stored.0);
    }

    let key = agent_delegation_key(&organization_id, &delegation_key);
    if record_map_contains(&AGENT_DELEGATIONS, &key) {
        return Err(CoreError::AlreadyExists);
    }

    let now = api::time();
    let delegation = kokonut_agent::AgentDelegation {
        delegation_key: delegation_key.clone(),
        organization_id: organization_id.clone(),
        agent_principal,
        granted_by: caller,
        capabilities: capabilities.clone(),
        created_at_ns: now,
        expires_at_ns,
        revoked_at_ns: None,
        status: kokonut_agent::DelegationStatus::Active,
    }
    .checked_against_manifest(&registration, now)
    .map_err(agent_error)?;
    let bytes = encode_record(&delegation)?;
    let receipt_bytes = encode_record(&AgentDelegationReceipt {
        organization_id: organization_id.clone(),
        delegation_key: delegation_key.clone(),
        agent_principal,
        capabilities,
        expires_at_ns,
        result_key: key.clone(),
    })?;

    AGENT_DELEGATIONS.with(|delegations| {
        delegations
            .borrow_mut()
            .insert(key.clone(), StableBytes(bytes));
    });
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "agent_delegation_granted",
        AuditSubject::agent_delegation(format!("{organization_id}/agent/{agent_principal}")),
        now,
    )?;
    Ok(delegation)
}

#[update]
fn revoke_agent_delegation(
    organization_id: String,
    delegation_key: String,
    idempotency_key: String,
) -> ApiResult<kokonut_agent::AgentDelegation> {
    let caller = authenticated_update_caller(&idempotency_key)?;
    let organization = load_organization(&organization_id)?;
    if organization.owner != caller || caller == Principal::anonymous() {
        return Err(CoreError::NotFound);
    }
    let key = agent_delegation_key(&organization_id, &delegation_key);
    let stored = record_map_get(&AGENT_DELEGATIONS, &key).ok_or(CoreError::NotFound)?;
    let mut delegation: kokonut_agent::AgentDelegation = decode(&stored.0)?;
    // Agent can't revoke/renew; org owner revocation.
    if caller == delegation.agent_principal {
        return Err(CoreError::NotFound);
    }

    let receipt_key = receipt_key("agent_revoke_delegation", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: AgentRevokeDelegationReceipt = decode(&bytes.0)?;
        if receipt.organization_id != organization_id || receipt.delegation_key != delegation_key {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(delegation);
    }

    let now = api::time();
    delegation.status = kokonut_agent::DelegationStatus::Revoked;
    delegation.revoked_at_ns = Some(now);
    let bytes = encode_record(&delegation)?;
    let receipt_bytes = encode_record(&AgentRevokeDelegationReceipt {
        organization_id: organization_id.clone(),
        delegation_key: delegation_key.clone(),
        result_key: key.clone(),
    })?;
    record_map_put(&AGENT_DELEGATIONS, key, bytes);
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "agent_delegation_revoked",
        AuditSubject::agent_delegation(format!(
            "{organization_id}/agent/{}",
            delegation.agent_principal
        )),
        now,
    )?;
    Ok(delegation)
}

#[query]
fn list_agent_delegations(
    organization_id: String,
    after_delegation_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<AgentDelegationPage> {
    let caller = authenticated_caller()?;
    let organization = load_organization(&organization_id)?;
    if organization.owner != caller {
        return Err(CoreError::NotFound);
    }
    let limit = resolve_page_limit(limit)?;
    let prefix = format!("agentdelegation:{organization_id}:");
    let start = match after_delegation_key.as_deref() {
        Some(after) => RangeBound::Excluded(agent_delegation_key(&organization_id, after)),
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = AGENT_DELEGATIONS.with(|delegations| {
        let delegations = delegations.borrow();
        delegations
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<kokonut_agent::AgentDelegation>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_delegation_key = if has_more {
        entries
            .last()
            .map(|delegation| delegation.delegation_key.clone())
    } else {
        None
    };
    Ok(AgentDelegationPage {
        entries,
        next_after_delegation_key,
        scanned,
    })
}

/// **Re-check expiry + revocation + subset + org + agent + capability before
/// every task/action.** Pure check; PR13 calls. No automatic governance-role
/// mapping. Returns `true` only if currently granted.
pub fn agent_capability_is_granted(
    organization_id: &str,
    agent_principal: Principal,
    capability: kokonut_agent::AgentCapability,
) -> bool {
    let registration_stored =
        match record_map_get(&AGENT_REGISTRATIONS, &agent_key(agent_principal)) {
            Some(stored) => stored,
            None => return false,
        };
    let Ok(registration) = decode::<kokonut_agent::AgentRegistration>(&registration_stored.0)
    else {
        return false;
    };
    let org_prefix = format!("agentdelegation:{organization_id}:");
    let delegations: Vec<kokonut_agent::AgentDelegation> = AGENT_DELEGATIONS.with(|delegations| {
        let delegations = delegations.borrow();
        delegations
            .range((
                RangeBound::Included(org_prefix.clone()),
                RangeBound::Unbounded,
            ))
            .take_while(|entry| entry.key().starts_with(&org_prefix))
            .take(MAX_WORKFLOW_SWEEP * 4)
            .filter_map(|entry| decode::<kokonut_agent::AgentDelegation>(&entry.value().0).ok())
            .collect()
    });
    let now = api::time();
    delegations.iter().any(|delegation| {
        kokonut_agent::authorize_capability(
            &registration,
            delegation,
            organization_id,
            agent_principal,
            capability,
            now,
        )
        .is_ok()
    })
}

// ---------------------------------------------------------------------------
// Phase 5 PR #13: supervised agent tasks, actions + human gates.
//
// Deterministic local draft generator. `AgentTask` outputs `Draft`/`Submitted`
// only; no governance mutation, verification, publication, attestation,
// approval, spend, chain call, external model/provider, arbitrary tool.
// Requires active `AgentRegistration` + organization-scoped `AgentDelegation`
// `GovernanceSnapshotRead` + `GovernanceDraft` for create, `GovernanceDraftSubmit`
// for submit; expiry + revocation + subset + org + agent re-checked. Input is
// authorized bounded `GovernanceSnapshot` + bounded `task_definition`.
// `input_digest`, `output_digest`, `provenance`, `task_id`, `agent_identity`,
// `originating_workflow`. `Draft -> Submitted`, human `ReviewGovernance`
// accept/reject separate; human `actor`, `reason`, `timestamp`; agent cannot
// accept/reject own output; no high-risk action. Append-only `AgentAction`
// history. Idempotent attempts + replay + conflict. Appended stable memory
// IDs 45 `AGENT_TASKS`, 46 `AGENT_ACTIONS`.
// ---------------------------------------------------------------------------

fn agent_task_key(organization_id: &str, task_id: &str) -> String {
    format!("agenttask:{organization_id}:{task_id}")
}

fn agent_action_key(organization_id: &str, task_id: &str, sequence: u64) -> String {
    format!("agentaction:{organization_id}:{task_id}:{sequence:012}")
}

fn agent_action_prefix(organization_id: &str, task_id: &str) -> String {
    format!("agentaction:{organization_id}:{task_id}:")
}

fn truncate_utf8(value: &str, max_bytes: usize) -> String {
    if value.len() <= max_bytes {
        return value.to_owned();
    }
    let mut end = max_bytes;
    while end > 0 && !value.is_char_boundary(end) {
        end -= 1;
    }
    value[..end].to_owned()
}

fn build_agent_governance_snapshot(organization_id: &str) -> (Vec<String>, String, u32) {
    let mut source_records: Vec<String> = Vec::new();
    let collect = |prefix: &str, source_records: &mut Vec<String>| {
        let org_prefix = prefix.to_owned();
        let keys: Vec<String> = match prefix {
            "govcircle" => GOVERNANCE_CIRCLES.with(|map| {
                let map = map.borrow();
                map.range((
                    RangeBound::Included(format!("{org_prefix}:{organization_id}:")),
                    RangeBound::Unbounded,
                ))
                .take_while(|entry| {
                    entry
                        .key()
                        .starts_with(&format!("{org_prefix}:{organization_id}:"))
                })
                .take(MAX_WORKFLOW_SWEEP)
                .map(|entry| entry.key().clone())
                .collect()
            }),
            "govrole" => GOVERNANCE_ROLES.with(|map| {
                let map = map.borrow();
                map.range((
                    RangeBound::Included(format!("{org_prefix}:{organization_id}:")),
                    RangeBound::Unbounded,
                ))
                .take_while(|entry| {
                    entry
                        .key()
                        .starts_with(&format!("{org_prefix}:{organization_id}:"))
                })
                .take(MAX_WORKFLOW_SWEEP)
                .map(|entry| entry.key().clone())
                .collect()
            }),
            "govassign" => GOVERNANCE_ASSIGNMENTS.with(|map| {
                let map = map.borrow();
                map.range((
                    RangeBound::Included(format!("{org_prefix}:{organization_id}:")),
                    RangeBound::Unbounded,
                ))
                .take_while(|entry| {
                    entry
                        .key()
                        .starts_with(&format!("{org_prefix}:{organization_id}:"))
                })
                .take(MAX_WORKFLOW_SWEEP)
                .map(|entry| entry.key().clone())
                .collect()
            }),
            "govtension" => GOVERNANCE_TENSIONS.with(|map| {
                let map = map.borrow();
                map.range((
                    RangeBound::Included(format!("{org_prefix}:{organization_id}:")),
                    RangeBound::Unbounded,
                ))
                .take_while(|entry| {
                    entry
                        .key()
                        .starts_with(&format!("{org_prefix}:{organization_id}:"))
                })
                .take(MAX_WORKFLOW_SWEEP)
                .map(|entry| entry.key().clone())
                .collect()
            }),
            "govproposal" => GOVERNANCE_PROPOSALS.with(|map| {
                let map = map.borrow();
                map.range((
                    RangeBound::Included(format!("{org_prefix}:{organization_id}:")),
                    RangeBound::Unbounded,
                ))
                .take_while(|entry| {
                    entry
                        .key()
                        .starts_with(&format!("{org_prefix}:{organization_id}:"))
                })
                .take(MAX_WORKFLOW_SWEEP)
                .map(|entry| entry.key().clone())
                .collect()
            }),
            _ => Vec::new(),
        };
        for key in keys {
            if source_records.len() >= MAX_WORKFLOW_SWEEP {
                break;
            }
            source_records.push(truncate_utf8(&key, kokonut_agent::MAX_ID_BYTES));
        }
    };

    collect("govcircle", &mut source_records);
    collect("govrole", &mut source_records);
    collect("govassign", &mut source_records);
    collect("govtension", &mut source_records);
    collect("govproposal", &mut source_records);
    source_records.truncate(MAX_WORKFLOW_SWEEP);
    let snapshot_digest = sha256_hex(source_records.join("\n").as_bytes());
    (source_records, snapshot_digest, 1)
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct AgentTaskCreateReceipt {
    organization_id: String,
    task_id: String,
    task_definition: String,
    originating_workflow: String,
    result: kokonut_agent::AgentTask,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct AgentTaskTransitionReceipt {
    organization_id: String,
    task_id: String,
    reason: String,
    action: String,
    result: kokonut_agent::AgentTask,
}

#[allow(clippy::too_many_arguments)]
fn append_agent_action(
    organization_id: &str,
    task_id: &str,
    actor: Principal,
    kind: kokonut_agent::AgentActionType,
    reason: Option<String>,
    input_digest: Option<String>,
    output_digest: Option<String>,
    occurred_at_ns: u64,
) -> ApiResult<()> {
    let prefix = agent_action_prefix(organization_id, task_id);
    let sequence = AGENT_ACTIONS.with(|actions| {
        let actions = actions.borrow();
        actions
            .range((RangeBound::Included(prefix.clone()), RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .count() as u64
    });
    let action_key = format!("{sequence:012}");
    let record = kokonut_agent::AgentAction {
        action_key,
        task_id: task_id.to_owned(),
        actor,
        kind,
        reason,
        input_digest,
        output_digest,
        occurred_at_ns,
    };
    let bytes = encode_record(&record)?;
    record_map_put(
        &AGENT_ACTIONS,
        agent_action_key(organization_id, task_id, sequence),
        bytes,
    );
    record_audit(
        actor,
        kind.as_str(),
        AuditSubject::agent_action(format!("{organization_id}/agent_task/{task_id}/{sequence}")),
        occurred_at_ns,
    )?;
    Ok(())
}

#[derive(CandidType, Deserialize, Debug, Eq, PartialEq)]
pub struct AgentTaskPage {
    pub entries: Vec<kokonut_agent::AgentTask>,
    pub next_after_task_id: Option<String>,
    pub scanned: u32,
}

#[derive(CandidType, Deserialize, Debug, Eq, PartialEq)]
pub struct AgentActionPage {
    pub entries: Vec<kokonut_agent::AgentAction>,
    pub next_after_action_key: Option<String>,
    pub scanned: u32,
}

#[update]
fn create_agent_task(
    organization_id: String,
    task_id: String,
    task_definition: String,
    originating_workflow: String,
    idempotency_key: String,
) -> ApiResult<kokonut_agent::AgentTask> {
    #[cfg(feature = "budget-instrumentation")]
    let __phase5_instr_before = phase5_instructions_before();
    #[cfg(feature = "budget-instrumentation")]
    let __phase5_stable_before = phase5_stable_pages_before();
    let caller = authenticated_update_caller(&idempotency_key)?;
    let _ = load_organization(&organization_id)?; // org scope check

    let task_id = kokonut_agent::checked_task_id(&task_id).map_err(agent_error)?;
    let task_definition =
        kokonut_agent::checked_task_definition(&task_definition).map_err(agent_error)?;
    let originating_workflow = checked_workflow_id(&originating_workflow, "originating_workflow")?;

    if !agent_capability_is_granted(
        &organization_id,
        caller,
        kokonut_agent::AgentCapability::GovernanceSnapshotRead,
    ) || !agent_capability_is_granted(
        &organization_id,
        caller,
        kokonut_agent::AgentCapability::GovernanceDraft,
    ) {
        return Err(CoreError::NotFound);
    }

    let receipt_key = receipt_key("agent_task_create", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: AgentTaskCreateReceipt = decode(&bytes.0)?;
        if receipt.organization_id != organization_id
            || receipt.task_id != task_id
            || receipt.task_definition != task_definition
            || receipt.originating_workflow != originating_workflow
        {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }

    let key = agent_task_key(&organization_id, &task_id);
    if record_map_contains(&AGENT_TASKS, &key) {
        return Err(CoreError::AlreadyExists);
    }

    let now = api::time();
    let (source_records, snapshot_digest, source_version) =
        build_agent_governance_snapshot(&organization_id);
    let input_digest = sha256_hex(
        format!(
            "{organization_id}/{task_id}/{task_definition}/{caller}/{snapshot_digest}/{originating_workflow}"
        )
        .as_bytes(),
    );

    let output_title = truncate_utf8(&format!("Draft for {task_id}"), kokonut_agent::MAX_ID_BYTES);
    let output_body = truncate_utf8(
        &format!(
            "Deterministic local draft\n\nTask definition:\n{task_definition}\n\nAuthorized bounded governance snapshot:\n{}\n\nSnapshot digest: {snapshot_digest}\nInput digest: {input_digest}\n\nNo external model or live external effect.",
            source_records.join("\n")
        ),
        kokonut_workflow::MAX_REASON_BYTES,
    );
    let output_digest = sha256_hex(format!("{output_title}\n{output_body}").as_bytes());
    let output = kokonut_agent::AgentDraftOutput {
        title: output_title,
        body: output_body,
    };
    let provenance = kokonut_agent::AgentProvenance {
        task_id: task_id.clone(),
        agent_identity: caller,
        originating_workflow: originating_workflow.clone(),
        source_records,
        source_version,
        snapshot_digest,
        created_at_ns: now,
    };
    let task = kokonut_agent::AgentTask {
        task_id: task_id.clone(),
        organization_id: organization_id.clone(),
        agent_identity: caller,
        task_definition: task_definition.clone(),
        originating_workflow: originating_workflow.clone(),
        status: kokonut_agent::AgentTaskStatus::Draft,
        input_digest,
        output_digest,
        output,
        provenance,
        created_at_ns: now,
        updated_at_ns: now,
        human_review: None,
    };
    let bytes = encode_record(&task)?;
    let receipt_bytes = encode_record(&AgentTaskCreateReceipt {
        organization_id: organization_id.clone(),
        task_id: task_id.clone(),
        task_definition,
        originating_workflow,
        result: task.clone(),
    })?;
    record_map_put(&AGENT_TASKS, key, bytes);
    insert_idempotency_receipt(receipt_key, receipt_bytes);

    let input_digest = task.input_digest.clone();
    let output_digest = task.output_digest.clone();
    append_agent_action(
        &organization_id,
        &task_id,
        caller,
        kokonut_agent::AgentActionType::TaskCreated,
        None,
        Some(input_digest.clone()),
        Some(output_digest.clone()),
        now,
    )?;
    append_agent_action(
        &organization_id,
        &task_id,
        caller,
        kokonut_agent::AgentActionType::DraftGenerated,
        None,
        Some(input_digest),
        Some(output_digest),
        now,
    )?;
    record_audit(
        caller,
        "agent_task_created",
        AuditSubject::agent_task(format!("{organization_id}/agent_task/{task_id}")),
        now,
    )?;
    #[cfg(feature = "budget-instrumentation")]
    phase5_budget("agent_task", __phase5_instr_before, __phase5_stable_before);
    Ok(task)
}

#[query]
fn get_agent_task(organization_id: String, task_id: String) -> ApiResult<kokonut_agent::AgentTask> {
    let caller = authenticated_caller()?;
    let key = agent_task_key(&organization_id, &task_id);
    let stored = record_map_get(&AGENT_TASKS, &key).ok_or(CoreError::NotFound)?;
    let task: kokonut_agent::AgentTask = decode(&stored.0)?;
    if task.agent_identity != caller {
        require_capability(caller, &organization_id, Capability::ReadGovernance)?;
    }
    Ok(task)
}

#[query]
fn list_agent_tasks(
    organization_id: String,
    after_task_id: Option<String>,
    limit: Option<u16>,
) -> ApiResult<AgentTaskPage> {
    let caller = authenticated_caller()?;
    require_capability(caller, &organization_id, Capability::ReadGovernance)?;
    let limit = resolve_page_limit(limit)?;
    let prefix = format!("agenttask:{organization_id}:");
    let start = match after_task_id.as_deref() {
        Some(after) => RangeBound::Excluded(agent_task_key(&organization_id, after)),
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = AGENT_TASKS.with(|tasks| {
        let tasks = tasks.borrow();
        tasks
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<kokonut_agent::AgentTask>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_task_id = if has_more {
        entries.last().map(|task| task.task_id.clone())
    } else {
        None
    };
    Ok(AgentTaskPage {
        entries,
        next_after_task_id,
        scanned,
    })
}

#[update]
fn submit_agent_task(
    organization_id: String,
    task_id: String,
    reason: String,
    idempotency_key: String,
) -> ApiResult<kokonut_agent::AgentTask> {
    let caller = authenticated_update_caller(&idempotency_key)?;
    let task_id = checked_workflow_id(&task_id, "task_id")?;
    let reason = kokonut_agent::checked_reason(&reason).map_err(agent_error)?;

    if !agent_capability_is_granted(
        &organization_id,
        caller,
        kokonut_agent::AgentCapability::GovernanceDraftSubmit,
    ) {
        return Err(CoreError::NotFound);
    }

    let receipt_key = receipt_key("agent_task_submit", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: AgentTaskTransitionReceipt = decode(&bytes.0)?;
        if receipt.organization_id != organization_id
            || receipt.task_id != task_id
            || receipt.reason != reason
            || receipt.action != "submit"
        {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }

    let key = agent_task_key(&organization_id, &task_id);
    let stored = record_map_get(&AGENT_TASKS, &key).ok_or(CoreError::NotFound)?;
    let mut task: kokonut_agent::AgentTask = decode(&stored.0)?;
    let now = api::time();
    kokonut_agent::submit_draft(&mut task, caller, now, &reason).map_err(agent_error)?;
    let result = task.clone();
    let bytes = encode_record(&task)?;
    record_map_put(&AGENT_TASKS, key, bytes);
    let receipt_bytes = encode_record(&AgentTaskTransitionReceipt {
        organization_id: organization_id.clone(),
        task_id: task_id.clone(),
        reason,
        action: "submit".to_owned(),
        result: result.clone(),
    })?;
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    append_agent_action(
        &organization_id,
        &task_id,
        caller,
        kokonut_agent::AgentActionType::Submitted,
        None,
        Some(task.input_digest.clone()),
        Some(task.output_digest.clone()),
        now,
    )?;
    Ok(result)
}

fn human_review_agent_task(
    organization_id: String,
    task_id: String,
    reason: String,
    idempotency_key: String,
    accepted: bool,
) -> ApiResult<kokonut_agent::AgentTask> {
    let caller = authenticated_update_caller(&idempotency_key)?;
    let task_id = checked_workflow_id(&task_id, "task_id")?;
    let reason = kokonut_agent::checked_reason(&reason).map_err(agent_error)?;
    require_capability(caller, &organization_id, Capability::ReviewGovernance)?;

    let action_name = if accepted { "accept" } else { "reject" };
    let receipt_action = if accepted {
        "agent_task_accept"
    } else {
        "agent_task_reject"
    };
    let receipt_key = receipt_key(receipt_action, caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: AgentTaskTransitionReceipt = decode(&bytes.0)?;
        if receipt.organization_id != organization_id
            || receipt.task_id != task_id
            || receipt.reason != reason
            || receipt.action != action_name
        {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }

    let key = agent_task_key(&organization_id, &task_id);
    let stored = record_map_get(&AGENT_TASKS, &key).ok_or(CoreError::NotFound)?;
    let mut task: kokonut_agent::AgentTask = decode(&stored.0)?;
    if caller == task.agent_identity {
        return Err(CoreError::InvalidInput(
            "an agent cannot accept or reject its own output".to_owned(),
        ));
    }
    let now = api::time();
    if accepted {
        kokonut_agent::human_accept(&mut task, caller, now, &reason).map_err(agent_error)?;
    } else {
        kokonut_agent::human_reject(&mut task, caller, now, &reason).map_err(agent_error)?;
    }
    let result = task.clone();
    let bytes = encode_record(&task)?;
    record_map_put(&AGENT_TASKS, key, bytes);
    let receipt_bytes = encode_record(&AgentTaskTransitionReceipt {
        organization_id: organization_id.clone(),
        task_id: task_id.clone(),
        reason,
        action: action_name.to_owned(),
        result: result.clone(),
    })?;
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    let action_reason = task
        .human_review
        .as_ref()
        .map(|review| review.reason.clone());
    append_agent_action(
        &organization_id,
        &task_id,
        caller,
        if accepted {
            kokonut_agent::AgentActionType::HumanAccepted
        } else {
            kokonut_agent::AgentActionType::HumanRejected
        },
        action_reason,
        Some(task.input_digest.clone()),
        Some(task.output_digest.clone()),
        now,
    )?;
    Ok(result)
}

#[update]
fn accept_agent_task(
    organization_id: String,
    task_id: String,
    reason: String,
    idempotency_key: String,
) -> ApiResult<kokonut_agent::AgentTask> {
    human_review_agent_task(organization_id, task_id, reason, idempotency_key, true)
}

#[update]
fn reject_agent_task(
    organization_id: String,
    task_id: String,
    reason: String,
    idempotency_key: String,
) -> ApiResult<kokonut_agent::AgentTask> {
    human_review_agent_task(organization_id, task_id, reason, idempotency_key, false)
}

#[query]
fn list_agent_actions(
    organization_id: String,
    task_id: String,
    after_action_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<AgentActionPage> {
    let caller = authenticated_caller()?;
    require_capability(caller, &organization_id, Capability::ReadGovernance)?;
    let limit = resolve_page_limit(limit)?;
    let prefix = agent_action_prefix(&organization_id, &task_id);
    let start = match after_action_key.as_deref() {
        Some(after) => RangeBound::Excluded(format!("{prefix}{after}")),
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = AGENT_ACTIONS.with(|actions| {
        let actions = actions.borrow();
        actions
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<kokonut_agent::AgentAction>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_action_key = if has_more {
        entries.last().map(|action| action.action_key.clone())
    } else {
        None
    };
    Ok(AgentActionPage {
        entries,
        next_after_action_key,
        scanned,
    })
}

/// Re-registers durable state after a module replacement and resumes migration.
///
/// Stable structures re-attach to their memory regions on their own; this hook
/// exists to advance the record-version migration and to make a failed sweep
/// visible instead of silent.
#[ic_cdk::post_upgrade]
fn post_upgrade() {
    if let Err(error) = sweep_audit_records() {
        log(format!(
            "storage migration did not complete in this upgrade: {error:?}; \
             the durable cursor was left at the last successful record"
        ));
    }
    // Phase 5 PR9: reconstruct timers + bounded missed-work sweep from
    // persisted schedules; timers only trigger; persisted state is
    // authoritative.
    recover_workflow_timers();
}

/// Canister global timer hook. Timers only trigger; persisted schedules +
/// outbox are authoritative. Each tick runs a bounded sweep + re-arms the
/// earliest persisted due time. Recoverable state makes a missed tick safe;
/// `post_upgrade` + schedule creation reconstruct it.
#[no_mangle]
pub extern "C" fn canister_global_timer() {
    process_due_workflow_schedules();
    rearm_workflow_timer();
}

/// Load an organization or report it absent.
///
/// Existence is not privileged: a caller who cannot see an organization and a caller
/// naming one that does not exist get the same `NotFound`, so the read cannot be used
/// to enumerate other tenants.
fn load_organization(organization_id: &str) -> ApiResult<StoredOrganization> {
    let bytes =
        record_map_get(&ORGANIZATIONS, &organization_id.to_owned()).ok_or(CoreError::NotFound)?;
    decode(&bytes.0)
}

fn load_membership(
    organization_id: &str,
    principal: Principal,
) -> ApiResult<Option<StoredMembership>> {
    let bytes = MEMBERSHIPS.with(|memberships| {
        memberships
            .borrow()
            .get(&membership_key(organization_id, principal))
    });
    bytes
        .as_ref()
        .map(|bytes| decode::<StoredMembership>(&bytes.0))
        .transpose()
}

/// Idempotency receipts are namespaced by the operation that wrote them.
///
/// Without the prefix the receipt space is shared across every create method: one key
/// replayed against a different method would decode that method's receipt as this one's
/// and either fail as `Malformed` or, worse, match a same-shaped record. `create_organization`
/// predates this and is left as it is — nothing else writes into its namespace today, so
/// there is no live collision to fix, but a new method must not add a second writer to a
/// namespace it does not own.
fn idempotency_receipt_bytes(key: &String) -> Option<StableBytes> {
    record_map_get(&IDEMPOTENCY_RECEIPTS, key)
}

fn insert_idempotency_receipt(key: String, bytes: Vec<u8>) {
    record_map_put(&IDEMPOTENCY_RECEIPTS, key, bytes);
}

fn receipt_key(operation: &str, principal: Principal, idempotency_key: &str) -> String {
    format!("{operation}:{}:{idempotency_key}", principal.to_text())
}

fn validate_idempotency_key(idempotency_key: &str) -> ApiResult<()> {
    if idempotency_key.len() < 8
        || idempotency_key.len() > MAX_IDEMPOTENCY_KEY_BYTES
        || !idempotency_key
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte))
    {
        return Err(CoreError::InvalidInput(
            "idempotency key must be 8–128 ASCII letters, digits, '-', '_' or '.'".to_owned(),
        ));
    }
    Ok(())
}

/// Append one audit event.
///
/// The counter bump and the insert are not individually atomic, and they do not need to
/// be: this runs inside a single update message with no `await`, so the message either
/// commits every write or traps before any of them. Splitting this into an `await`ed
/// helper is what would make the counter and the log diverge.
fn record_audit(
    actor: Principal,
    action: &str,
    subject: AuditSubject,
    occurred_at_ns: u64,
) -> ApiResult<()> {
    let sequence = AUDIT_COUNTER.with(|counter| *counter.borrow().get());
    let next = sequence.checked_add(1).ok_or(CoreError::StorageError)?;
    let event = kokonut_identity::AuditEvent {
        sequence,
        actor,
        action: action.to_owned(),
        subject,
        occurred_at_ns,
    };
    let bytes = encode_record(&event)?;
    AUDIT_COUNTER.with(|counter| counter.borrow_mut().set(next));
    AUDIT_EVENTS.with(|events| {
        events
            .borrow_mut()
            .insert(audit_key(sequence), StableBytes(bytes));
    });
    Ok(())
}

#[update]
fn create_my_location(input: LocationInput, idempotency_key: String) -> ApiResult<Location> {
    let caller = authenticated_update_caller(&idempotency_key)?;

    let organization_id = input.organization_id.clone();
    // NotFound, not Unauthorized: a caller outside the tenant learns nothing about
    // whether the organization exists.
    require_capability(caller, &organization_id, Capability::ManageRegistry)?;

    let request = NewLocation::validate(
        &input.name,
        &input.slug,
        &input.country,
        &input.region,
        input.sub_region.as_deref(),
        &input.timezone,
        input.latitude,
        input.longitude,
    )
    .map_err(|error| CoreError::InvalidInput(error.message()))?;

    let receipt_key = receipt_key("location", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: LocationCreatedReceipt = decode(&bytes.0)?;
        if receipt.request_slug != request.slug {
            return Err(CoreError::IdempotencyConflict);
        }
        let location = LOCATIONS.with(|locations| {
            locations
                .borrow()
                .get(&location_key(&organization_id, &receipt.location_id))
                .map(|bytes| decode::<Location>(&bytes.0))
        });
        return location.transpose()?.ok_or(CoreError::NotFound);
    }

    let slug_key = location_slug_key(&organization_id, &request.slug);
    if record_map_get(&LOCATION_SLUGS, &slug_key).is_some() {
        return Err(CoreError::AlreadyExists);
    }

    let current = LOCATION_COUNTER.with(|counter| *counter.borrow().get());
    let next = current.checked_add(1).ok_or(CoreError::StorageError)?;
    let id = format!("loc-{current:016x}");
    let now = api::time();
    let location = Location {
        id: id.clone(),
        organization_id: organization_id.clone(),
        name: request.name,
        slug: request.slug,
        country: request.country,
        region: request.region,
        sub_region: request.sub_region,
        timezone: request.timezone,
        latitude: request.latitude,
        longitude: request.longitude,
        created_at_ns: now,
    };
    let receipt = LocationCreatedReceipt {
        request_slug: location.slug.clone(),
        location_id: id.clone(),
    };
    let location_bytes = encode_record(&location)?;
    let receipt_bytes = encode_record(&receipt)?;
    let slug_id_bytes = encode_record(&id)?;

    LOCATION_COUNTER.with(|counter| counter.borrow_mut().set(next));
    record_map_put(
        &LOCATIONS,
        location_key(&organization_id, &id),
        location_bytes,
    );
    LOCATION_SLUGS.with(|slugs| {
        slugs
            .borrow_mut()
            .insert(slug_key, StableBytes(slug_id_bytes));
    });
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(caller, "location_created", AuditSubject::location(id), now)?;
    Ok(location)
}

#[update]
fn get_my_location(organization_id: String, location_id: String) -> ApiResult<Location> {
    let caller = authenticated_caller()?;
    require_capability(caller, &organization_id, Capability::ReadRegistry)?;
    // Scoped by organization, so a location id belonging to another tenant is absent
    // from this key space rather than being fetched and then rejected.
    let bytes = LOCATIONS
        .with(|locations| {
            locations
                .borrow()
                .get(&location_key(&organization_id, &location_id))
        })
        .ok_or(CoreError::NotFound)?;
    decode(&bytes.0)
}

#[update]
fn create_my_farm(input: FarmInput, idempotency_key: String) -> ApiResult<Farm> {
    let caller = authenticated_update_caller(&idempotency_key)?;

    let organization_id = input.organization_id.clone();
    let location_id = input.location_id.clone();
    require_capability(caller, &organization_id, Capability::ManageRegistry)?;

    let request = NewFarm::validate(&input.name, &input.slug)
        .map_err(|error| CoreError::InvalidInput(error.message()))?;

    // A farm's parent must exist in *this* organization. A location id from another
    // tenant is absent from this key space, so a farm cannot be hung off a foreign
    // location even though the farm's own organization check would pass.
    if LOCATIONS
        .with(|locations| {
            locations
                .borrow()
                .get(&location_key(&organization_id, &location_id))
        })
        .is_none()
    {
        return Err(CoreError::NotFound);
    }

    let receipt_key = receipt_key("farm", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: FarmCreatedReceipt = decode(&bytes.0)?;
        if receipt.request_slug != request.slug {
            return Err(CoreError::IdempotencyConflict);
        }
        let farm = FARMS.with(|farms| {
            farms
                .borrow()
                .get(&farm_key(&organization_id, &receipt.farm_id))
                .map(|bytes| decode::<Farm>(&bytes.0))
        });
        return farm.transpose()?.ok_or(CoreError::NotFound);
    }

    let slug_key = farm_slug_key(&organization_id, &location_id, &request.slug);
    if record_map_get(&FARM_SLUGS, &slug_key).is_some() {
        return Err(CoreError::AlreadyExists);
    }

    let current = FARM_COUNTER.with(|counter| *counter.borrow().get());
    let next = current.checked_add(1).ok_or(CoreError::StorageError)?;
    let id = format!("farm-{current:016x}");
    let now = api::time();
    let farm = Farm {
        id: id.clone(),
        organization_id: organization_id.clone(),
        location_id: location_id.clone(),
        name: request.name,
        slug: request.slug,
        created_at_ns: now,
    };
    let receipt = FarmCreatedReceipt {
        request_slug: farm.slug.clone(),
        farm_id: id.clone(),
    };
    let farm_bytes = encode_record(&farm)?;
    let receipt_bytes = encode_record(&receipt)?;
    let slug_id_bytes = encode_record(&id)?;

    FARM_COUNTER.with(|counter| counter.borrow_mut().set(next));
    FARMS.with(|farms| {
        farms
            .borrow_mut()
            .insert(farm_key(&organization_id, &id), StableBytes(farm_bytes));
    });
    FARM_SLUGS.with(|slugs| {
        slugs
            .borrow_mut()
            .insert(slug_key, StableBytes(slug_id_bytes));
    });
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(caller, "farm_created", AuditSubject::farm(id), now)?;
    Ok(farm)
}

/// Creates a location and its first farm in one update message.
///
/// The Gateway flow this replaces promised one transaction. Two separate
/// canister updates would not: a farm failure after a successful location
/// update would leave half a setup behind. Every fallible validation,
/// counter check and serialization happens before the first write, so an error
/// returns with no state changed.
#[update]
fn create_my_location_with_farm(
    input: LocationFarmSetupInput,
    idempotency_key: String,
) -> ApiResult<LocationFarmSetup> {
    let caller = authenticated_update_caller(&idempotency_key)?;

    let organization_id = input.location.organization_id.clone();
    require_capability(caller, &organization_id, Capability::ManageRegistry)?;

    let location_request = NewLocation::validate(
        &input.location.name,
        &input.location.slug,
        &input.location.country,
        &input.location.region,
        input.location.sub_region.as_deref(),
        &input.location.timezone,
        input.location.latitude,
        input.location.longitude,
    )
    .map_err(|error| CoreError::InvalidInput(error.message()))?;
    let farm_request = NewFarm::validate(&input.farm.name, &input.farm.slug)
        .map_err(|error| CoreError::InvalidInput(error.message()))?;

    let receipt_key = receipt_key("location_farm_setup", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: LocationFarmSetupReceipt = decode(&bytes.0)?;
        if receipt.organization_id != organization_id
            || receipt.location_slug != location_request.slug
            || receipt.farm_slug != farm_request.slug
        {
            return Err(CoreError::IdempotencyConflict);
        }
        let location = LOCATIONS
            .with(|locations| {
                locations
                    .borrow()
                    .get(&location_key(&organization_id, &receipt.location_id))
                    .map(|bytes| decode::<Location>(&bytes.0))
            })
            .transpose()?
            .ok_or(CoreError::NotFound)?;
        let farm = FARMS
            .with(|farms| {
                farms
                    .borrow()
                    .get(&farm_key(&organization_id, &receipt.farm_id))
                    .map(|bytes| decode::<Farm>(&bytes.0))
            })
            .transpose()?
            .ok_or(CoreError::NotFound)?;
        return Ok(LocationFarmSetup { location, farm });
    }

    let location_slug_key = location_slug_key(&organization_id, &location_request.slug);
    if record_map_get(&LOCATION_SLUGS, &location_slug_key).is_some() {
        return Err(CoreError::AlreadyExists);
    }

    let location_counter = LOCATION_COUNTER.with(|counter| *counter.borrow().get());
    let next_location_counter = location_counter
        .checked_add(1)
        .ok_or(CoreError::StorageError)?;
    let farm_counter = FARM_COUNTER.with(|counter| *counter.borrow().get());
    let next_farm_counter = farm_counter.checked_add(1).ok_or(CoreError::StorageError)?;
    let audit_sequence = AUDIT_COUNTER.with(|counter| *counter.borrow().get());
    let next_audit_sequence = audit_sequence
        .checked_add(2)
        .ok_or(CoreError::StorageError)?;

    let location_id = format!("loc-{location_counter:016x}");
    let farm_id = format!("farm-{farm_counter:016x}");
    let now = api::time();
    let location = Location {
        id: location_id.clone(),
        organization_id: organization_id.clone(),
        name: location_request.name,
        slug: location_request.slug,
        country: location_request.country,
        region: location_request.region,
        sub_region: location_request.sub_region,
        timezone: location_request.timezone,
        latitude: location_request.latitude,
        longitude: location_request.longitude,
        created_at_ns: now,
    };
    let farm = Farm {
        id: farm_id.clone(),
        organization_id: organization_id.clone(),
        location_id: location_id.clone(),
        name: farm_request.name,
        slug: farm_request.slug,
        created_at_ns: now,
    };
    let receipt = LocationFarmSetupReceipt {
        organization_id: organization_id.clone(),
        location_slug: location.slug.clone(),
        farm_slug: farm.slug.clone(),
        location_id: location_id.clone(),
        farm_id: farm_id.clone(),
    };
    let farm_slug_key = farm_slug_key(&organization_id, &location_id, &farm.slug);
    // The location id is new, so this key cannot exist yet. The check is kept
    // because a future id-allocation change must not silently overwrite a farm.
    if record_map_get(&FARM_SLUGS, &farm_slug_key).is_some() {
        return Err(CoreError::AlreadyExists);
    }

    let location_bytes = encode_record(&location)?;
    let farm_bytes = encode_record(&farm)?;
    let receipt_bytes = encode_record(&receipt)?;
    let location_slug_id_bytes = encode_record(&location_id)?;
    let farm_slug_id_bytes = encode_record(&farm_id)?;
    let location_audit = kokonut_identity::AuditEvent {
        sequence: audit_sequence,
        actor: caller,
        action: "location_created".to_owned(),
        subject: AuditSubject::location(location_id.clone()),
        occurred_at_ns: now,
    };
    let farm_audit = kokonut_identity::AuditEvent {
        sequence: audit_sequence + 1,
        actor: caller,
        action: "farm_created".to_owned(),
        subject: AuditSubject::farm(farm_id.clone()),
        occurred_at_ns: now,
    };
    let location_audit_bytes = encode_record(&location_audit)?;
    let farm_audit_bytes = encode_record(&farm_audit)?;

    // Every fallible operation is complete. The rest is the atomic write set.
    LOCATION_COUNTER.with(|counter| counter.borrow_mut().set(next_location_counter));
    FARM_COUNTER.with(|counter| counter.borrow_mut().set(next_farm_counter));
    AUDIT_COUNTER.with(|counter| counter.borrow_mut().set(next_audit_sequence));
    record_map_put(
        &LOCATIONS,
        location_key(&organization_id, &location_id),
        location_bytes,
    );
    record_map_put(&FARMS, farm_key(&organization_id, &farm_id), farm_bytes);
    LOCATION_SLUGS.with(|slugs| {
        slugs
            .borrow_mut()
            .insert(location_slug_key, StableBytes(location_slug_id_bytes));
    });
    FARM_SLUGS.with(|slugs| {
        slugs
            .borrow_mut()
            .insert(farm_slug_key, StableBytes(farm_slug_id_bytes));
    });
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    AUDIT_EVENTS.with(|events| {
        let mut events = events.borrow_mut();
        events.insert(
            audit_key(location_audit.sequence),
            StableBytes(location_audit_bytes),
        );
        events.insert(
            audit_key(farm_audit.sequence),
            StableBytes(farm_audit_bytes),
        );
    });

    Ok(LocationFarmSetup { location, farm })
}

#[update]
fn get_my_farm(organization_id: String, farm_id: String) -> ApiResult<Farm> {
    let caller = authenticated_caller()?;
    require_capability(caller, &organization_id, Capability::ReadRegistry)?;
    let bytes =
        record_map_get(&FARMS, &farm_key(&organization_id, &farm_id)).ok_or(CoreError::NotFound)?;
    decode(&bytes.0)
}

/// Fetch up to `limit` organization records ordered after `after`.
///
/// Organization ids are zero-padded counter values, so byte order is creation
/// order and an exclusive key cursor stays valid as new organizations append.
fn fetch_organization_batch(after: Option<&str>, limit: usize) -> Vec<(String, Vec<u8>)> {
    ORGANIZATIONS.with(|organizations| {
        let organizations = organizations.borrow();
        let page: Vec<(String, StableBytes)> = match after {
            Some(after) => organizations
                .range((
                    RangeBound::Excluded(after.to_owned()),
                    RangeBound::Unbounded,
                ))
                .take(limit)
                .map(|entry| (entry.key().clone(), entry.value().clone()))
                .collect(),
            None => organizations
                .iter()
                .take(limit)
                .map(|entry| (entry.key().clone(), entry.value().clone()))
                .collect(),
        };
        page.into_iter()
            .map(|(key, bytes)| (key, bytes.0))
            .collect()
    })
}

/// Walks the shared organization map and returns only what `caller` may read.
///
/// A page can examine records belonging to other tenants, so the walk has its
/// own budget and reports where it stopped. The cursor advances by the last
/// record *examined*, not the last one returned, so a caller whose visible
/// organizations are sparse cannot stall on an empty page.
fn scan_organizations(
    caller: Principal,
    after: Option<String>,
    limit: usize,
) -> ApiResult<OrganizationPage> {
    let mut entries: Vec<Organization> = Vec::new();
    let mut cursor = after;
    let mut scanned: usize = 0;
    let mut reached_end = false;
    let mut more_pending = false;

    while scanned < ORGANIZATION_SCAN_BUDGET && entries.len() < limit {
        let request = ORGANIZATION_SCAN_BUDGET - scanned;
        let batch = fetch_organization_batch(cursor.as_deref(), request);
        if batch.is_empty() {
            reached_end = true;
            break;
        }

        let batch_len = batch.len();
        let mut consumed = 0usize;
        for (organization_id, bytes) in batch {
            if entries.len() >= limit || scanned >= ORGANIZATION_SCAN_BUDGET {
                break;
            }
            consumed += 1;
            scanned += 1;
            cursor = Some(organization_id.clone());
            let organization: StoredOrganization = decode(&bytes)?;
            let membership = load_membership(&organization_id, caller)?;
            if may_read_organization(caller, &organization, membership.as_ref()) {
                entries.push(to_organization(organization));
            }
        }

        if consumed < batch_len {
            more_pending = true;
        }
        if batch_len < request {
            reached_end = true;
            break;
        }
        if more_pending {
            break;
        }
    }

    let next_after_organization_id = if reached_end && !more_pending {
        None
    } else {
        cursor
    };
    Ok(OrganizationPage {
        entries,
        next_after_organization_id,
        scanned: scanned as u32,
    })
}

/// Lists the organizations the caller owns or belongs to.
///
/// This is an update call because the result is private to the caller's
/// memberships (ADR-ICP-009). A caller with no organization gets a successful
/// empty page; the method never takes a principal from the caller.
#[update]
fn list_my_organizations(
    after_organization_id: Option<String>,
    limit: Option<u16>,
) -> ApiResult<OrganizationPage> {
    let caller = authenticated_caller()?;
    let limit = resolve_page_limit(limit)?;
    scan_organizations(caller, after_organization_id, limit)
}

/// Reads one page of an organization's locations.
///
/// The key range is the organization's own prefix, so a foreign location id is
/// absent from the scanned space rather than fetched and then rejected.
fn location_page(
    organization_id: &str,
    after_location_id: Option<&str>,
    limit: usize,
) -> ApiResult<LocationPage> {
    let prefix = format!("{organization_id}/");
    let start = match after_location_id {
        Some(location_id) => RangeBound::Excluded(location_key(organization_id, location_id)),
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = LOCATIONS.with(|locations| {
        locations
            .borrow()
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<Location>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_location_id = if has_more {
        entries.last().map(|location| location.id.clone())
    } else {
        None
    };
    Ok(LocationPage {
        entries,
        next_after_location_id,
        scanned,
    })
}

/// Lists the locations in one organization the caller may read.
///
/// A missing organization and one the caller may not read both return
/// `NotFound`, so the list cannot be used to enumerate another tenant.
#[update]
fn list_my_locations(
    organization_id: String,
    after_location_id: Option<String>,
    limit: Option<u16>,
) -> ApiResult<LocationPage> {
    let caller = authenticated_caller()?;
    let limit = resolve_page_limit(limit)?;
    require_capability(caller, &organization_id, Capability::ReadRegistry)?;
    location_page(&organization_id, after_location_id.as_deref(), limit)
}

/// Reads one page of an organization's farms.
///
/// Farm keys share the organization prefix, so the same tenant-scoped range
/// rule as locations applies.
fn farm_page(
    organization_id: &str,
    after_farm_id: Option<&str>,
    limit: usize,
) -> ApiResult<FarmPage> {
    let prefix = format!("{organization_id}/");
    let start = match after_farm_id {
        Some(farm_id) => RangeBound::Excluded(farm_key(organization_id, farm_id)),
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = FARMS.with(|farms| {
        farms
            .borrow()
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<Farm>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_farm_id = if has_more {
        entries.last().map(|farm| farm.id.clone())
    } else {
        None
    };
    Ok(FarmPage {
        entries,
        next_after_farm_id,
        scanned,
    })
}

/// Lists the farms in one organization the caller may read.
///
/// A missing organization and one the caller may not read both return
/// `NotFound`, matching the location list and the single-record reads.
#[update]
fn list_my_farms(
    organization_id: String,
    after_farm_id: Option<String>,
    limit: Option<u16>,
) -> ApiResult<FarmPage> {
    let caller = authenticated_caller()?;
    let limit = resolve_page_limit(limit)?;
    require_capability(caller, &organization_id, Capability::ReadRegistry)?;
    farm_page(&organization_id, after_farm_id.as_deref(), limit)
}

/// Grant a non-owner membership in an organization to another principal.
///
/// This is the only operation in this canister where a caller names a subject other
/// than itself, which is why it has its own capability (`ManageMembers`) and its own
/// denial pair in the acceptance suite.
#[update]
fn add_member(
    organization_id: String,
    principal: Principal,
    role: MembershipRole,
    idempotency_key: String,
) -> ApiResult<Membership> {
    let caller = authenticated_update_caller(&idempotency_key)?;

    if principal == Principal::anonymous() {
        return Err(CoreError::InvalidInput(
            "a membership cannot be granted to an anonymous principal".to_owned(),
        ));
    }

    // Ownership is not a grant. `organization.owner` is the single field that makes an
    // owner, and there is no transfer flow; granting `Owner` here would create a second
    // record that disagrees with it, and the disagreement would resolve in favour of the
    // grant. Refused with the reason, not silently downgraded — a caller that asked for
    // ownership and received membership would believe it had been given more.
    if role == MembershipRole::Owner {
        return Err(CoreError::InvalidInput(
            "the owner role is not grantable: ownership transfer is a separate reviewed flow"
                .to_owned(),
        ));
    }

    // NotFound, as everywhere else: a caller outside the tenant learns nothing about
    // whether the organization exists.
    require_capability(caller, &organization_id, Capability::ManageMembers)?;

    let receipt_key = receipt_key("member", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: MembershipGrantedReceipt = decode(&bytes.0)?;
        // All three parts are compared: a replay that changes the target or the role is a
        // different grant, and returning the first membership would discard the role the
        // caller asked for while reporting success.
        if receipt.organization_id != organization_id
            || receipt.principal_id != principal
            || receipt.role != role
        {
            return Err(CoreError::IdempotencyConflict);
        }
        let existing = load_membership(&organization_id, principal)?.ok_or(CoreError::NotFound)?;
        return Ok(to_membership(existing));
    }

    if load_membership(&organization_id, principal)?.is_some() {
        return Err(CoreError::AlreadyExists);
    }

    let now = api::time();
    let granted = StoredMembership {
        organization_id: organization_id.clone(),
        principal,
        role,
        created_at_ns: now,
    };
    let receipt = MembershipGrantedReceipt {
        organization_id: organization_id.clone(),
        principal_id: principal,
        role,
    };
    let membership_bytes = encode_record(&granted)?;
    let receipt_bytes = encode_record(&receipt)?;

    record_map_put(
        &MEMBERSHIPS,
        membership_key(&organization_id, principal),
        membership_bytes,
    );
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "member_added",
        AuditSubject::membership(format!("{organization_id}/{}", principal.to_text())),
        now,
    )?;
    Ok(to_membership(granted))
}

/// Reads one page of an organization's members.
///
/// The key range is the organization's own `{organization_id}:` prefix, so a
/// membership in another tenant is absent from the scanned space rather than
/// fetched and then rejected. Only a caller that may manage members can read
/// the directory: membership is organization-private, and a member's own
/// record is already available through `get_my_membership`.
#[update]
fn list_organization_members(
    organization_id: String,
    after_principal: Option<Principal>,
    limit: Option<u16>,
) -> ApiResult<MembershipPage> {
    let caller = authenticated_caller()?;
    let limit = resolve_page_limit(limit)?;
    require_capability(caller, &organization_id, Capability::ManageMembers)?;

    let prefix = format!("{organization_id}:");
    let start = match after_principal {
        Some(principal) => RangeBound::Excluded(membership_key(&organization_id, principal)),
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = MEMBERSHIPS.with(|memberships| {
        memberships
            .borrow()
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<StoredMembership>(&bytes.0).map(to_membership))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_principal = if has_more {
        entries.last().map(|membership| membership.principal_id)
    } else {
        None
    };
    Ok(MembershipPage {
        entries,
        next_after_principal,
        scanned,
    })
}

/// Revokes a non-owner membership in one organization.
///
/// The owner is `organization.owner`, not a row this method can remove: a
/// revoked owner would keep every capability through the organization record
/// while the UI claimed otherwise. Ownership transfer is a separate reviewed
/// flow, so the request is refused with that reason.
///
/// Revocation is idempotent. The receipt stores the removed membership, so a
/// replay returns the same record after the membership itself is gone; a
/// different target under the same key is a conflict.
#[update]
fn revoke_membership(
    organization_id: String,
    principal: Principal,
    idempotency_key: String,
) -> ApiResult<Membership> {
    let caller = authenticated_update_caller(&idempotency_key)?;

    let organization = load_organization(&organization_id)?;
    let caller_membership = load_membership(&organization_id, caller)?;
    if !may_manage_members(caller, &organization, caller_membership.as_ref()) {
        return Err(CoreError::NotFound);
    }
    if principal == Principal::anonymous() {
        return Err(CoreError::InvalidInput(
            "an anonymous principal cannot hold a membership".to_owned(),
        ));
    }
    if principal == organization.owner {
        return Err(CoreError::InvalidInput(
            "the recorded owner cannot be revoked: ownership transfer is a separate reviewed flow"
                .to_owned(),
        ));
    }

    let receipt_key = receipt_key("revoke_member", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: MembershipRevokedReceipt = decode(&bytes.0)?;
        if receipt.organization_id != organization_id || receipt.principal_id != principal {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(Membership {
            organization_id: receipt.organization_id,
            principal_id: receipt.principal_id,
            role: receipt.role,
            created_at_ns: receipt.created_at_ns,
        });
    }

    let target = load_membership(&organization_id, principal)?.ok_or(CoreError::NotFound)?;
    let receipt = MembershipRevokedReceipt {
        organization_id: organization_id.clone(),
        principal_id: principal,
        role: target.role,
        created_at_ns: target.created_at_ns,
    };
    let receipt_bytes = encode_record(&receipt)?;
    let now = api::time();
    let sequence = AUDIT_COUNTER.with(|counter| *counter.borrow().get());
    let next_sequence = sequence.checked_add(1).ok_or(CoreError::StorageError)?;
    let audit = kokonut_identity::AuditEvent {
        sequence,
        actor: caller,
        action: "member_revoked".to_owned(),
        subject: AuditSubject::membership(format!("{organization_id}/{}", principal.to_text())),
        occurred_at_ns: now,
    };
    let audit_bytes = encode_record(&audit)?;

    // Every fallible operation is complete. The rest is the atomic write set.
    MEMBERSHIPS.with(|memberships| {
        memberships
            .borrow_mut()
            .remove(&membership_key(&organization_id, principal));
    });
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    AUDIT_COUNTER.with(|counter| counter.borrow_mut().set(next_sequence));
    AUDIT_EVENTS.with(|events| {
        events
            .borrow_mut()
            .insert(audit_key(sequence), StableBytes(audit_bytes));
    });

    Ok(to_membership(target))
}

/// Decode an observation and verify its evidence digest before returning it.
/// A record whose evidence fields have been altered is rejected rather than
/// presented as the observation that was originally submitted.
fn decode_observation(bytes: &[u8]) -> ApiResult<Observation> {
    let observation: Observation = decode(bytes)?;
    let expected = observation_digest(
        &observation.organization_id,
        &observation.location_id,
        &observation.farm_id,
        &observation.source,
        observation.captured_at_ns,
        observation.public_consent,
        observation.public_summary.as_deref(),
    );
    if observation.evidence_digest != expected {
        return Err(CoreError::InvalidInput(
            "evidence digest mismatch".to_owned(),
        ));
    }
    Ok(observation)
}

fn load_observation(organization_id: &str, observation_id: &str) -> ApiResult<Observation> {
    let bytes = OBSERVATIONS
        .with(|observations| {
            observations
                .borrow()
                .get(&observation_key(organization_id, observation_id))
        })
        .ok_or(CoreError::NotFound)?;
    decode_observation(&bytes.0)
}

fn validate_observation_scope(
    caller: Principal,
    organization_id: &str,
    location_id: &str,
    farm_id: &str,
) -> ApiResult<()> {
    require_capability(caller, organization_id, Capability::ManageRegistry)?;
    if LOCATIONS
        .with(|locations| {
            locations
                .borrow()
                .get(&location_key(organization_id, location_id))
        })
        .is_none()
    {
        return Err(CoreError::NotFound);
    }
    let farm_bytes =
        record_map_get(&FARMS, &farm_key(organization_id, farm_id)).ok_or(CoreError::NotFound)?;
    let farm: Farm = decode(&farm_bytes.0)?;
    if farm.location_id != location_id {
        return Err(CoreError::InvalidInput(
            "farm does not belong to the selected location".to_owned(),
        ));
    }
    Ok(())
}

fn validate_payload_id(payload_id: &str) -> ApiResult<()> {
    if payload_id.len() < 8
        || payload_id.len() > MAX_IDEMPOTENCY_KEY_BYTES
        || !payload_id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte))
    {
        return Err(CoreError::InvalidInput(
            "payload id must be 8–128 ASCII letters, digits, '-', '_' or '.'".to_owned(),
        ));
    }
    Ok(())
}

fn validate_sha256_hex(value: &str, field: &str) -> ApiResult<()> {
    if value.len() != 64 || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(CoreError::InvalidInput(format!(
            "{field} must be a 32-byte SHA-256 hex digest"
        )));
    }
    Ok(())
}

fn validate_ciphertext(ciphertext: &[u8]) -> ApiResult<()> {
    if ciphertext.len() < 36 || ciphertext.len() > MAX_ENCRYPTED_CIPHERTEXT_BYTES {
        return Err(CoreError::InvalidInput(format!(
            "encrypted payload must be between 36 and {MAX_ENCRYPTED_CIPHERTEXT_BYTES} bytes"
        )));
    }
    Ok(())
}

fn validate_transport_public_key(transport_public_key: &[u8]) -> ApiResult<()> {
    if transport_public_key.len() != 48 {
        return Err(CoreError::InvalidInput(
            "transport public key must be a 48-byte BLS12-381 G1 point".to_owned(),
        ));
    }
    Ok(())
}

fn encrypted_source_marker(ciphertext_digest: &str) -> String {
    format!("enc:v1:{ciphertext_digest}")
}

fn validate_plaintext_source(source: &str) -> ApiResult<()> {
    if source.starts_with("enc:v1:") {
        return Err(CoreError::InvalidInput(
            "encrypted observations must use the encrypted payload methods".to_owned(),
        ));
    }
    Ok(())
}

fn observation_payload_index_key(organization_id: &str, payload_id: &str) -> String {
    format!("{organization_id}/{payload_id}")
}

fn load_encrypted_payload(
    organization_id: &str,
    observation_id: &str,
) -> ApiResult<EncryptedObservationPayload> {
    let bytes = OBSERVATION_PAYLOADS
        .with(|payloads| {
            payloads
                .borrow()
                .get(&observation_key(organization_id, observation_id))
        })
        .ok_or(CoreError::NotFound)?;
    let payload: EncryptedObservationPayload = decode(&bytes.0)?;
    if sha256_hex(&payload.ciphertext) != payload.ciphertext_digest {
        return Err(CoreError::InvalidInput(
            "encrypted payload digest mismatch".to_owned(),
        ));
    }
    Ok(payload)
}

/// Creates a draft whose evidence digest is derived by the canister. The
/// receipt stores that digest, so replaying a key with any changed evidence
/// field is a conflict rather than a silent return of the first request.
#[update]
fn create_observation(input: ObservationInput, idempotency_key: String) -> ApiResult<Observation> {
    let caller = authenticated_update_caller(&idempotency_key)?;

    let organization_id = input.organization_id.clone();
    require_capability(caller, &organization_id, Capability::ManageRegistry)?;

    let request = NewObservation::validate(
        &input.source,
        input.captured_at_ns,
        input.public_consent,
        input.public_summary.as_deref(),
    )
    .map_err(|error| CoreError::InvalidInput(error.message()))?;
    validate_plaintext_source(&request.source)?;

    if LOCATIONS
        .with(|locations| {
            locations
                .borrow()
                .get(&location_key(&organization_id, &input.location_id))
        })
        .is_none()
    {
        return Err(CoreError::NotFound);
    }
    let farm_bytes = FARMS
        .with(|farms| {
            farms
                .borrow()
                .get(&farm_key(&organization_id, &input.farm_id))
        })
        .ok_or(CoreError::NotFound)?;
    let farm: Farm = decode(&farm_bytes.0)?;
    if farm.location_id != input.location_id {
        return Err(CoreError::InvalidInput(
            "farm does not belong to the selected location".to_owned(),
        ));
    }

    let request_digest = observation_digest(
        &organization_id,
        &input.location_id,
        &input.farm_id,
        &request.source,
        request.captured_at_ns,
        request.public_consent,
        request.public_summary.as_deref(),
    );
    let receipt_key = receipt_key("observation", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: ObservationCreatedReceipt = decode(&bytes.0)?;
        if receipt.request_digest != request_digest {
            return Err(CoreError::IdempotencyConflict);
        }
        return load_observation(&organization_id, &receipt.observation_id);
    }

    let current = OBSERVATION_COUNTER.with(|counter| *counter.borrow().get());
    let next = current.checked_add(1).ok_or(CoreError::StorageError)?;
    let id = format!("obs-{current:016x}");
    let now = api::time();
    let observation = Observation {
        id: id.clone(),
        organization_id: organization_id.clone(),
        location_id: input.location_id.clone(),
        farm_id: input.farm_id.clone(),
        source: request.source,
        captured_at_ns: request.captured_at_ns,
        created_by: caller,
        created_at_ns: now,
        submitted_by: None,
        submitted_at_ns: None,
        reviewed_by: None,
        reviewed_at_ns: None,
        review_reason: None,
        status: ObservationStatus::Draft,
        evidence_digest: request_digest.clone(),
        public_consent: request.public_consent,
        public_summary: request.public_summary,
    };
    let receipt = ObservationCreatedReceipt {
        request_digest,
        observation_id: id.clone(),
    };
    let sequence = AUDIT_COUNTER.with(|counter| *counter.borrow().get());
    let next_sequence = sequence.checked_add(1).ok_or(CoreError::StorageError)?;
    let audit = kokonut_identity::AuditEvent {
        sequence,
        actor: caller,
        action: "observation_created".to_owned(),
        subject: AuditSubject::observation(format!("{organization_id}/{id}")),
        occurred_at_ns: now,
    };

    // Every fallible operation is complete before the atomic write set begins.
    let observation_bytes = encode_record(&observation)?;
    let receipt_bytes = encode_record(&receipt)?;
    let audit_bytes = encode_record(&audit)?;
    OBSERVATION_COUNTER.with(|counter| counter.borrow_mut().set(next));
    record_map_put(
        &OBSERVATIONS,
        observation_key(&organization_id, &id),
        observation_bytes,
    );
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    AUDIT_COUNTER.with(|counter| counter.borrow_mut().set(next_sequence));
    AUDIT_EVENTS.with(|events| {
        events
            .borrow_mut()
            .insert(audit_key(sequence), StableBytes(audit_bytes));
    });
    Ok(observation)
}

/// Creates an observation whose private source is already encrypted in the
/// browser. The canister never receives the plaintext or the raw payload key.
/// The observable `source` is a versioned ciphertext-digest marker, so the
/// existing evidence digest binds the ciphertext without exposing a secret.
#[update]
fn create_encrypted_observation(
    input: EncryptedObservationInput,
    idempotency_key: String,
) -> ApiResult<Observation> {
    let caller = authenticated_update_caller(&idempotency_key)?;
    validate_payload_id(&input.payload_id)?;
    validate_sha256_hex(&input.plaintext_digest, "plaintext_digest")?;
    validate_ciphertext(&input.ciphertext)?;
    let metadata = NewObservation::validate(
        "encrypted",
        input.captured_at_ns,
        input.public_consent,
        input.public_summary.as_deref(),
    )
    .map_err(|error| CoreError::InvalidInput(error.message()))?;
    validate_observation_scope(
        caller,
        &input.organization_id,
        &input.location_id,
        &input.farm_id,
    )?;

    let ciphertext_digest = sha256_hex(&input.ciphertext);
    let source = encrypted_source_marker(&ciphertext_digest);
    let evidence_digest = observation_digest(
        &input.organization_id,
        &input.location_id,
        &input.farm_id,
        &source,
        metadata.captured_at_ns,
        metadata.public_consent,
        metadata.public_summary.as_deref(),
    );
    let receipt_token = encrypted_observation_request_digest(
        &evidence_digest,
        &input.payload_id,
        &input.plaintext_digest,
    );

    let receipt_key = receipt_key("observation", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: ObservationCreatedReceipt = decode(&bytes.0)?;
        if receipt.request_digest != receipt_token {
            return Err(CoreError::IdempotencyConflict);
        }
        return load_observation(&input.organization_id, &receipt.observation_id);
    }

    let payload_index_key =
        observation_payload_index_key(&input.organization_id, &input.payload_id);
    if record_map_get(&OBSERVATION_PAYLOAD_IDS, &payload_index_key).is_some() {
        return Err(CoreError::AlreadyExists);
    }

    let current = OBSERVATION_COUNTER.with(|counter| *counter.borrow().get());
    let next = current.checked_add(1).ok_or(CoreError::StorageError)?;
    let id = format!("obs-{current:016x}");
    let now = api::time();
    let observation = Observation {
        id: id.clone(),
        organization_id: input.organization_id.clone(),
        location_id: input.location_id.clone(),
        farm_id: input.farm_id.clone(),
        source,
        captured_at_ns: metadata.captured_at_ns,
        created_by: caller,
        created_at_ns: now,
        submitted_by: None,
        submitted_at_ns: None,
        reviewed_by: None,
        reviewed_at_ns: None,
        review_reason: None,
        status: ObservationStatus::Draft,
        evidence_digest: evidence_digest.clone(),
        public_consent: metadata.public_consent,
        public_summary: metadata.public_summary,
    };
    let payload = EncryptedObservationPayload {
        payload_id: input.payload_id.clone(),
        algorithm: ENCRYPTED_OBSERVATION_ALGORITHM.to_owned(),
        ciphertext: input.ciphertext,
        plaintext_digest: input.plaintext_digest,
        ciphertext_digest,
    };
    let receipt = ObservationCreatedReceipt {
        request_digest: receipt_token,
        observation_id: id.clone(),
    };
    let sequence = AUDIT_COUNTER.with(|counter| *counter.borrow().get());
    let next_sequence = sequence.checked_add(1).ok_or(CoreError::StorageError)?;
    let audit = kokonut_identity::AuditEvent {
        sequence,
        actor: caller,
        action: "observation_created".to_owned(),
        subject: AuditSubject::observation(format!("{}/{id}", input.organization_id)),
        occurred_at_ns: now,
    };

    let observation_bytes = encode_record(&observation)?;
    let payload_bytes = encode_record(&payload)?;
    let payload_id_bytes = encode_record(&id)?;
    let receipt_bytes = encode_record(&receipt)?;
    let audit_bytes = encode_record(&audit)?;

    OBSERVATION_COUNTER.with(|counter| counter.borrow_mut().set(next));
    record_map_put(
        &OBSERVATIONS,
        observation_key(&input.organization_id, &id),
        observation_bytes,
    );
    record_map_put(
        &OBSERVATION_PAYLOADS,
        observation_key(&input.organization_id, &id),
        payload_bytes,
    );
    OBSERVATION_PAYLOAD_IDS.with(|payloads| {
        payloads
            .borrow_mut()
            .insert(payload_index_key, StableBytes(payload_id_bytes));
    });
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    AUDIT_COUNTER.with(|counter| counter.borrow_mut().set(next_sequence));
    AUDIT_EVENTS.with(|events| {
        events
            .borrow_mut()
            .insert(audit_key(sequence), StableBytes(audit_bytes));
    });
    Ok(observation)
}

#[update]
fn get_my_encrypted_observation_payload(
    organization_id: String,
    observation_id: String,
) -> ApiResult<EncryptedObservationPayload> {
    let caller = authenticated_caller()?;
    require_capability(caller, &organization_id, Capability::ReadRegistry)?;
    let observation = load_observation(&organization_id, &observation_id)?;
    let payload = load_encrypted_payload(&organization_id, &observation_id)?;
    if payload.algorithm != ENCRYPTED_OBSERVATION_ALGORITHM {
        return Err(CoreError::InvalidInput(
            "unsupported encrypted payload algorithm".to_owned(),
        ));
    }
    if observation.source != encrypted_source_marker(&payload.ciphertext_digest) {
        return Err(CoreError::InvalidInput(
            "encrypted payload does not match its observation".to_owned(),
        ));
    }
    Ok(payload)
}

fn load_vetkey_config() -> ApiResult<VetKeyConfig> {
    let bytes = VETKEY_CONFIG.with(|cell| cell.borrow().get().clone());
    decode(&bytes.0)
}

fn store_vetkey_config(config: &VetKeyConfig) -> ApiResult<()> {
    let bytes = encode_record(config)?;
    VETKEY_CONFIG.with(|cell| cell.borrow_mut().set(StableBytes(bytes)));
    Ok(())
}

fn load_vetkey_usage() -> ApiResult<VetKeyUsage> {
    let bytes = VETKEY_USAGE.with(|cell| cell.borrow().get().clone());
    decode(&bytes.0)
}

fn store_vetkey_usage(usage: &VetKeyUsage) -> ApiResult<()> {
    let bytes = encode_record(usage)?;
    VETKEY_USAGE.with(|cell| cell.borrow_mut().set(StableBytes(bytes)));
    Ok(())
}

fn observation_vetkd_key_id() -> ApiResult<VetKDKeyId> {
    Ok(VetKDKeyId {
        curve: VetKDCurve::Bls12_381_G2,
        name: load_vetkey_config()?.key_name,
    })
}

fn reserve_vetkey_cycles(cost: u64) -> ApiResult<()> {
    let config = load_vetkey_config()?;
    if cost > config.max_cycles_per_derivation {
        return Err(CoreError::InvalidInput(
            "vetKD derivation exceeds the per-call cycle budget".to_owned(),
        ));
    }
    let mut usage = load_vetkey_usage()?;
    let now = api::time();
    let window_ns = config.window_seconds.saturating_mul(1_000_000_000);
    if usage.window_started_at_ns == 0
        || now.saturating_sub(usage.window_started_at_ns) >= window_ns
    {
        usage.window_started_at_ns = now;
        usage.cycles_reserved = 0;
    }
    if usage.cycles_reserved.saturating_add(cost) > config.max_cycles_per_window {
        return Err(CoreError::InvalidInput(
            "vetKD cycle budget exhausted for this window".to_owned(),
        ));
    }
    usage.cycles_reserved = usage.cycles_reserved.saturating_add(cost);
    store_vetkey_usage(&usage)
}

#[query]
fn get_vetkey_policy() -> ApiResult<VetKeyPolicyView> {
    Ok(VetKeyPolicyView {
        config: load_vetkey_config()?,
        usage: load_vetkey_usage()?,
    })
}

/// Controller-only production policy. Changing the key or budget resets the
/// current accounting window so a new policy starts from an explicit state.
#[update]
fn configure_vetkey_policy(config: VetKeyConfig) -> ApiResult<VetKeyConfig> {
    let caller = authenticated_caller()?;
    if !ic_cdk::api::is_controller(&caller) {
        return Err(CoreError::NotFound);
    }
    config.validate().map_err(CoreError::InvalidInput)?;
    store_vetkey_config(&config)?;
    store_vetkey_usage(&VetKeyUsage {
        window_started_at_ns: api::time(),
        cycles_reserved: 0,
    })?;
    Ok(config)
}

/// Public key for the observation context. This is not secret, and it is the
/// value the client uses to verify the encrypted vetKey returned by the
/// management canister.
#[update]
async fn get_observation_payload_public_key() -> ApiResult<Vec<u8>> {
    let result = vetkd_public_key(&VetKDPublicKeyArgs {
        canister_id: None,
        context: OBSERVATION_PAYLOAD_CONTEXT.to_vec(),
        key_id: observation_vetkd_key_id()?,
    })
    .await
    .map_err(|_| CoreError::InvalidInput("vetKD public key unavailable".to_owned()))?;
    Ok(result.public_key)
}

async fn derive_payload_key(
    organization_id: &str,
    payload_id: &str,
    transport_public_key: &[u8],
) -> ApiResult<Vec<u8>> {
    validate_transport_public_key(transport_public_key)?;
    let args = VetKDDeriveKeyArgs {
        input: observation_payload_key_input(organization_id, payload_id),
        context: OBSERVATION_PAYLOAD_CONTEXT.to_vec(),
        transport_public_key: transport_public_key.to_vec(),
        key_id: observation_vetkd_key_id()?,
    };
    let cost = cost_vetkd_derive_key(&args)
        .map_err(|_| CoreError::InvalidInput("could not price vetKD key derivation".to_owned()))?;
    let cost = u64::try_from(cost)
        .map_err(|_| CoreError::InvalidInput("vetKD derivation cost exceeds u64".to_owned()))?;
    reserve_vetkey_cycles(cost)?;
    let result = vetkd_derive_key(&args)
        .await
        .map_err(|_| CoreError::InvalidInput("vetKD key derivation failed".to_owned()))?;
    Ok(result.encrypted_key)
}

/// Derive the key for an upload before the observation exists. Only a caller
/// that may create registry records can request it, and the payload id is
/// bound to the organization by the caller-side scope.
#[update]
async fn derive_observation_payload_key_for_upload(
    organization_id: String,
    payload_id: String,
    transport_public_key: Vec<u8>,
) -> ApiResult<Vec<u8>> {
    let caller = authenticated_caller()?;
    validate_payload_id(&payload_id)?;
    validate_transport_public_key(&transport_public_key)?;
    require_capability(caller, &organization_id, Capability::ManageRegistry)?;
    // A reserved payload id means the upload already exists. Reusing it is a
    // read/recovery operation, so a ManageRegistry-only caller must not turn
    // this into a key oracle that bypasses ReadRegistry.
    let payload_index_key = observation_payload_index_key(&organization_id, &payload_id);
    if let Some(bytes) = record_map_get(&OBSERVATION_PAYLOAD_IDS, &payload_index_key) {
        require_capability(caller, &organization_id, Capability::ReadRegistry)?;
        let observation_id: String = decode(&bytes.0)?;
        let _ = load_encrypted_payload(&organization_id, &observation_id)?;
    }
    derive_payload_key(&organization_id, &payload_id, &transport_public_key).await
}

/// Derive a key for reading an existing encrypted observation. The canister
/// checks current organization access before asking the management canister
/// for the encrypted vetKey, and returns only the transport-encrypted blob.
#[update]
async fn derive_observation_payload_key(
    organization_id: String,
    observation_id: String,
    transport_public_key: Vec<u8>,
) -> ApiResult<Vec<u8>> {
    let caller = authenticated_caller()?;
    require_capability(caller, &organization_id, Capability::ReadRegistry)?;
    let _observation = load_observation(&organization_id, &observation_id)?;
    let payload = load_encrypted_payload(&organization_id, &observation_id)?;
    derive_payload_key(&organization_id, &payload.payload_id, &transport_public_key).await
}

struct PendingObservationRework {
    observation: Observation,
    rework: ObservationRework,
    receipt: ObservationReworkReceipt,
    encrypted_payload: Option<EncryptedObservationPayload>,
    previous_payload_id: Option<String>,
}

fn load_rework_target(
    caller: Principal,
    organization_id: &str,
    observation_id: &str,
) -> ApiResult<Observation> {
    require_capability(caller, organization_id, Capability::ManageRegistry)?;
    let observation = load_observation(organization_id, observation_id)?;
    if observation.created_by != caller {
        return Err(CoreError::InvalidInput(
            "only the creator may rework this observation".to_owned(),
        ));
    }
    if !matches!(
        observation.status,
        ObservationStatus::Rejected | ObservationStatus::Rework
    ) {
        return Err(CoreError::InvalidInput(
            "only a rejected observation can enter rework".to_owned(),
        ));
    }
    Ok(observation)
}

/// Applies a rejected observation's revision, its reason record, optional
/// encrypted payload, receipt, payload-id index and audit event in one update.
/// Payload ids are never reused, so an old key cannot be revived for a new
/// revision by freeing the index.
fn persist_observation_rework(
    caller: Principal,
    idempotency_key: &str,
    pending: PendingObservationRework,
) -> ApiResult<Observation> {
    let receipt_key = receipt_key("observation_rework", caller, idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: ObservationReworkReceipt = decode(&bytes.0)?;
        if receipt.organization_id != pending.observation.organization_id
            || receipt.observation_id != pending.observation.id
            || receipt.request_digest != pending.receipt.request_digest
            || receipt.reason != pending.rework.reason
        {
            return Err(CoreError::IdempotencyConflict);
        }
        return load_observation(
            &pending.observation.organization_id,
            &pending.observation.id,
        );
    }

    let mut payload_index_key = None;
    let mut payload_id_bytes = None;
    if let Some(payload) = pending.encrypted_payload.as_ref() {
        if pending.previous_payload_id.as_deref() == Some(payload.payload_id.as_str()) {
            return Err(CoreError::InvalidInput(
                "encrypted rework requires a fresh payload id".to_owned(),
            ));
        }
        let key = observation_payload_index_key(
            &pending.observation.organization_id,
            &payload.payload_id,
        );
        if record_map_get(&OBSERVATION_PAYLOAD_IDS, &key).is_some() {
            return Err(CoreError::AlreadyExists);
        }
        payload_id_bytes = Some(encode_record(&pending.observation.id)?);
        payload_index_key = Some(key);
    }

    let observation_bytes = encode_record(&pending.observation)?;
    let rework_bytes = encode_record(&pending.rework)?;
    let receipt_bytes = encode_record(&pending.receipt)?;
    let payload_bytes = pending
        .encrypted_payload
        .as_ref()
        .map(encode_record)
        .transpose()?;
    let sequence = AUDIT_COUNTER.with(|counter| *counter.borrow().get());
    let next_sequence = sequence.checked_add(1).ok_or(CoreError::StorageError)?;
    let audit = kokonut_identity::AuditEvent {
        sequence,
        actor: caller,
        action: "observation_rework_started".to_owned(),
        subject: AuditSubject::observation(format!(
            "{}/{}",
            pending.observation.organization_id, pending.observation.id
        )),
        occurred_at_ns: pending.rework.occurred_at_ns,
    };
    let audit_bytes = encode_record(&audit)?;

    record_map_put(
        &OBSERVATIONS,
        observation_key(
            &pending.observation.organization_id,
            &pending.observation.id,
        ),
        observation_bytes,
    );
    record_map_put(
        &OBSERVATION_REWORK,
        observation_key(
            &pending.observation.organization_id,
            &pending.observation.id,
        ),
        rework_bytes,
    );
    if pending.encrypted_payload.is_some() {
        record_map_put(
            &OBSERVATION_PAYLOADS,
            observation_key(
                &pending.observation.organization_id,
                &pending.observation.id,
            ),
            payload_bytes.expect("payload encoded above"),
        );
        record_map_put(
            &OBSERVATION_PAYLOAD_IDS,
            payload_index_key.expect("payload index key computed above"),
            payload_id_bytes.expect("payload id encoded above"),
        );
    }
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    AUDIT_COUNTER.with(|counter| counter.borrow_mut().set(next_sequence));
    AUDIT_EVENTS.with(|events| {
        events
            .borrow_mut()
            .insert(audit_key(sequence), StableBytes(audit_bytes));
    });
    Ok(pending.observation)
}

#[update]
fn rework_observation(
    organization_id: String,
    observation_id: String,
    source: String,
    reason: String,
    idempotency_key: String,
) -> ApiResult<Observation> {
    let caller = authenticated_update_caller(&idempotency_key)?;
    let reason = validate_review_reason(&reason)
        .map_err(|error| CoreError::InvalidInput(error.message()))?;
    let mut observation = load_rework_target(caller, &organization_id, &observation_id)?;
    validate_plaintext_source(&observation.source)?;
    let request = NewObservation::validate(
        &source,
        observation.captured_at_ns,
        observation.public_consent,
        observation.public_summary.as_deref(),
    )
    .map_err(|error| CoreError::InvalidInput(error.message()))?;
    validate_plaintext_source(&request.source)?;
    let evidence_digest = observation_digest(
        &organization_id,
        &observation.location_id,
        &observation.farm_id,
        &request.source,
        request.captured_at_ns,
        request.public_consent,
        request.public_summary.as_deref(),
    );
    let request_digest = observation_rework_request_digest(&evidence_digest, &reason);
    let rework = ObservationRework {
        organization_id: organization_id.clone(),
        observation_id: observation_id.clone(),
        reason: reason.clone(),
        actor: caller,
        occurred_at_ns: api::time(),
        previous_reviewer: observation.reviewed_by,
        previous_reviewed_at_ns: observation.reviewed_at_ns,
        previous_review_reason: observation.review_reason.clone(),
    };
    observation.source = request.source;
    observation.evidence_digest = evidence_digest;
    observation.status = ObservationStatus::Rework;
    observation.submitted_by = None;
    observation.submitted_at_ns = None;
    observation.reviewed_by = None;
    observation.reviewed_at_ns = None;
    observation.review_reason = None;
    persist_observation_rework(
        caller,
        &idempotency_key,
        PendingObservationRework {
            observation,
            rework,
            receipt: ObservationReworkReceipt {
                organization_id,
                observation_id,
                request_digest,
                reason,
            },
            encrypted_payload: None,
            previous_payload_id: None,
        },
    )
}

#[update]
fn rework_encrypted_observation(
    observation_id: String,
    input: EncryptedObservationInput,
    reason: String,
    idempotency_key: String,
) -> ApiResult<Observation> {
    let caller = authenticated_update_caller(&idempotency_key)?;
    validate_payload_id(&input.payload_id)?;
    validate_sha256_hex(&input.plaintext_digest, "plaintext_digest")?;
    validate_ciphertext(&input.ciphertext)?;
    let reason = validate_review_reason(&reason)
        .map_err(|error| CoreError::InvalidInput(error.message()))?;
    let mut observation = load_rework_target(caller, &input.organization_id, &observation_id)?;
    if input.location_id != observation.location_id || input.farm_id != observation.farm_id {
        return Err(CoreError::InvalidInput(
            "rework cannot change the observation location or farm".to_owned(),
        ));
    }
    let previous_payload = load_encrypted_payload(&input.organization_id, &observation_id)?;

    let ciphertext_digest = sha256_hex(&input.ciphertext);
    let source = encrypted_source_marker(&ciphertext_digest);
    let evidence_digest = observation_digest(
        &input.organization_id,
        &observation.location_id,
        &observation.farm_id,
        &source,
        observation.captured_at_ns,
        observation.public_consent,
        observation.public_summary.as_deref(),
    );
    let encrypted_request = encrypted_observation_request_digest(
        &evidence_digest,
        &input.payload_id,
        &input.plaintext_digest,
    );
    let request_digest = observation_rework_request_digest(&encrypted_request, &reason);
    let rework = ObservationRework {
        organization_id: input.organization_id.clone(),
        observation_id: observation_id.clone(),
        reason: reason.clone(),
        actor: caller,
        occurred_at_ns: api::time(),
        previous_reviewer: observation.reviewed_by,
        previous_reviewed_at_ns: observation.reviewed_at_ns,
        previous_review_reason: observation.review_reason.clone(),
    };
    observation.source = source;
    observation.evidence_digest = evidence_digest;
    observation.status = ObservationStatus::Rework;
    observation.submitted_by = None;
    observation.submitted_at_ns = None;
    observation.reviewed_by = None;
    observation.reviewed_at_ns = None;
    observation.review_reason = None;
    let payload = EncryptedObservationPayload {
        payload_id: input.payload_id,
        algorithm: ENCRYPTED_OBSERVATION_ALGORITHM.to_owned(),
        ciphertext: input.ciphertext,
        plaintext_digest: input.plaintext_digest,
        ciphertext_digest,
    };
    persist_observation_rework(
        caller,
        &idempotency_key,
        PendingObservationRework {
            observation,
            rework,
            receipt: ObservationReworkReceipt {
                organization_id: input.organization_id,
                observation_id,
                request_digest,
                reason,
            },
            encrypted_payload: Some(payload),
            previous_payload_id: Some(previous_payload.payload_id),
        },
    )
}

#[update]
fn get_my_observation_rework(
    organization_id: String,
    observation_id: String,
) -> ApiResult<ObservationRework> {
    let caller = authenticated_caller()?;
    require_capability(caller, &organization_id, Capability::ReadRegistry)?;
    let bytes = OBSERVATION_REWORK
        .with(|rework| {
            rework
                .borrow()
                .get(&observation_key(&organization_id, &observation_id))
        })
        .ok_or(CoreError::NotFound)?;
    decode(&bytes.0)
}

enum ObservationTransition {
    Submit,
    Verify(String),
    Reject(String),
}

/// Applies one lifecycle transition and its receipt and audit event in the same
/// update message. Authorization is checked before a receipt replay too: an old
/// key must never restore access after the caller's membership is revoked.
fn transition_observation(
    organization_id: &str,
    observation_id: &str,
    caller: Principal,
    idempotency_key: &str,
    transition: ObservationTransition,
) -> ApiResult<Observation> {
    let (next_status, operation, action, review_reason) = match transition {
        ObservationTransition::Submit => (
            ObservationStatus::Submitted,
            "observation_submit",
            "observation_submitted",
            None,
        ),
        ObservationTransition::Verify(reason) => (
            ObservationStatus::Verified,
            "observation_verify",
            "observation_verified",
            Some(reason),
        ),
        ObservationTransition::Reject(reason) => (
            ObservationStatus::Rejected,
            "observation_reject",
            "observation_rejected",
            Some(reason),
        ),
    };

    let capability = if next_status == ObservationStatus::Submitted {
        Capability::ManageRegistry
    } else {
        Capability::ReviewEvidence
    };
    require_capability(caller, organization_id, capability)?;

    let receipt_key = receipt_key(operation, caller, idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: ObservationLifecycleReceipt = decode(&bytes.0)?;
        if receipt.organization_id != organization_id
            || receipt.observation_id != observation_id
            || receipt.review_reason != review_reason
        {
            return Err(CoreError::IdempotencyConflict);
        }
        return load_observation(organization_id, &receipt.observation_id);
    }

    let mut observation = load_observation(organization_id, observation_id)?;
    let now = api::time();
    match next_status {
        ObservationStatus::Submitted => {
            if observation.status != ObservationStatus::Draft
                && observation.status != ObservationStatus::Rework
            {
                return Err(CoreError::InvalidInput(
                    "observation must be draft or in rework to submit".to_owned(),
                ));
            }
            observation.submitted_by = Some(caller);
            observation.submitted_at_ns = Some(now);
        }
        ObservationStatus::Verified | ObservationStatus::Rejected => {
            if observation.created_by == caller {
                return Err(CoreError::InvalidInput(
                    "the creator cannot review their own observation".to_owned(),
                ));
            }
            if observation.status != ObservationStatus::Submitted {
                return Err(CoreError::InvalidInput(
                    "observation must be submitted to review".to_owned(),
                ));
            }
            observation.reviewed_by = Some(caller);
            observation.reviewed_at_ns = Some(now);
            observation.review_reason = review_reason.clone();
        }
        ObservationStatus::Draft | ObservationStatus::Rework => {
            return Err(CoreError::InvalidInput(
                "draft and rework are not valid transition targets".to_owned(),
            ));
        }
    }
    observation.status = next_status;

    let receipt = ObservationLifecycleReceipt {
        organization_id: organization_id.to_owned(),
        observation_id: observation.id.clone(),
        review_reason,
    };
    let sequence = AUDIT_COUNTER.with(|counter| *counter.borrow().get());
    let next_sequence = sequence.checked_add(1).ok_or(CoreError::StorageError)?;
    let audit = kokonut_identity::AuditEvent {
        sequence,
        actor: caller,
        action: action.to_owned(),
        subject: AuditSubject::observation(format!("{organization_id}/{observation_id}")),
        occurred_at_ns: now,
    };

    let observation_bytes = encode_record(&observation)?;
    let receipt_bytes = encode_record(&receipt)?;
    let audit_bytes = encode_record(&audit)?;
    record_map_put(
        &OBSERVATIONS,
        observation_key(organization_id, observation_id),
        observation_bytes,
    );
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    AUDIT_COUNTER.with(|counter| counter.borrow_mut().set(next_sequence));
    AUDIT_EVENTS.with(|events| {
        events
            .borrow_mut()
            .insert(audit_key(sequence), StableBytes(audit_bytes));
    });
    Ok(observation)
}

#[update]
fn submit_observation(
    organization_id: String,
    observation_id: String,
    idempotency_key: String,
) -> ApiResult<Observation> {
    let caller = authenticated_update_caller(&idempotency_key)?;
    transition_observation(
        &organization_id,
        &observation_id,
        caller,
        &idempotency_key,
        ObservationTransition::Submit,
    )
}

#[update]
fn verify_observation(
    organization_id: String,
    observation_id: String,
    reason: String,
    idempotency_key: String,
) -> ApiResult<Observation> {
    let caller = authenticated_update_caller(&idempotency_key)?;
    let reason = validate_review_reason(&reason)
        .map_err(|error| CoreError::InvalidInput(error.message()))?;
    transition_observation(
        &organization_id,
        &observation_id,
        caller,
        &idempotency_key,
        ObservationTransition::Verify(reason),
    )
}

#[update]
fn reject_observation(
    organization_id: String,
    observation_id: String,
    reason: String,
    idempotency_key: String,
) -> ApiResult<Observation> {
    let caller = authenticated_update_caller(&idempotency_key)?;
    let reason = validate_review_reason(&reason)
        .map_err(|error| CoreError::InvalidInput(error.message()))?;
    transition_observation(
        &organization_id,
        &observation_id,
        caller,
        &idempotency_key,
        ObservationTransition::Reject(reason),
    )
}

#[update]
fn get_my_observation(organization_id: String, observation_id: String) -> ApiResult<Observation> {
    let caller = authenticated_caller()?;
    require_capability(caller, &organization_id, Capability::ReadRegistry)?;
    load_observation(&organization_id, &observation_id)
}

#[update]
fn list_my_observations(
    organization_id: String,
    after_observation_id: Option<String>,
    limit: Option<u16>,
) -> ApiResult<ObservationPage> {
    let caller = authenticated_caller()?;
    let limit = resolve_page_limit(limit)?;
    require_capability(caller, &organization_id, Capability::ReadRegistry)?;
    observation_page(&organization_id, after_observation_id, limit)
}

fn observation_page(
    organization_id: &str,
    after_observation_id: Option<String>,
    limit: usize,
) -> ApiResult<ObservationPage> {
    let prefix = format!("{organization_id}/");
    let start = match after_observation_id {
        Some(id) => RangeBound::Excluded(observation_key(organization_id, &id)),
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = OBSERVATIONS.with(|observations| {
        observations
            .borrow()
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode_observation(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_observation_id = if has_more {
        entries.last().map(|observation| observation.id.clone())
    } else {
        None
    };
    Ok(ObservationPage {
        entries,
        next_after_observation_id,
        scanned,
    })
}

/// Public projection of a verified observation. A query is safe here because
/// only explicitly consented fields are returned. Unverified, non-consented or
/// summary-less records are indistinguishable from missing records.
#[query]
fn get_public_observation(
    organization_id: String,
    observation_id: String,
) -> ApiResult<PublicObservation> {
    let observation = load_observation(&organization_id, &observation_id)?;
    if observation.status != ObservationStatus::Verified || !observation.public_consent {
        return Err(CoreError::NotFound);
    }
    let Some(public_summary) = observation.public_summary else {
        return Err(CoreError::NotFound);
    };
    if public_summary.trim().is_empty() {
        return Err(CoreError::NotFound);
    }
    let reviewed_at_ns = observation.reviewed_at_ns.ok_or(CoreError::NotFound)?;
    Ok(PublicObservation {
        id: observation.id,
        organization_id: observation.organization_id,
        location_id: observation.location_id,
        farm_id: observation.farm_id,
        public_summary,
        evidence_digest: observation.evidence_digest,
        reviewed_at_ns,
    })
}

fn load_recovery_policy(organization_id: &str) -> ApiResult<RecoveryPolicy> {
    let bytes = record_map_get(&RECOVERY_POLICIES, &organization_id.to_owned())
        .ok_or(CoreError::NotFound)?;
    decode(&bytes.0)
}

fn require_recovery_principal(
    caller: Principal,
    organization_id: &str,
) -> ApiResult<RecoveryPolicy> {
    let policy = load_recovery_policy(organization_id)?;
    if policy.recovery_principal != caller {
        return Err(CoreError::NotFound);
    }
    Ok(policy)
}

fn validate_recovery_reason(reason_digest: &str) -> ApiResult<()> {
    if reason_digest.len() != 64 || !reason_digest.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(CoreError::InvalidInput(
            "recovery reason must be a 32-byte SHA-256 hex digest".to_owned(),
        ));
    }
    Ok(())
}

fn write_recovery_policy_audit(
    actor: Principal,
    policy: &RecoveryPolicy,
    action: &str,
    occurred_at_ns: u64,
) -> ApiResult<()> {
    let sequence = AUDIT_COUNTER.with(|counter| *counter.borrow().get());
    let next_sequence = sequence.checked_add(1).ok_or(CoreError::StorageError)?;
    let audit = kokonut_identity::AuditEvent {
        sequence,
        actor,
        action: action.to_owned(),
        subject: AuditSubject::organization(policy.organization_id.clone()),
        occurred_at_ns,
    };
    let policy_bytes = encode_record(policy)?;
    let audit_bytes = encode_record(&audit)?;
    RECOVERY_POLICIES.with(|policies| {
        policies
            .borrow_mut()
            .insert(policy.organization_id.clone(), StableBytes(policy_bytes));
    });
    AUDIT_COUNTER.with(|counter| counter.borrow_mut().set(next_sequence));
    AUDIT_EVENTS.with(|events| {
        events
            .borrow_mut()
            .insert(audit_key(sequence), StableBytes(audit_bytes));
    });
    Ok(())
}

/// Controller-attested recovery access for an organization. The controller
/// supplies the hash of an off-chain recovery case; the private case file and
/// the evidence keys are not placed in canister state.
#[update]
fn configure_recovery_policy(
    organization_id: String,
    recovery_principal: Principal,
    reason_digest: String,
) -> ApiResult<RecoveryPolicy> {
    let caller = authenticated_caller()?;
    if !ic_cdk::api::is_controller(&caller) {
        return Err(CoreError::NotFound);
    }
    if recovery_principal == Principal::anonymous() {
        return Err(CoreError::InvalidInput(
            "recovery principal must not be anonymous".to_owned(),
        ));
    }
    validate_recovery_reason(&reason_digest)?;
    let _ = load_organization(&organization_id)?;
    let policy = RecoveryPolicy {
        organization_id,
        recovery_principal,
        reason_digest,
        configured_by: caller,
        configured_at_ns: api::time(),
    };
    write_recovery_policy_audit(
        caller,
        &policy,
        "recovery_policy_configured",
        policy.configured_at_ns,
    )?;
    Ok(policy)
}

#[update]
fn clear_recovery_policy(organization_id: String) -> ApiResult<RecoveryPolicy> {
    let caller = authenticated_caller()?;
    if !ic_cdk::api::is_controller(&caller) {
        return Err(CoreError::NotFound);
    }
    let policy = load_recovery_policy(&organization_id)?;
    let sequence = AUDIT_COUNTER.with(|counter| *counter.borrow().get());
    let next_sequence = sequence.checked_add(1).ok_or(CoreError::StorageError)?;
    let audit = kokonut_identity::AuditEvent {
        sequence,
        actor: caller,
        action: "recovery_policy_cleared".to_owned(),
        subject: AuditSubject::organization(organization_id.clone()),
        occurred_at_ns: api::time(),
    };
    let audit_bytes = encode_record(&audit)?;
    record_map_remove(&RECOVERY_POLICIES, &organization_id);
    AUDIT_COUNTER.with(|counter| counter.borrow_mut().set(next_sequence));
    AUDIT_EVENTS.with(|events| {
        events
            .borrow_mut()
            .insert(audit_key(sequence), StableBytes(audit_bytes));
    });
    Ok(policy)
}

#[update]
fn get_recovery_policy(organization_id: String) -> ApiResult<RecoveryPolicy> {
    let caller = authenticated_caller()?;
    let policy = load_recovery_policy(&organization_id)?;
    let organization = load_organization(&organization_id)?;
    if caller != policy.recovery_principal
        && caller != organization.owner
        && !ic_cdk::api::is_controller(&caller)
    {
        return Err(CoreError::NotFound);
    }
    Ok(policy)
}

#[update]
fn list_recovery_observations(
    organization_id: String,
    after_observation_id: Option<String>,
    limit: Option<u16>,
) -> ApiResult<ObservationPage> {
    let caller = authenticated_caller()?;
    let _ = require_recovery_principal(caller, &organization_id)?;
    let limit = resolve_page_limit(limit)?;
    observation_page(&organization_id, after_observation_id, limit)
}

#[update]
fn get_recovery_encrypted_payload(
    organization_id: String,
    observation_id: String,
) -> ApiResult<EncryptedObservationPayload> {
    let caller = authenticated_caller()?;
    let _ = require_recovery_principal(caller, &organization_id)?;
    let observation = load_observation(&organization_id, &observation_id)?;
    let payload = load_encrypted_payload(&organization_id, &observation_id)?;
    if payload.algorithm != ENCRYPTED_OBSERVATION_ALGORITHM {
        return Err(CoreError::InvalidInput(
            "unsupported encrypted payload algorithm".to_owned(),
        ));
    }
    if observation.source != encrypted_source_marker(&payload.ciphertext_digest) {
        return Err(CoreError::InvalidInput(
            "encrypted payload does not match its observation".to_owned(),
        ));
    }
    Ok(payload)
}

#[update]
async fn derive_recovery_payload_key(
    organization_id: String,
    observation_id: String,
    transport_public_key: Vec<u8>,
) -> ApiResult<Vec<u8>> {
    let caller = authenticated_caller()?;
    let _ = require_recovery_principal(caller, &organization_id)?;
    let _ = load_observation(&organization_id, &observation_id)?;
    let payload = load_encrypted_payload(&organization_id, &observation_id)?;
    let encrypted_key =
        derive_payload_key(&organization_id, &payload.payload_id, &transport_public_key).await?;
    record_audit(
        caller,
        "recovery_key_released",
        AuditSubject::observation(format!("{organization_id}/{observation_id}")),
        api::time(),
    )?;
    Ok(encrypted_key)
}

/// Controller-attested ownership recovery. The new owner must already have a
/// profile. The previous owner's membership is removed rather than downgraded,
/// so a lost-or-compromised old credential has no residual access, and any
/// active recovery policy is cleared in the same update.
#[update]
fn recover_organization_owner(
    organization_id: String,
    new_owner: Principal,
    reason_digest: String,
) -> ApiResult<Organization> {
    let caller = authenticated_caller()?;
    if !ic_cdk::api::is_controller(&caller) {
        return Err(CoreError::NotFound);
    }
    if new_owner == Principal::anonymous() {
        return Err(CoreError::InvalidInput(
            "new owner must not be anonymous".to_owned(),
        ));
    }
    validate_recovery_reason(&reason_digest)?;
    let mut organization = load_organization(&organization_id)?;
    if organization.owner == new_owner {
        return Err(CoreError::InvalidInput(
            "the new owner already owns this organization".to_owned(),
        ));
    }
    if record_map_get(&PROFILES, &new_owner.to_text()).is_none() {
        return Err(CoreError::InvalidInput(
            "the new owner must create a Kokonut profile first".to_owned(),
        ));
    }

    let old_owner = organization.owner;
    let now = api::time();
    let old_membership = load_membership(&organization_id, old_owner)?;
    let new_membership = load_membership(&organization_id, new_owner)?;
    let new_membership = StoredMembership {
        organization_id: organization_id.clone(),
        principal: new_owner,
        role: MembershipRole::Owner,
        created_at_ns: new_membership
            .map(|membership| membership.created_at_ns)
            .unwrap_or(now),
    };
    organization.owner = new_owner;

    let sequence = AUDIT_COUNTER.with(|counter| *counter.borrow().get());
    let next_sequence = sequence.checked_add(1).ok_or(CoreError::StorageError)?;
    let audit = kokonut_identity::AuditEvent {
        sequence,
        actor: caller,
        action: "organization_owner_recovered".to_owned(),
        subject: AuditSubject::organization(organization_id.clone()),
        occurred_at_ns: now,
    };
    let organization_bytes = encode_record(&organization)?;
    let new_membership_bytes = encode_record(&new_membership)?;
    let audit_bytes = encode_record(&audit)?;

    ORGANIZATIONS.with(|organizations| {
        organizations
            .borrow_mut()
            .insert(organization_id.clone(), StableBytes(organization_bytes));
    });
    if old_membership.is_some() {
        MEMBERSHIPS.with(|memberships| {
            memberships
                .borrow_mut()
                .remove(&membership_key(&organization_id, old_owner));
        });
    }
    record_map_put(
        &MEMBERSHIPS,
        membership_key(&organization_id, new_owner),
        new_membership_bytes,
    );
    record_map_remove(&RECOVERY_POLICIES, &organization_id);
    AUDIT_COUNTER.with(|counter| counter.borrow_mut().set(next_sequence));
    AUDIT_EVENTS.with(|events| {
        events
            .borrow_mut()
            .insert(audit_key(sequence), StableBytes(audit_bytes));
    });
    Ok(to_organization(organization))
}

fn metric_definition_key(metric_key: &str, version: u32) -> String {
    format!("{metric_key}/{version}")
}

fn metric_value_key(organization_id: &str, value_id: &str) -> String {
    format!("{organization_id}/{value_id}")
}

fn metric_error(error: MetricError) -> CoreError {
    match error {
        MetricError::Serialization => CoreError::StorageError,
        other => CoreError::InvalidInput(other.to_string()),
    }
}

fn load_metric_definition(metric_key: &str, version: u32) -> ApiResult<MetricDefinition> {
    let bytes = METRIC_DEFINITIONS
        .with(|definitions| {
            definitions
                .borrow()
                .get(&metric_definition_key(metric_key, version))
        })
        .ok_or(CoreError::NotFound)?;
    decode(&bytes.0)
}

fn load_metric_value(organization_id: &str, value_id: &str) -> ApiResult<MetricValue> {
    let bytes = METRIC_VALUES
        .with(|values| {
            values
                .borrow()
                .get(&metric_value_key(organization_id, value_id))
        })
        .ok_or(CoreError::NotFound)?;
    decode(&bytes.0)
}

fn attestation_intent_key(organization_id: &str, intent_id: &str) -> String {
    format!("{organization_id}/{intent_id}")
}

fn load_attestation_intent(
    organization_id: &str,
    intent_id: &str,
) -> ApiResult<MetricAttestationIntent> {
    let bytes = ATTESTATION_INTENTS
        .with(|intents| {
            intents
                .borrow()
                .get(&attestation_intent_key(organization_id, intent_id))
        })
        .ok_or(CoreError::NotFound)?;
    decode(&bytes.0)
}

fn attestation_error(error: AttestationError) -> CoreError {
    match error {
        AttestationError::Serialization => CoreError::StorageError,
        AttestationError::InvalidInput(message) => CoreError::InvalidInput(message),
    }
}

fn load_attestation_chain_config() -> ApiResult<AttestationChainConfig> {
    let bytes = ATTESTATION_CHAIN_CONFIG.with(|cell| cell.borrow().get().clone());
    if bytes.0.is_empty() {
        return Err(CoreError::NotFound);
    }
    decode(&bytes.0)
}

fn store_attestation_chain_config(config: &AttestationChainConfig) -> ApiResult<()> {
    let bytes = encode_record(config)?;
    ATTESTATION_CHAIN_CONFIG.with(|cell| cell.borrow_mut().set(StableBytes(bytes)));
    Ok(())
}

fn load_attestation_signer_state() -> ApiResult<Option<AttestationSignerState>> {
    let bytes = ATTESTATION_SIGNER_STATE.with(|cell| cell.borrow().get().clone());
    if bytes.0.is_empty() {
        return Ok(None);
    }
    decode(&bytes.0).map(Some)
}

fn store_attestation_signer_state(state: &AttestationSignerState) -> ApiResult<()> {
    let bytes = encode_record(state)?;
    ATTESTATION_SIGNER_STATE.with(|cell| cell.borrow_mut().set(StableBytes(bytes)));
    Ok(())
}

fn load_signed_attestation_transaction(
    organization_id: &str,
    intent_id: &str,
) -> ApiResult<Option<SignedAttestationTransaction>> {
    let bytes = ATTESTATION_SIGNED_TRANSACTIONS.with(|transactions| {
        transactions
            .borrow()
            .get(&attestation_intent_key(organization_id, intent_id))
    });
    bytes
        .as_ref()
        .map(|bytes| decode::<SignedAttestationTransaction>(&bytes.0))
        .transpose()
}

fn attestation_submission_key(organization_id: &str, intent_id: &str) -> String {
    attestation_intent_key(organization_id, intent_id)
}

fn load_attestation_submission(
    organization_id: &str,
    intent_id: &str,
) -> ApiResult<Option<AttestationSubmission>> {
    let bytes = ATTESTATION_SUBMISSIONS.with(|submissions| {
        submissions
            .borrow()
            .get(&attestation_submission_key(organization_id, intent_id))
    });
    bytes
        .as_ref()
        .map(|bytes| decode::<AttestationSubmission>(&bytes.0))
        .transpose()
}

fn persist_attestation_state(
    submission: &AttestationSubmission,
    intent: &MetricAttestationIntent,
    signer_state: &AttestationSignerState,
) -> ApiResult<()> {
    let submission_bytes = encode_record(submission)?;
    let intent_bytes = encode_record(intent)?;
    let signer_bytes = encode_record(signer_state)?;
    record_map_put(
        &ATTESTATION_SUBMISSIONS,
        attestation_submission_key(&submission.organization_id, &submission.intent_id),
        submission_bytes,
    );
    record_map_put(
        &ATTESTATION_INTENTS,
        attestation_intent_key(&intent.organization_id, &intent.id),
        intent_bytes,
    );
    ATTESTATION_SIGNER_STATE.with(|state| {
        state.borrow_mut().set(StableBytes(signer_bytes));
    });
    Ok(())
}

#[derive(Clone, Debug, Deserialize)]
struct JsonTransactionReceipt {
    #[serde(rename = "transactionHash")]
    transaction_hash: String,
    #[serde(rename = "blockNumber")]
    block_number: String,
    #[serde(rename = "blockHash")]
    block_hash: String,
    status: Option<String>,
    to: Option<String>,
    from: String,
    logs: Vec<JsonLog>,
}

#[derive(Clone, Debug, Deserialize)]
struct JsonLog {
    address: String,
    topics: Vec<String>,
    data: String,
}

fn send_raw_transaction_request(raw_transaction: &str) -> JsonValue {
    json_rpc_request("eth_sendRawTransaction", json!([raw_transaction]))
}

fn transaction_receipt_request(transaction_hash: &str) -> JsonValue {
    json_rpc_request("eth_getTransactionReceipt", json!([transaction_hash]))
}

fn block_number_request() -> JsonValue {
    json_rpc_request("eth_blockNumber", json!([]))
}

fn parse_hex_quantity(value: &str, field: &str) -> ApiResult<u64> {
    let value = value
        .strip_prefix("0x")
        .ok_or_else(|| CoreError::InvalidInput(format!("{field} was not hex")))?;
    if value.is_empty() || value.len() > 16 {
        return Err(CoreError::InvalidInput(format!(
            "{field} was not a bounded uint64"
        )));
    }
    u64::from_str_radix(value, 16)
        .map_err(|_| CoreError::InvalidInput(format!("{field} was not hex")))
}

fn hex_eq(left: &str, right: &str) -> bool {
    left.trim_start_matches("0x")
        .eq_ignore_ascii_case(right.trim_start_matches("0x"))
}

fn attestation_uid_from_logs(
    logs: &[JsonLog],
    config: &AttestationChainConfig,
    signer_address: &str,
) -> Option<String> {
    let event_topic = format!(
        "0x{}",
        encode_hex_bytes(&keccak256(b"Attested(address,address,bytes32,bytes32)"))
    );
    let signer_topic = format!(
        "0x{}{}",
        "0".repeat(24),
        signer_address.trim_start_matches("0x")
    );
    let zero_topic = format!("0x{}", "0".repeat(64));
    for log in logs {
        if !hex_eq(&log.address, &config.eas_address) || log.topics.len() != 4 {
            continue;
        }
        if !hex_eq(&log.topics[0], &event_topic)
            || !hex_eq(&log.topics[1], &zero_topic)
            || !hex_eq(&log.topics[2], &signer_topic)
            || !hex_eq(&log.topics[3], &config.schema_uid)
        {
            continue;
        }
        let Ok(uid) = decode_hex_bytes(&log.data) else {
            continue;
        };
        if uid.len() == 32 {
            return Some(format!("0x{}", encode_hex_bytes(&uid)));
        }
    }
    None
}

fn parse_nonce(value: &str) -> ApiResult<u64> {
    let value = value
        .strip_prefix("0x")
        .ok_or_else(|| CoreError::InvalidInput("nonce response was not hex".to_owned()))?;
    if value.is_empty() || value.len() > 16 {
        return Err(CoreError::InvalidInput(
            "nonce response was not a bounded uint64".to_owned(),
        ));
    }
    u64::from_str_radix(value, 16)
        .map_err(|_| CoreError::InvalidInput("nonce response was not hex".to_owned()))
}

fn transaction_count_request(address: &str) -> JsonValue {
    json_rpc_request("eth_getTransactionCount", json!([address, "pending"]))
}

fn find_recovery_id(
    signing_hash: &[u8; 32],
    signature: &[u8; 64],
    expected_public_key: &[u8],
) -> ApiResult<u8> {
    let signature = EcdsaSignature::from_slice(signature).map_err(|_| {
        CoreError::InvalidInput("threshold ECDSA returned an invalid signature".to_owned())
    })?;
    for recovery_id in 0_u8..=1 {
        let recovery_id = RecoveryId::from_byte(recovery_id)
            .ok_or_else(|| CoreError::InvalidInput("invalid ECDSA recovery id".to_owned()))?;
        if let Ok(key) = VerifyingKey::recover_from_prehash(signing_hash, &signature, recovery_id) {
            if key.to_sec1_point(true).as_bytes() == expected_public_key {
                return Ok(recovery_id.to_byte());
            }
        }
    }
    Err(CoreError::InvalidInput(
        "threshold signature did not match the signer public key".to_owned(),
    ))
}

fn attestation_derivation_path(chain_id: u64) -> Vec<Vec<u8>> {
    vec![
        b"kokonut-attestation-v1".to_vec(),
        chain_id.to_be_bytes().to_vec(),
    ]
}

fn ethereum_address_from_sec1(public_key: &[u8]) -> ApiResult<String> {
    let key = k256::PublicKey::from_sec1_bytes(public_key).map_err(|_| {
        CoreError::InvalidInput("threshold ECDSA returned an invalid public key".to_owned())
    })?;
    let point = key.to_sec1_point(false);
    let bytes = point.as_bytes();
    if bytes.len() != 65 || bytes[0] != 4 {
        return Err(CoreError::InvalidInput(
            "threshold ECDSA public key was not uncompressed secp256k1".to_owned(),
        ));
    }
    let digest = keccak256(&bytes[1..]);
    Ok(format!("0x{}", encode_hex_bytes(&digest[12..])))
}

fn validate_rpc_url(url: &str) -> ApiResult<()> {
    let rest = url.strip_prefix("https://").ok_or_else(|| {
        CoreError::InvalidInput("rpc_url must use https:// and contain no credentials".to_owned())
    })?;
    if url.len() > MAX_RPC_URL_BYTES
        || url.trim() != url
        || url.chars().any(char::is_whitespace)
        || rest.is_empty()
        || rest.starts_with('/')
        || url.contains('@')
        || url.contains('?')
        || url.contains('#')
    {
        return Err(CoreError::InvalidInput(
            "rpc_url must be a bounded public https URL without userinfo, query or fragment"
                .to_owned(),
        ));
    }
    Ok(())
}

fn normalize_code_hash(value: &str, field: &str) -> ApiResult<String> {
    let bytes = decode_hex_bytes(value).map_err(attestation_error)?;
    if bytes.len() != 32 {
        return Err(CoreError::InvalidInput(format!(
            "{field} must be exactly 32 bytes"
        )));
    }
    Ok(encode_hex_bytes(&bytes))
}

fn normalize_evm_address(value: &str, field: &str) -> ApiResult<EvmAddress> {
    let address = EvmAddress::from_hex(value).map_err(attestation_error)?;
    if address.is_zero() {
        return Err(CoreError::InvalidInput(format!(
            "{field} must not be the zero address"
        )));
    }
    Ok(address)
}

fn build_attestation_chain_config(
    input: AttestationChainConfigInput,
) -> ApiResult<AttestationChainConfig> {
    if input.chain_id == 0 {
        return Err(CoreError::InvalidInput(
            "chain_id must be greater than zero".to_owned(),
        ));
    }
    if input.evm_rpc_canister == Principal::anonymous() {
        return Err(CoreError::InvalidInput(
            "evm_rpc_canister must not be anonymous".to_owned(),
        ));
    }
    validate_rpc_url(&input.rpc_url)?;
    let eas_address = normalize_evm_address(&input.eas_address, "eas_address")?;
    let schema_registry_address =
        normalize_evm_address(&input.schema_registry_address, "schema_registry_address")?;
    let resolver = normalize_evm_address(&input.resolver_address, "resolver_address")?;
    let resolver_owner = normalize_evm_address(&input.resolver_owner, "resolver_owner")?;
    let eas_code_hash = normalize_code_hash(&input.eas_code_hash, "eas_code_hash")?;
    let schema_registry_code_hash = normalize_code_hash(
        &input.schema_registry_code_hash,
        "schema_registry_code_hash",
    )?;
    let resolver_code_hash = normalize_code_hash(&input.resolver_code_hash, "resolver_code_hash")?;
    if input.required_confirmations == 0 || input.required_confirmations > 10_000 {
        return Err(CoreError::InvalidInput(
            "required_confirmations must be between 1 and 10000".to_owned(),
        ));
    }
    if !matches!(
        input.key_name.as_str(),
        "test_key_1" | "dfx_test_key" | "key_1"
    ) {
        return Err(CoreError::InvalidInput(
            "key_name must be test_key_1, dfx_test_key or key_1".to_owned(),
        ));
    }
    if input.production_mode && input.key_name != "key_1" {
        return Err(CoreError::InvalidInput(
            "production mode requires key_1".to_owned(),
        ));
    }
    Ok(AttestationChainConfig {
        chain_id: input.chain_id,
        rpc_url: input.rpc_url,
        evm_rpc_canister: input.evm_rpc_canister,
        eas_address: eas_address.to_hex(),
        schema_registry_address: schema_registry_address.to_hex(),
        resolver_address: resolver.to_hex(),
        resolver_owner: resolver_owner.to_hex(),
        schema_uid: metric_schema_uid(resolver).to_hex(),
        eas_code_hash,
        schema_registry_code_hash,
        resolver_code_hash,
        required_confirmations: input.required_confirmations,
        production_mode: input.production_mode,
        key_name: input.key_name,
        chain_verified: false,
        eas_code_verified: false,
        schema_registry_code_verified: false,
        resolver_code_verified: false,
        schema_verified: false,
        resolver_verified: false,
        verified: false,
        updated_at_ns: 0,
    })
}

fn rpc_services(config: &AttestationChainConfig) -> RpcServices {
    RpcServices::Custom {
        chain_id: config.chain_id,
        services: vec![RpcApi {
            url: config.rpc_url.clone(),
            headers: None,
        }],
    }
}

fn rpc_config() -> RpcConfig {
    RpcConfig {
        response_size_estimate: Some(EVM_RPC_RESPONSE_ESTIMATE),
        response_consensus: Some(ConsensusStrategy::Equality),
    }
}

fn json_rpc_request(method: &str, params: JsonValue) -> JsonValue {
    json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": method,
        "params": params,
    })
}

fn chain_id_request() -> JsonValue {
    json_rpc_request("eth_chainId", json!([]))
}

fn code_request(address: &str) -> JsonValue {
    json_rpc_request("eth_getCode", json!([address, "latest"]))
}

fn contract_call_request(to: &str, input: &str) -> JsonValue {
    json_rpc_request("eth_call", json!([{"to": to, "input": input}, "latest"]))
}

fn function_selector(signature: &str) -> [u8; 4] {
    let digest = keccak256(signature.as_bytes());
    [digest[0], digest[1], digest[2], digest[3]]
}

fn contract_calldata(signature: &str, args: &[[u8; 32]]) -> String {
    let mut data = function_selector(signature).to_vec();
    for arg in args {
        data.extend(arg);
    }
    format!("0x{}", encode_hex_bytes(&data))
}

fn schema_calldata(schema_uid: &SchemaUid) -> String {
    contract_calldata("getSchema(bytes32)", &[schema_uid.0])
}

fn owner_calldata() -> String {
    contract_calldata("owner()", &[])
}

fn parse_json_rpc_value(text: &str) -> ApiResult<JsonValue> {
    if text.len() > MAX_RPC_JSON_BYTES {
        return Err(CoreError::InvalidInput(
            "EVM RPC response exceeded the size limit".to_owned(),
        ));
    }
    let value: JsonValue = serde_json::from_str(text)
        .map_err(|_| CoreError::InvalidInput("EVM RPC response was not JSON".to_owned()))?;
    if value.get("id").and_then(JsonValue::as_u64) != Some(1) {
        return Err(CoreError::InvalidInput(
            "EVM RPC response id did not match the request".to_owned(),
        ));
    }
    if value.get("error").is_some_and(|error| !error.is_null()) {
        return Err(CoreError::InvalidInput(
            "EVM RPC returned a JSON-RPC error".to_owned(),
        ));
    }
    value
        .get("result")
        .cloned()
        .ok_or_else(|| CoreError::InvalidInput("EVM RPC response had no result".to_owned()))
}

async fn call_evm_rpc_value(
    config: &AttestationChainConfig,
    request: JsonValue,
) -> ApiResult<JsonValue> {
    let args = (
        rpc_services(config),
        Some(rpc_config()),
        request.to_string(),
    );
    let response = Call::bounded_wait(config.evm_rpc_canister, "multi_request")
        .with_args(&args)
        .with_cycles(EVM_RPC_READ_CYCLES)
        .change_timeout(EVM_RPC_TIMEOUT_SECONDS)
        .await
        .map_err(|_| CoreError::InvalidInput("EVM RPC call failed".to_owned()))?;
    let (result,): (MultiRpcResult<String>,) = response
        .candid_tuple()
        .map_err(|_| CoreError::InvalidInput("EVM RPC response was not decodable".to_owned()))?;
    match result {
        MultiRpcResult::Consistent(Ok(text)) => parse_json_rpc_value(&text),
        MultiRpcResult::Consistent(Err(_)) => Err(CoreError::InvalidInput(
            "EVM RPC returned a provider error".to_owned(),
        )),
        MultiRpcResult::Inconsistent(_) => Err(CoreError::InvalidInput(
            "EVM RPC providers returned inconsistent results".to_owned(),
        )),
    }
}

async fn call_evm_rpc_json(
    config: &AttestationChainConfig,
    request: JsonValue,
) -> ApiResult<String> {
    match call_evm_rpc_value(config, request).await? {
        JsonValue::String(result) => Ok(result),
        _ => Err(CoreError::InvalidInput(
            "EVM RPC result was not a string".to_owned(),
        )),
    }
}

fn parse_chain_id(value: &str) -> ApiResult<u64> {
    let value = value
        .strip_prefix("0x")
        .ok_or_else(|| CoreError::InvalidInput("chain id response was not hex".to_owned()))?;
    if value.is_empty() || value.len() > 16 {
        return Err(CoreError::InvalidInput(
            "chain id response was not a bounded uint64".to_owned(),
        ));
    }
    u64::from_str_radix(value, 16)
        .map_err(|_| CoreError::InvalidInput("chain id response was not hex".to_owned()))
}

async fn read_contract_code(config: &AttestationChainConfig, address: &str) -> ApiResult<Vec<u8>> {
    let result = call_evm_rpc_json(config, code_request(address)).await?;
    let code = decode_hex_bytes(&result).map_err(attestation_error)?;
    if code.is_empty() || code.len() > MAX_CONTRACT_CODE_BYTES {
        return Err(CoreError::InvalidInput(
            "contract code was empty or exceeded the size limit".to_owned(),
        ));
    }
    Ok(code)
}

fn word_u64(data: &[u8], word_index: usize) -> ApiResult<u64> {
    let start = word_index.checked_mul(32).ok_or(CoreError::StorageError)?;
    let end = start.checked_add(32).ok_or(CoreError::StorageError)?;
    let word = data.get(start..end).ok_or_else(|| {
        CoreError::InvalidInput("ABI response was shorter than expected".to_owned())
    })?;
    if word[..24].iter().any(|byte| *byte != 0) {
        return Err(CoreError::InvalidInput(
            "ABI word did not fit in uint64".to_owned(),
        ));
    }
    Ok(u64::from_be_bytes(
        word[24..].try_into().map_err(|_| CoreError::StorageError)?,
    ))
}

fn verify_schema_record(data: &[u8], config: &AttestationChainConfig) -> ApiResult<()> {
    if data.len() < 160 {
        return Err(CoreError::InvalidInput(
            "schema registry response was too short".to_owned(),
        ));
    }
    let expected_uid = SchemaUid::from_hex(&config.schema_uid).map_err(attestation_error)?;
    if data[..32] != expected_uid.0 {
        return Err(CoreError::InvalidInput(
            "schema registry returned a different UID".to_owned(),
        ));
    }
    let expected_resolver =
        EvmAddress::from_hex(&config.resolver_address).map_err(attestation_error)?;
    if data[32..44].iter().any(|byte| *byte != 0) || data[44..64] != expected_resolver.as_bytes() {
        return Err(CoreError::InvalidInput(
            "schema registry returned a different resolver".to_owned(),
        ));
    }
    if data[64..95].iter().any(|byte| *byte != 0) || data[95] != 1 {
        return Err(CoreError::InvalidInput(
            "schema registry returned a non-revocable schema".to_owned(),
        ));
    }
    let offset = usize::try_from(word_u64(data, 3)?).map_err(|_| CoreError::StorageError)?;
    if offset < 128 || !offset.is_multiple_of(32) {
        return Err(CoreError::InvalidInput(
            "schema registry returned an invalid string offset".to_owned(),
        ));
    }
    let length_index = offset / 32;
    let length =
        usize::try_from(word_u64(data, length_index)?).map_err(|_| CoreError::StorageError)?;
    let start = offset.checked_add(32).ok_or(CoreError::StorageError)?;
    let end = start.checked_add(length).ok_or(CoreError::StorageError)?;
    let schema = data.get(start..end).ok_or_else(|| {
        CoreError::InvalidInput("schema registry string exceeded the response".to_owned())
    })?;
    if schema != METRIC_SCHEMA_TEXT.as_bytes() {
        return Err(CoreError::InvalidInput(
            "schema registry returned different schema text".to_owned(),
        ));
    }
    Ok(())
}

fn verify_resolver_owner(data: &[u8], config: &AttestationChainConfig) -> ApiResult<()> {
    if data.len() < 32 || data[..12].iter().any(|byte| *byte != 0) {
        return Err(CoreError::InvalidInput(
            "resolver owner response was not an address".to_owned(),
        ));
    }
    let mut actual = [0_u8; 20];
    actual.copy_from_slice(&data[12..32]);
    let expected = EvmAddress::from_hex(&config.resolver_owner).map_err(attestation_error)?;
    if actual != expected.as_bytes() {
        return Err(CoreError::InvalidInput(
            "resolver owner did not match the configured owner".to_owned(),
        ));
    }
    Ok(())
}

fn allowed_attester_calldata(attester: &EvmAddress) -> String {
    let mut argument = [0_u8; 32];
    argument[12..].copy_from_slice(&attester.as_bytes());
    contract_calldata("allowedAttesters(address)", &[argument])
}

fn decode_abi_bool(data: &[u8]) -> ApiResult<bool> {
    if data.len() != 32 || data[..31].iter().any(|byte| *byte != 0) || data[31] > 1 {
        return Err(CoreError::InvalidInput(
            "resolver allowedAttesters response was not a boolean".to_owned(),
        ));
    }
    Ok(data[31] == 1)
}

fn load_matching_attestation_signer(
    config: &AttestationChainConfig,
) -> ApiResult<AttestationSignerState> {
    let state = load_attestation_signer_state()?.ok_or_else(|| {
        CoreError::InvalidInput("attestation signer has not been derived".to_owned())
    })?;
    if state.chain_id != config.chain_id
        || state.key_name != config.key_name
        || state.derivation_path != attestation_derivation_path(config.chain_id)
    {
        return Err(CoreError::InvalidInput(
            "cached attestation signer does not match the verified chain configuration".to_owned(),
        ));
    }
    Ok(state)
}

async fn verify_attestation_attester_status(
    config: &AttestationChainConfig,
) -> ApiResult<AttestationAttesterStatus> {
    let state = load_matching_attestation_signer(config)?;
    let signer = EvmAddress::from_hex(&state.address).map_err(attestation_error)?;
    let resolver_code = read_contract_code(config, &config.resolver_address).await?;
    if sha256_hex(&resolver_code) != config.resolver_code_hash {
        return Err(CoreError::InvalidInput(
            "resolver code hash did not match the configured hash".to_owned(),
        ));
    }
    let owner_result = call_evm_rpc_json(
        config,
        contract_call_request(&config.resolver_address, &owner_calldata()),
    )
    .await?;
    let owner_data = decode_hex_bytes(&owner_result).map_err(attestation_error)?;
    verify_resolver_owner(&owner_data, config)?;
    let allowed_result = call_evm_rpc_json(
        config,
        contract_call_request(
            &config.resolver_address,
            &allowed_attester_calldata(&signer),
        ),
    )
    .await?;
    let allowed_data = decode_hex_bytes(&allowed_result).map_err(attestation_error)?;
    Ok(AttestationAttesterStatus {
        chain_id: config.chain_id,
        resolver_address: config.resolver_address.clone(),
        signer_address: state.address,
        allowed: decode_abi_bool(&allowed_data)?,
    })
}

async fn require_allowed_attestation_signer(
    config: &AttestationChainConfig,
    signer_address: &str,
) -> ApiResult<AttestationAttesterStatus> {
    let status = verify_attestation_attester_status(config).await?;
    if !hex_eq(&status.signer_address, signer_address) {
        return Err(CoreError::InvalidInput(
            "cached attestation signer does not match the signing transaction".to_owned(),
        ));
    }
    if !status.allowed {
        return Err(CoreError::InvalidInput(
            "attestation signer is not an allowed resolver attester".to_owned(),
        ));
    }
    Ok(status)
}

fn validate_metric_period(
    period_start_ns: Option<u64>,
    period_end_ns: Option<u64>,
) -> ApiResult<()> {
    if period_start_ns == Some(0) || period_end_ns == Some(0) {
        return Err(CoreError::InvalidInput(
            "metric period timestamps must be greater than zero".to_owned(),
        ));
    }
    if let (Some(start), Some(end)) = (period_start_ns, period_end_ns) {
        if start > end {
            return Err(CoreError::InvalidInput(
                "metric period start must not be after its end".to_owned(),
            ));
        }
    }
    Ok(())
}

fn normalize_metric_summary(
    public_consent: bool,
    public_summary: Option<String>,
) -> ApiResult<Option<String>> {
    let summary = match public_summary {
        None => None,
        Some(summary) => {
            let summary = summary.trim().to_owned();
            if summary.is_empty() {
                return Err(CoreError::InvalidInput(
                    "public_summary must not be empty".to_owned(),
                ));
            }
            if summary.len() > MAX_PUBLIC_SUMMARY_BYTES {
                return Err(CoreError::InvalidInput(
                    "public_summary is too long".to_owned(),
                ));
            }
            Some(summary)
        }
    };
    if public_consent && summary.is_none() {
        return Err(CoreError::InvalidInput(
            "public consent requires a public summary".to_owned(),
        ));
    }
    Ok(summary)
}

fn push_metric_digest_field(bytes: &mut Vec<u8>, value: &str) {
    bytes.extend((value.len() as u64).to_be_bytes());
    bytes.extend(value.as_bytes());
}

fn metric_request_digest(
    request: &MetricComputationRequest,
    public_summary: Option<&str>,
    input_digest: &str,
) -> String {
    let mut bytes = b"kokonut-metric-computation-v1".to_vec();
    for value in [
        &request.organization_id,
        &request.location_id,
        &request.metric_key,
    ] {
        push_metric_digest_field(&mut bytes, value);
    }
    bytes.extend(request.formula_version.to_be_bytes());
    for period in [request.period_start_ns, request.period_end_ns] {
        match period {
            Some(value) => {
                bytes.push(1);
                bytes.extend(value.to_be_bytes());
            }
            None => bytes.push(0),
        }
    }
    push_metric_digest_field(&mut bytes, input_digest);
    bytes.push(u8::from(request.public_consent));
    match public_summary {
        Some(summary) => {
            bytes.push(1);
            push_metric_digest_field(&mut bytes, summary);
        }
        None => bytes.push(0),
    }
    sha256_hex(&bytes)
}

/// Controller-only formula registration. The definition must match the closed
/// Rust formula registry; a caller cannot register an arbitrary formula.
#[update]
fn register_metric_definition(definition: MetricDefinition) -> ApiResult<MetricDefinition> {
    let caller = authenticated_caller()?;
    if !ic_cdk::api::is_controller(&caller) {
        return Err(CoreError::NotFound);
    }
    let spec = formula_spec(&definition.metric_key, definition.version)
        .ok_or_else(|| CoreError::InvalidInput("unknown metric formula or version".to_owned()))?;
    if definition.formula != spec.formula
        || definition.unit != spec.unit
        || definition.scale != spec.scale
        || !definition.active
    {
        return Err(CoreError::InvalidInput(
            "metric definition does not match the registered formula".to_owned(),
        ));
    }
    if definition.display_name.trim().is_empty() || definition.display_name.len() > MAX_NAME_BYTES {
        return Err(CoreError::InvalidInput(
            "metric display name must be non-empty and bounded".to_owned(),
        ));
    }
    let key = metric_definition_key(&definition.metric_key, definition.version);
    if let Some(bytes) = record_map_get(&METRIC_DEFINITIONS, &key) {
        let existing: MetricDefinition = decode(&bytes.0)?;
        if existing == definition {
            return Ok(existing);
        }
        return Err(CoreError::AlreadyExists);
    }
    let bytes = encode_record(&definition)?;
    record_map_put(&METRIC_DEFINITIONS, key, bytes);
    Ok(definition)
}

#[query]
fn list_metric_definitions() -> ApiResult<Vec<MetricDefinition>> {
    let entries: Vec<StableBytes> = METRIC_DEFINITIONS.with(|definitions| {
        definitions
            .borrow()
            .iter()
            .map(|entry| entry.value().clone())
            .collect()
    });
    entries
        .into_iter()
        .map(|bytes| decode::<MetricDefinition>(&bytes.0))
        .collect()
}

/// Compute one draft metric value. Computation never verifies. The caller
/// supplies a typed source snapshot; the kernel validates and evaluates it,
/// and the canister records the run, the value, the receipt and the audit event
/// in one update.
#[update]
fn compute_metric(
    request: MetricComputationRequest,
    idempotency_key: String,
) -> ApiResult<MetricValue> {
    #[cfg(feature = "budget-instrumentation")]
    let budget_instructions = ic_cdk::api::performance_counter(0);
    #[cfg(feature = "budget-instrumentation")]
    let budget_stable_pages = ic_cdk::api::stable_size();
    let caller = authenticated_update_caller(&idempotency_key)?;
    require_capability(caller, &request.organization_id, Capability::ManageRegistry)?;
    let location_bytes = LOCATIONS
        .with(|locations| {
            locations.borrow().get(&location_key(
                &request.organization_id,
                &request.location_id,
            ))
        })
        .ok_or(CoreError::NotFound)?;
    let _location: Location = decode(&location_bytes.0)?;
    validate_metric_period(request.period_start_ns, request.period_end_ns)?;
    let public_summary =
        normalize_metric_summary(request.public_consent, request.public_summary.clone())?;
    let definition = load_metric_definition(&request.metric_key, request.formula_version)?;
    if !definition.active {
        return Err(CoreError::InvalidInput(
            "metric formula is inactive".to_owned(),
        ));
    }

    let now = api::time();
    let run = compute_metric_kernel(
        &request.metric_key,
        request.formula_version,
        request.input.clone(),
        now,
    )
    .map_err(metric_error)?;
    let input_digest = run.value.input_digest.clone();
    let request_digest = metric_request_digest(&request, public_summary.as_deref(), &input_digest);
    let receipt_key = receipt_key("metric_compute", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: MetricComputationReceipt = decode(&bytes.0)?;
        if receipt.request_digest != request_digest {
            return Err(CoreError::IdempotencyConflict);
        }
        return load_metric_value(&request.organization_id, &receipt.value_id);
    }

    let current = METRIC_VALUE_COUNTER.with(|counter| *counter.borrow().get());
    let next = current.checked_add(1).ok_or(CoreError::StorageError)?;
    let value_id = format!("metric-{current:016x}");
    let computed = run.value.clone();
    let metric_value = MetricValue {
        id: value_id.clone(),
        organization_id: request.organization_id.clone(),
        location_id: request.location_id.clone(),
        metric_key: request.metric_key.clone(),
        formula_version: request.formula_version,
        input: request.input.clone(),
        input_digest,
        value: computed.value,
        unit: computed.unit,
        scale: computed.scale,
        period_start_ns: request.period_start_ns,
        period_end_ns: request.period_end_ns,
        public_consent: request.public_consent,
        public_summary,
        computed_by: caller,
        computed_at_ns: now,
        status: MetricValueStatus::Draft,
        reviewed_by: None,
        reviewed_at_ns: None,
        review_reason: None,
    };
    let run_record = MetricRunRecord {
        value_id: value_id.clone(),
        organization_id: request.organization_id.clone(),
        location_id: request.location_id.clone(),
        computed_by: caller,
        run,
    };
    let receipt = MetricComputationReceipt {
        request_digest,
        value_id: value_id.clone(),
    };
    let sequence = AUDIT_COUNTER.with(|counter| *counter.borrow().get());
    let next_sequence = sequence.checked_add(1).ok_or(CoreError::StorageError)?;
    let audit = kokonut_identity::AuditEvent {
        sequence,
        actor: caller,
        action: "metric_computed".to_owned(),
        subject: AuditSubject::metric_value(metric_value_key(&request.organization_id, &value_id)),
        occurred_at_ns: now,
    };
    let value_bytes = encode_record(&metric_value)?;
    let run_bytes = encode_record(&run_record)?;
    let receipt_bytes = encode_record(&receipt)?;
    let audit_bytes = encode_record(&audit)?;

    METRIC_VALUE_COUNTER.with(|counter| counter.borrow_mut().set(next));
    record_map_put(
        &METRIC_VALUES,
        metric_value_key(&request.organization_id, &value_id),
        value_bytes,
    );
    record_map_put(
        &METRIC_RUNS,
        metric_value_key(&request.organization_id, &value_id),
        run_bytes,
    );
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    AUDIT_COUNTER.with(|counter| counter.borrow_mut().set(next_sequence));
    AUDIT_EVENTS.with(|events| {
        events
            .borrow_mut()
            .insert(audit_key(sequence), StableBytes(audit_bytes));
    });
    #[cfg(feature = "budget-instrumentation")]
    ic_cdk::println!(
        "metric_budget compute instructions={} stable_pages_before={} stable_pages_after={}",
        ic_cdk::api::performance_counter(0).saturating_sub(budget_instructions),
        budget_stable_pages,
        ic_cdk::api::stable_size()
    );
    Ok(metric_value)
}

#[update]
fn get_my_metric_value(organization_id: String, value_id: String) -> ApiResult<MetricValue> {
    let caller = authenticated_caller()?;
    require_capability(caller, &organization_id, Capability::ReadRegistry)?;
    load_metric_value(&organization_id, &value_id)
}

#[update]
fn list_my_metric_values(
    organization_id: String,
    after_value_id: Option<String>,
    limit: Option<u16>,
) -> ApiResult<MetricValuePage> {
    let caller = authenticated_caller()?;
    let limit = resolve_page_limit(limit)?;
    require_capability(caller, &organization_id, Capability::ReadRegistry)?;

    let prefix = format!("{organization_id}/");
    let start = match after_value_id {
        Some(id) => RangeBound::Excluded(metric_value_key(&organization_id, &id)),
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = METRIC_VALUES.with(|values| {
        values
            .borrow()
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<MetricValue>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_value_id = if has_more {
        entries.last().map(|value| value.id.clone())
    } else {
        None
    };
    Ok(MetricValuePage {
        entries,
        next_after_value_id,
        scanned,
    })
}

/// Analytics reporting source: one bounded filtered snapshot of verified
/// metric values (first 512 organization metric values, location/period/status
/// filtered), serialized as pipe-delimited fixed metadata fields for the
/// configured Analytics integration canister on behalf of the authenticated
/// report requester.
#[update]
fn analytics_metric_values_summary(
    organization_id: String,
    location_id: String,
    period_start_ns: Option<u64>,
    period_end_ns: Option<u64>,
    principal: Principal,
) -> ApiResult<Vec<String>> {
    let (organization_id, location_id) = analytics_summary_source_scope(
        &organization_id,
        &location_id,
        period_start_ns,
        period_end_ns,
        principal,
    )?;
    let prefix = format!("{organization_id}/");
    METRIC_VALUES.with(|values| {
        let mut rows = Vec::new();
        for entry in values
            .borrow()
            .range((RangeBound::Included(prefix.clone()), RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(512)
        {
            let metric = decode::<MetricValue>(&entry.value().0)?;
            if metric.location_id == location_id
                && metric.status == MetricValueStatus::Verified
                && period_start_ns
                    .is_none_or(|start| metric.period_end_ns.is_none_or(|end| end >= start))
                && period_end_ns
                    .is_none_or(|end| metric.period_start_ns.is_none_or(|start| start <= end))
            {
                rows.push(format!(
                    "{}|{}|{}|{}|{}|{}|{}|{}|{}",
                    metric.id,
                    metric.metric_key,
                    metric.formula_version,
                    metric
                        .value
                        .map(|value| value.to_string())
                        .unwrap_or_default(),
                    metric.unit.as_str(),
                    metric.scale,
                    metric
                        .period_start_ns
                        .map(|value| value.to_string())
                        .unwrap_or_default(),
                    metric
                        .period_end_ns
                        .map(|value| value.to_string())
                        .unwrap_or_default(),
                    metric.input_digest
                ));
            }
        }
        Ok(rows)
    })
}

fn analytics_summary_source_scope(
    organization_id: &str,
    location_id: &str,
    period_start_ns: Option<u64>,
    period_end_ns: Option<u64>,
    principal: Principal,
) -> ApiResult<(String, String)> {
    integration_canister_caller(IntegrationDomain::Analytics)?;
    reject_registered_agent(principal)?;
    let organization_id = checked_inventory_id(organization_id, "organization_id")?;
    let location_id = checked_inventory_id(location_id, "location_id")?;
    if let (Some(start), Some(end)) = (period_start_ns, period_end_ns) {
        if start > end {
            return Err(CoreError::InvalidInput(
                "period_start must not exceed period_end".to_owned(),
            ));
        }
    }
    let role = authorized_membership_role(&organization_id, &location_id, principal)?;
    if !role_grants(role, Capability::ReadRegistry) {
        return Err(CoreError::NotFound);
    }
    Ok((organization_id, location_id))
}

/// Independent verification of a computed metric. The computer cannot verify
/// its own value, and a reviewer must hold ReviewEvidence for the
/// organization. Exact replays return the stored value; a changed reason or
/// target under the same key is an idempotency conflict.
#[update]
fn verify_metric_value(
    organization_id: String,
    value_id: String,
    reason: String,
    idempotency_key: String,
) -> ApiResult<MetricValue> {
    #[cfg(feature = "budget-instrumentation")]
    let budget_instructions = ic_cdk::api::performance_counter(0);
    let caller = authenticated_update_caller(&idempotency_key)?;
    let reason = validate_review_reason(&reason)
        .map_err(|error| CoreError::InvalidInput(error.message()))?;
    require_capability(caller, &organization_id, Capability::ReviewEvidence)?;
    let mut metric_value = load_metric_value(&organization_id, &value_id)?;
    if metric_value.computed_by == caller {
        return Err(CoreError::InvalidInput(
            "the computer cannot verify its own metric value".to_owned(),
        ));
    }

    let receipt_key = receipt_key("metric_verify", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: MetricReviewReceipt = decode(&bytes.0)?;
        if receipt.value_id != value_id || receipt.reason != reason {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(metric_value);
    }
    if metric_value.status != MetricValueStatus::Draft {
        return Err(CoreError::InvalidInput(
            "metric value is already verified".to_owned(),
        ));
    }

    let now = api::time();
    metric_value.status = MetricValueStatus::Verified;
    metric_value.reviewed_by = Some(caller);
    metric_value.reviewed_at_ns = Some(now);
    metric_value.review_reason = Some(reason.clone());
    let receipt = MetricReviewReceipt {
        value_id: value_id.clone(),
        reason,
    };
    let sequence = AUDIT_COUNTER.with(|counter| *counter.borrow().get());
    let next_sequence = sequence.checked_add(1).ok_or(CoreError::StorageError)?;
    let audit = kokonut_identity::AuditEvent {
        sequence,
        actor: caller,
        action: "metric_verified".to_owned(),
        subject: AuditSubject::metric_value(metric_value_key(&organization_id, &value_id)),
        occurred_at_ns: now,
    };
    let value_bytes = encode_record(&metric_value)?;
    let receipt_bytes = encode_record(&receipt)?;
    let audit_bytes = encode_record(&audit)?;

    record_map_put(
        &METRIC_VALUES,
        metric_value_key(&organization_id, &value_id),
        value_bytes,
    );
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    AUDIT_COUNTER.with(|counter| counter.borrow_mut().set(next_sequence));
    AUDIT_EVENTS.with(|events| {
        events
            .borrow_mut()
            .insert(audit_key(sequence), StableBytes(audit_bytes));
    });
    #[cfg(feature = "budget-instrumentation")]
    ic_cdk::println!(
        "metric_budget verify instructions={}",
        ic_cdk::api::performance_counter(0).saturating_sub(budget_instructions)
    );
    Ok(metric_value)
}

#[update]
fn reject_metric_value(
    organization_id: String,
    value_id: String,
    reason: String,
    idempotency_key: String,
) -> ApiResult<MetricValue> {
    #[cfg(feature = "budget-instrumentation")]
    let phase6_instructions_before = phase6_instructions_before();
    #[cfg(feature = "budget-instrumentation")]
    let phase6_stable_pages_before = phase6_stable_pages_before();

    let caller = authenticated_human_update_caller(&idempotency_key)?;
    let reason = validate_review_reason(&reason)
        .map_err(|error| CoreError::InvalidInput(error.message()))?;
    require_capability(caller, &organization_id, Capability::ReviewEvidence)?;
    let mut metric_value = load_metric_value(&organization_id, &value_id)?;
    if metric_value.computed_by == caller {
        return Err(CoreError::InvalidInput(
            "the computer cannot reject its own metric value".to_owned(),
        ));
    }
    let receipt_key = receipt_key("metric_reject", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: MetricReviewReceipt = decode(&bytes.0)?;
        if receipt.value_id != value_id || receipt.reason != reason {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(metric_value);
    }
    if metric_value.status != MetricValueStatus::Draft {
        return Err(CoreError::InvalidInput(
            "metric value is no longer Draft".to_owned(),
        ));
    }
    let now = api::time();
    metric_value.status = MetricValueStatus::Rejected;
    metric_value.reviewed_by = Some(caller);
    metric_value.reviewed_at_ns = Some(now);
    metric_value.review_reason = Some(reason.clone());
    let value_bytes = encode_record(&metric_value)?;
    let receipt_bytes = encode_record(&MetricReviewReceipt {
        value_id: value_id.clone(),
        reason,
    })?;
    record_map_put(
        &METRIC_VALUES,
        metric_value_key(&organization_id, &value_id),
        value_bytes,
    );
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "metric_rejected",
        AuditSubject::metric_value(metric_value_key(&organization_id, &value_id)),
        now,
    )?;
    #[cfg(feature = "budget-instrumentation")]
    phase6_budget(
        "metric_reject",
        phase6_instructions_before,
        phase6_stable_pages_before,
    );

    Ok(metric_value)
}

/// Public metric projection. Draft, non-consented and summary-less records are
/// indistinguishable from missing records.
#[query]
fn get_public_metric_value(
    organization_id: String,
    value_id: String,
) -> ApiResult<PublicMetricValue> {
    let metric_value = load_metric_value(&organization_id, &value_id)?;
    if metric_value.status != MetricValueStatus::Verified
        || !metric_value.public_consent
        || metric_value.reviewed_by.is_none()
    {
        return Err(CoreError::NotFound);
    }
    let public_summary = metric_value
        .public_summary
        .filter(|summary| !summary.trim().is_empty())
        .ok_or(CoreError::NotFound)?;
    let reviewed_at_ns = metric_value.reviewed_at_ns.ok_or(CoreError::NotFound)?;
    Ok(PublicMetricValue {
        metric_key: metric_value.metric_key,
        formula_version: metric_value.formula_version,
        value: metric_value.value,
        unit: metric_value.unit,
        scale: metric_value.scale,
        period_start_ns: metric_value.period_start_ns,
        period_end_ns: metric_value.period_end_ns,
        input_digest: metric_value.input_digest,
        public_summary,
        reviewed_at_ns,
    })
}

/// Approve one verified public metric for a specific chain/schema context.
///
/// The intent id is content-addressed by the claim digest, so a second request
/// for the same metric and context returns the existing intent even under a
/// different idempotency key. This prevents a caller from creating two
/// independent attestation paths for one approved claim by accident.
#[update]
fn request_metric_attestation(
    request: MetricAttestationRequest,
    idempotency_key: String,
) -> ApiResult<MetricAttestationIntent> {
    #[cfg(feature = "budget-instrumentation")]
    let budget_instructions = ic_cdk::api::performance_counter(0);
    #[cfg(feature = "budget-instrumentation")]
    let budget_stable_pages = ic_cdk::api::stable_size();
    let caller = authenticated_update_caller(&idempotency_key)?;
    require_capability(
        caller,
        &request.organization_id,
        Capability::PublishAttestation,
    )?;

    let metric = load_metric_value(&request.organization_id, &request.value_id)?;
    if metric.status != MetricValueStatus::Verified {
        return Err(CoreError::InvalidInput(
            "only a verified metric can be attested".to_owned(),
        ));
    }
    let reviewed_by = metric.reviewed_by.ok_or_else(|| {
        CoreError::InvalidInput("a verified metric must have a reviewer".to_owned())
    })?;
    if reviewed_by == caller {
        return Err(CoreError::InvalidInput(
            "the metric reviewer cannot publish the same value".to_owned(),
        ));
    }
    if !metric.public_consent {
        return Err(CoreError::InvalidInput("metric is not public".to_owned()));
    }
    let period_start_ns = metric.period_start_ns.ok_or_else(|| {
        CoreError::InvalidInput("metric period start is required for attestation".to_owned())
    })?;
    let period_end_ns = metric.period_end_ns.ok_or_else(|| {
        CoreError::InvalidInput("metric period end is required for attestation".to_owned())
    })?;
    let value = metric.value.ok_or_else(|| {
        CoreError::InvalidInput("a null metric value cannot be attested".to_owned())
    })?;
    let reviewed_at_ns = metric.reviewed_at_ns.ok_or_else(|| {
        CoreError::InvalidInput("a verified metric must have a review timestamp".to_owned())
    })?;
    let public_summary = metric.public_summary.clone().ok_or_else(|| {
        CoreError::InvalidInput("metric public summary is required for attestation".to_owned())
    })?;

    // The metric's location must exist in the same organization. The key is
    // scoped, so a location id from another tenant is simply absent.
    let location_key = location_key(&request.organization_id, &metric.location_id);
    if record_map_get(&LOCATIONS, &location_key).is_none() {
        return Err(CoreError::NotFound);
    }

    let eas_address = EvmAddress::from_hex(&request.eas_address).map_err(attestation_error)?;
    let resolver = EvmAddress::from_hex(&request.resolver_address).map_err(attestation_error)?;
    let context = AttestationContext::new(request.chain_id, eas_address, resolver)
        .map_err(attestation_error)?;
    let claim = EligibleMetricClaim::new(MetricClaimInput {
        organization_id: metric.organization_id.clone(),
        location_id: metric.location_id.clone(),
        value_id: metric.id.clone(),
        metric_key: metric.metric_key.clone(),
        formula_version: metric.formula_version,
        value,
        unit: metric.unit,
        scale: metric.scale,
        period_start_ns,
        period_end_ns,
        input_digest: metric.input_digest.clone(),
        public_summary,
        reviewed_at_ns,
    })
    .map_err(attestation_error)?;
    let prepared = PreparedMetricAttestation::new(claim, context).map_err(attestation_error)?;
    let claim_digest = prepared.claim_digest().to_hex();
    let request_digest = format!("metric-attestation-request-v1:{claim_digest}");
    let receipt_key = receipt_key("attestation_request", caller, &idempotency_key);

    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: MetricAttestationReceipt = decode(&bytes.0)?;
        if receipt.request_digest != request_digest {
            return Err(CoreError::IdempotencyConflict);
        }
        return load_attestation_intent(&request.organization_id, &receipt.intent_id);
    }

    let intent_id = format!("attestation-{claim_digest}");
    let intent_key = attestation_intent_key(&request.organization_id, &intent_id);
    let receipt = MetricAttestationReceipt {
        request_digest,
        intent_id: intent_id.clone(),
    };
    let receipt_bytes = encode_record(&receipt)?;

    if let Some(bytes) = record_map_get(&ATTESTATION_INTENTS, &intent_key) {
        let existing: MetricAttestationIntent = decode(&bytes.0)?;
        insert_idempotency_receipt(receipt_key, receipt_bytes);
        return Ok(existing);
    }

    let context = prepared.context();
    let claim = prepared.claim();
    let now = api::time();
    let intent = MetricAttestationIntent {
        id: intent_id,
        organization_id: claim.organization_id().to_owned(),
        location_id: claim.location_id().to_owned(),
        value_id: claim.value_id().to_owned(),
        metric_key: claim.metric_key().to_owned(),
        formula_version: claim.formula_version(),
        value: claim.value(),
        unit: claim.unit(),
        scale: claim.scale(),
        period_start_ns: claim.period_start_ns(),
        period_end_ns: claim.period_end_ns(),
        input_digest: claim.input_digest_hex(),
        public_summary: claim.public_summary().to_owned(),
        reviewed_by,
        reviewed_at_ns: claim.reviewed_at_ns(),
        publisher: caller,
        chain_id: context.chain_id(),
        eas_address: context.eas_address().to_hex(),
        resolver_address: context.resolver().to_hex(),
        schema_uid: context.schema_uid().to_hex(),
        claim_digest: prepared.claim_digest().to_hex(),
        eas_data: prepared.eas_data().to_vec(),
        status: AttestationIntentStatus::Approved,
        created_at_ns: now,
    };
    let intent_bytes = encode_record(&intent)?;

    ATTESTATION_INTENTS.with(|intents| {
        intents
            .borrow_mut()
            .insert(intent_key, StableBytes(intent_bytes));
    });
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "attestation_intent_approved",
        AuditSubject::attestation_intent(attestation_intent_key(
            &request.organization_id,
            &intent.id,
        )),
        now,
    )?;
    #[cfg(feature = "budget-instrumentation")]
    ic_cdk::println!(
        "attestation_budget request instructions={} stable_pages_before={} stable_pages_after={}",
        ic_cdk::api::performance_counter(0).saturating_sub(budget_instructions),
        budget_stable_pages,
        ic_cdk::api::stable_size()
    );
    Ok(intent)
}

#[update]
fn get_my_attestation_intent(
    organization_id: String,
    intent_id: String,
) -> ApiResult<MetricAttestationIntent> {
    let caller = authenticated_caller()?;
    require_capability(caller, &organization_id, Capability::ReadRegistry)?;
    load_attestation_intent(&organization_id, &intent_id)
}

#[update]
fn list_my_attestation_intents(
    organization_id: String,
    after_intent_id: Option<String>,
    limit: Option<u16>,
) -> ApiResult<MetricAttestationIntentPage> {
    let caller = authenticated_caller()?;
    let limit = resolve_page_limit(limit)?;
    require_capability(caller, &organization_id, Capability::ReadRegistry)?;

    let prefix = format!("{organization_id}/");
    let start = match after_intent_id {
        Some(id) => RangeBound::Excluded(attestation_intent_key(&organization_id, &id)),
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = ATTESTATION_INTENTS.with(|intents| {
        intents
            .borrow()
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<MetricAttestationIntent>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_intent_id = if has_more {
        entries.last().map(|intent| intent.id.clone())
    } else {
        None
    };
    Ok(MetricAttestationIntentPage {
        entries,
        next_after_intent_id,
        scanned,
    })
}

/// Controller-only configuration for the Celo EVM RPC read path. The URL must
/// be a public HTTPS endpoint; canister state is replicated, so credentialed
/// URLs, headers and API keys are not accepted.
#[update]
fn configure_attestation_chain(
    input: AttestationChainConfigInput,
) -> ApiResult<AttestationChainConfig> {
    let caller = authenticated_caller()?;
    if !ic_cdk::api::is_controller(&caller) {
        return Err(CoreError::NotFound);
    }
    let mut config = build_attestation_chain_config(input)?;
    config.updated_at_ns = api::time();
    store_attestation_chain_config(&config)?;
    Ok(config)
}

/// The configuration and its verification status are public and contain no
/// secret material. Verification itself is controller-only.
#[query]
fn get_attestation_chain_config() -> ApiResult<AttestationChainConfig> {
    load_attestation_chain_config()
}

/// Read-only Chain Fusion verification. It checks the chain ID, contract code
/// hashes, EAS schema record and resolver owner. It never signs or submits a
/// transaction. Any failure leaves the stored configuration unverified.
#[update]
async fn verify_attestation_chain() -> ApiResult<AttestationChainConfig> {
    let caller = authenticated_caller()?;
    if !ic_cdk::api::is_controller(&caller) {
        return Err(CoreError::NotFound);
    }
    let mut config = load_attestation_chain_config()?;
    if config.verified {
        return Ok(config);
    }

    let chain_id = parse_chain_id(&call_evm_rpc_json(&config, chain_id_request()).await?)?;
    if chain_id != config.chain_id {
        return Err(CoreError::InvalidInput(format!(
            "chain id mismatch: expected {}, got {chain_id}",
            config.chain_id
        )));
    }

    let eas_code = read_contract_code(&config, &config.eas_address).await?;
    if sha256_hex(&eas_code) != config.eas_code_hash {
        return Err(CoreError::InvalidInput(
            "EAS code hash did not match the configured hash".to_owned(),
        ));
    }
    let registry_code = read_contract_code(&config, &config.schema_registry_address).await?;
    if sha256_hex(&registry_code) != config.schema_registry_code_hash {
        return Err(CoreError::InvalidInput(
            "schema registry code hash did not match the configured hash".to_owned(),
        ));
    }
    let resolver_code = read_contract_code(&config, &config.resolver_address).await?;
    if sha256_hex(&resolver_code) != config.resolver_code_hash {
        return Err(CoreError::InvalidInput(
            "resolver code hash did not match the configured hash".to_owned(),
        ));
    }

    let schema_uid = SchemaUid::from_hex(&config.schema_uid).map_err(attestation_error)?;
    let schema_input = schema_calldata(&schema_uid);
    let schema_result = call_evm_rpc_json(
        &config,
        contract_call_request(&config.schema_registry_address, &schema_input),
    )
    .await?;
    let schema_data = decode_hex_bytes(&schema_result).map_err(attestation_error)?;
    verify_schema_record(&schema_data, &config)?;

    let owner_input = owner_calldata();
    let owner_result = call_evm_rpc_json(
        &config,
        contract_call_request(&config.resolver_address, &owner_input),
    )
    .await?;
    let owner_data = decode_hex_bytes(&owner_result).map_err(attestation_error)?;
    verify_resolver_owner(&owner_data, &config)?;

    config.chain_verified = true;
    config.eas_code_verified = true;
    config.schema_registry_code_verified = true;
    config.resolver_code_verified = true;
    config.schema_verified = true;
    config.resolver_verified = true;
    config.verified = true;
    config.updated_at_ns = api::time();
    store_attestation_chain_config(&config)?;
    Ok(config)
}

/// Controller-only read-only status of the cached threshold-ECDSA signer's
/// resolver authorization. It performs bounded EVM RPC reads for the resolver
/// code hash, resolver owner and `allowedAttesters(signer)`, and performs no
/// transaction, signing or persistent state mutation.
#[update]
async fn verify_attestation_attester() -> ApiResult<AttestationAttesterStatus> {
    let caller = authenticated_caller()?;
    if !ic_cdk::api::is_controller(&caller) {
        return Err(CoreError::NotFound);
    }
    let config = load_attestation_chain_config()?;
    if !config.verified {
        return Err(CoreError::InvalidInput(
            "attestation chain is not verified".to_owned(),
        ));
    }
    verify_attestation_attester_status(&config).await
}

/// Return the canister's threshold-ECDSA attestation signer, deriving and
/// caching it on first use. The derivation path is fixed by the canister and
/// the configured chain; callers cannot choose a key name or path.
#[update]
async fn get_attestation_signer() -> ApiResult<AttestationSignerView> {
    let caller = authenticated_caller()?;
    if !ic_cdk::api::is_controller(&caller) {
        return Err(CoreError::NotFound);
    }
    let config = load_attestation_chain_config()?;
    if !config.verified {
        return Err(CoreError::InvalidInput(
            "attestation chain is not verified".to_owned(),
        ));
    }
    let derivation_path = attestation_derivation_path(config.chain_id);
    if let Some(state) = load_attestation_signer_state()? {
        if state.chain_id == config.chain_id
            && state.key_name == config.key_name
            && state.derivation_path == derivation_path
        {
            return Ok(state.view());
        }
        if state.pending_intent_id.is_some() {
            return Err(CoreError::InvalidInput(
                "the current signer has a pending attestation transaction".to_owned(),
            ));
        }
    }

    let key_id = EcdsaKeyId {
        curve: EcdsaCurve::Secp256k1,
        name: config.key_name.clone(),
    };
    let result = ecdsa_public_key(&EcdsaPublicKeyArgs {
        canister_id: None,
        derivation_path: derivation_path.clone(),
        key_id,
    })
    .await
    .map_err(|_| {
        CoreError::InvalidInput("threshold ECDSA public key derivation failed".to_owned())
    })?;
    let address = ethereum_address_from_sec1(&result.public_key)?;
    let state = AttestationSignerState {
        chain_id: config.chain_id,
        key_name: config.key_name,
        derivation_path,
        public_key: result.public_key,
        address,
        pending_intent_id: None,
        updated_at_ns: api::time(),
    };
    store_attestation_signer_state(&state)?;
    Ok(state.view())
}

/// Sign the exact EIP-1559 transaction for an approved intent. This method
/// does not broadcast. It requires a verified chain config, derives the
/// canister-controlled signer, reads the pending nonce, signs the transaction
/// hash through the management canister and persists the exact signed bytes
/// before returning.
#[update]
async fn sign_attestation_intent(
    request: AttestationSigningRequest,
) -> ApiResult<SignedAttestationTransaction> {
    #[cfg(feature = "budget-instrumentation")]
    let budget_instructions = ic_cdk::api::performance_counter(0);
    #[cfg(feature = "budget-instrumentation")]
    let budget_stable_pages = ic_cdk::api::stable_size();
    let caller = authenticated_caller()?;
    if !ic_cdk::api::is_controller(&caller) {
        return Err(CoreError::NotFound);
    }
    let existing =
        load_signed_attestation_transaction(&request.organization_id, &request.intent_id)?;
    let intent = load_attestation_intent(&request.organization_id, &request.intent_id)?;
    let config = load_attestation_chain_config()?;
    if !config.verified {
        return Err(CoreError::InvalidInput(
            "attestation chain is not verified".to_owned(),
        ));
    }
    if intent.chain_id != config.chain_id
        || intent.eas_address != config.eas_address
        || intent.resolver_address != config.resolver_address
        || intent.schema_uid != config.schema_uid
    {
        return Err(CoreError::InvalidInput(
            "attestation intent does not match the verified chain configuration".to_owned(),
        ));
    }
    if let Some(existing) = existing {
        // Replaying an existing signature never derives or replaces the cached
        // signer; a missing or mismatched cached signer fails closed.
        let signer = load_matching_attestation_signer(&config)?;
        if let Some(pending) = signer.pending_intent_id.as_deref() {
            if pending != intent.id {
                return Err(CoreError::InvalidInput(
                    "another attestation transaction is awaiting submission".to_owned(),
                ));
            }
        }
        if !hex_eq(&existing.signer_address, &signer.address) {
            return Err(CoreError::InvalidInput(
                "signed transaction signer does not match the cached attestation signer".to_owned(),
            ));
        }
        require_allowed_attestation_signer(&config, &existing.signer_address).await?;
        return Ok(existing);
    }
    if intent.status != AttestationIntentStatus::Approved {
        return Err(CoreError::InvalidInput(
            "attestation intent is not awaiting signature".to_owned(),
        ));
    }
    let signer = get_attestation_signer().await?;
    if let Some(pending) = signer.pending_intent_id.as_deref() {
        if pending != intent.id {
            return Err(CoreError::InvalidInput(
                "another attestation transaction is awaiting submission".to_owned(),
            ));
        }
    }

    let destination = EvmAddress::from_hex(&config.eas_address).map_err(attestation_error)?;
    // Validate the controller-supplied gas/fee fields before spending an RPC
    // call or touching signer state.
    Eip1559Transaction::new(
        config.chain_id,
        0,
        request.max_priority_fee_per_gas_wei,
        request.max_fee_per_gas_wei,
        request.gas_limit,
        destination,
        0,
        Vec::new(),
    )
    .map_err(attestation_error)?;
    require_allowed_attestation_signer(&config, &signer.address).await?;
    let nonce_result =
        call_evm_rpc_json(&config, transaction_count_request(&signer.address)).await?;
    let nonce = parse_nonce(&nonce_result)?;
    let transaction = Eip1559Transaction::new(
        config.chain_id,
        nonce,
        request.max_priority_fee_per_gas_wei,
        request.max_fee_per_gas_wei,
        request.gas_limit,
        destination,
        0,
        intent.eas_data.clone(),
    )
    .map_err(attestation_error)?;
    let signing_hash = transaction.signing_hash();
    let key_id = EcdsaKeyId {
        curve: EcdsaCurve::Secp256k1,
        name: signer.key_name.clone(),
    };
    let signature = sign_with_ecdsa(&SignWithEcdsaArgs {
        message_hash: signing_hash.to_vec(),
        derivation_path: signer.derivation_path.clone(),
        key_id,
    })
    .await
    .map_err(|_| CoreError::InvalidInput("threshold ECDSA signing failed".to_owned()))?
    .signature;
    if signature.len() != 64 {
        return Err(CoreError::InvalidInput(
            "threshold ECDSA returned an invalid signature length".to_owned(),
        ));
    }
    let mut signature_bytes = [0_u8; 64];
    signature_bytes.copy_from_slice(&signature);
    let recovery_id = find_recovery_id(&signing_hash, &signature_bytes, &signer.public_key)?;
    let raw_transaction = transaction
        .signed_payload(&signature_bytes, recovery_id)
        .map_err(attestation_error)?;
    let transaction_hash = transaction.transaction_hash(&raw_transaction);
    let now = api::time();
    let record = SignedAttestationTransaction {
        organization_id: intent.organization_id.clone(),
        intent_id: intent.id.clone(),
        chain_id: config.chain_id,
        signer_address: signer.address.clone(),
        destination: config.eas_address.clone(),
        nonce,
        gas_limit: request.gas_limit,
        max_fee_per_gas_wei: request.max_fee_per_gas_wei,
        max_priority_fee_per_gas_wei: request.max_priority_fee_per_gas_wei,
        value_wei: 0,
        data_digest: sha256_hex(&intent.eas_data),
        signing_hash: encode_hex_bytes(&signing_hash),
        signature: encode_hex_bytes(&signature_bytes),
        recovery_id,
        transaction_hash: encode_hex_bytes(&transaction_hash),
        raw_transaction,
        signed_at_ns: now,
    };

    let mut signed_intent = intent.clone();
    signed_intent.status = AttestationIntentStatus::Signed;
    let mut signer_state = load_attestation_signer_state()?.ok_or(CoreError::StorageError)?;
    signer_state.pending_intent_id = Some(intent.id.clone());
    signer_state.updated_at_ns = now;

    // Encode every record before the first write. An Err response must not
    // leave a signature without its intent/signer state or vice versa.
    let signed_bytes = encode_record(&record)?;
    let intent_bytes = encode_record(&signed_intent)?;
    let signer_bytes = encode_record(&signer_state)?;
    let intent_key = attestation_intent_key(&intent.organization_id, &intent.id);
    ATTESTATION_SIGNED_TRANSACTIONS.with(|transactions| {
        transactions
            .borrow_mut()
            .insert(intent_key.clone(), StableBytes(signed_bytes));
    });
    ATTESTATION_INTENTS.with(|intents| {
        intents
            .borrow_mut()
            .insert(intent_key, StableBytes(intent_bytes));
    });
    ATTESTATION_SIGNER_STATE.with(|state| {
        state.borrow_mut().set(StableBytes(signer_bytes));
    });
    record_audit(
        caller,
        "attestation_intent_signed",
        AuditSubject::attestation_intent(attestation_intent_key(
            &intent.organization_id,
            &intent.id,
        )),
        now,
    )?;
    #[cfg(feature = "budget-instrumentation")]
    ic_cdk::println!(
        "attestation_budget sign instructions={} stable_pages_before={} stable_pages_after={}",
        ic_cdk::api::performance_counter(0).saturating_sub(budget_instructions),
        budget_stable_pages,
        ic_cdk::api::stable_size()
    );
    Ok(record)
}

#[update]
fn get_my_attestation_signature(
    organization_id: String,
    intent_id: String,
) -> ApiResult<SignedAttestationTransaction> {
    let caller = authenticated_caller()?;
    require_capability(caller, &organization_id, Capability::ReadRegistry)?;
    load_signed_attestation_transaction(&organization_id, &intent_id)?.ok_or(CoreError::NotFound)
}

/// Submit the exact signed transaction. Retries reuse the same raw bytes, so
/// they cannot create a second business attestation. A send that is not
/// acknowledged becomes Ambiguous rather than being retried with a new nonce.
#[update]
async fn submit_attestation_intent(
    organization_id: String,
    intent_id: String,
) -> ApiResult<AttestationSubmission> {
    #[cfg(feature = "budget-instrumentation")]
    let budget_instructions = ic_cdk::api::performance_counter(0);
    #[cfg(feature = "budget-instrumentation")]
    let budget_stable_pages = ic_cdk::api::stable_size();
    let caller = authenticated_caller()?;
    if !ic_cdk::api::is_controller(&caller) {
        return Err(CoreError::NotFound);
    }
    let signed = load_signed_attestation_transaction(&organization_id, &intent_id)?
        .ok_or(CoreError::NotFound)?;
    let mut intent = load_attestation_intent(&organization_id, &intent_id)?;
    let config = load_attestation_chain_config()?;
    if !config.verified {
        return Err(CoreError::InvalidInput(
            "attestation chain is not verified".to_owned(),
        ));
    }
    let mut submission = load_attestation_submission(&organization_id, &intent_id)?.unwrap_or(
        AttestationSubmission {
            organization_id: organization_id.clone(),
            intent_id: intent_id.clone(),
            transaction_hash: signed.transaction_hash.clone(),
            status: AttestationSubmissionStatus::Submitted,
            block_number: None,
            block_hash: None,
            attestation_uid: None,
            failure: None,
            first_submitted_at_ns: 0,
            last_checked_at_ns: 0,
            confirmed_at_ns: None,
            attempts: 0,
        },
    );
    if matches!(
        submission.status,
        AttestationSubmissionStatus::Confirmed
            | AttestationSubmissionStatus::Failed
            | AttestationSubmissionStatus::Reorged
    ) {
        return Ok(submission);
    }
    require_allowed_attestation_signer(&config, &signed.signer_address).await?;

    let raw_transaction = format!("0x{}", encode_hex_bytes(&signed.raw_transaction));
    let result = call_evm_rpc_json(&config, send_raw_transaction_request(&raw_transaction)).await;
    let now = api::time();
    let (status, failure) = match result {
        Ok(hash) if hex_eq(&hash, &signed.transaction_hash) => {
            (AttestationSubmissionStatus::Submitted, None)
        }
        Ok(_) => (
            AttestationSubmissionStatus::Ambiguous,
            Some("EVM RPC returned a different transaction hash".to_owned()),
        ),
        Err(_) => (
            AttestationSubmissionStatus::Ambiguous,
            Some("transaction submission was not acknowledged".to_owned()),
        ),
    };
    if submission.first_submitted_at_ns == 0 {
        submission.first_submitted_at_ns = now;
    }
    submission.status = status;
    submission.failure = failure;
    submission.last_checked_at_ns = now;
    submission.attempts = submission.attempts.saturating_add(1);
    intent.status = match status {
        AttestationSubmissionStatus::Submitted => AttestationIntentStatus::Submitted,
        _ => AttestationIntentStatus::Ambiguous,
    };
    let mut signer_state = load_attestation_signer_state()?.ok_or(CoreError::StorageError)?;
    signer_state.pending_intent_id = Some(intent.id.clone());
    signer_state.updated_at_ns = now;
    persist_attestation_state(&submission, &intent, &signer_state)?;
    record_audit(
        caller,
        match status {
            AttestationSubmissionStatus::Submitted => "attestation_intent_submitted",
            _ => "attestation_submission_ambiguous",
        },
        AuditSubject::attestation_intent(attestation_intent_key(&organization_id, &intent_id)),
        now,
    )?;
    #[cfg(feature = "budget-instrumentation")]
    ic_cdk::println!(
        "attestation_budget submit instructions={} stable_pages_before={} stable_pages_after={}",
        ic_cdk::api::performance_counter(0).saturating_sub(budget_instructions),
        budget_stable_pages,
        ic_cdk::api::stable_size()
    );
    Ok(submission)
}

/// Reconcile the stored transaction hash with Celo. Confirmation requires the
/// configured depth and the expected EAS Attested event; a missing receipt
/// after confirmation is a reorg, not a successful attestation.
#[update]
async fn reconcile_attestation_intent(
    organization_id: String,
    intent_id: String,
) -> ApiResult<AttestationSubmission> {
    #[cfg(feature = "budget-instrumentation")]
    let budget_instructions = ic_cdk::api::performance_counter(0);
    #[cfg(feature = "budget-instrumentation")]
    let budget_stable_pages = ic_cdk::api::stable_size();
    let caller = authenticated_caller()?;
    if !ic_cdk::api::is_controller(&caller) {
        return Err(CoreError::NotFound);
    }
    let signed = load_signed_attestation_transaction(&organization_id, &intent_id)?
        .ok_or(CoreError::NotFound)?;
    let mut submission =
        load_attestation_submission(&organization_id, &intent_id)?.ok_or(CoreError::NotFound)?;
    if submission.transaction_hash != signed.transaction_hash {
        return Err(CoreError::StorageError);
    }
    let mut intent = load_attestation_intent(&organization_id, &intent_id)?;
    let config = load_attestation_chain_config()?;
    if !config.verified {
        return Err(CoreError::InvalidInput(
            "attestation chain is not verified".to_owned(),
        ));
    }
    if submission.status == AttestationSubmissionStatus::Reorged {
        return Ok(submission);
    }
    let mut signer_state = load_attestation_signer_state()?.ok_or(CoreError::StorageError)?;
    let now = api::time();

    let receipt_value = call_evm_rpc_value(
        &config,
        transaction_receipt_request(&signed.transaction_hash),
    )
    .await?;
    if receipt_value.is_null() {
        if submission.status == AttestationSubmissionStatus::Confirmed {
            submission.status = AttestationSubmissionStatus::Reorged;
            submission.failure = Some("transaction receipt disappeared".to_owned());
            submission.last_checked_at_ns = now;
            intent.status = AttestationIntentStatus::Reorged;
            signer_state.pending_intent_id = Some(intent.id.clone());
            signer_state.updated_at_ns = now;
            persist_attestation_state(&submission, &intent, &signer_state)?;
            record_audit(
                caller,
                "attestation_submission_reorged",
                AuditSubject::attestation_intent(attestation_intent_key(
                    &organization_id,
                    &intent_id,
                )),
                now,
            )?;
        } else {
            submission.last_checked_at_ns = now;
            persist_attestation_state(&submission, &intent, &signer_state)?;
        }
        return Ok(submission);
    }

    let receipt: JsonTransactionReceipt = serde_json::from_value(receipt_value)
        .map_err(|_| CoreError::InvalidInput("transaction receipt was not decodable".to_owned()))?;
    if !hex_eq(&receipt.transaction_hash, &signed.transaction_hash) {
        return Err(CoreError::InvalidInput(
            "receipt transaction hash did not match".to_owned(),
        ));
    }
    if receipt
        .to
        .as_deref()
        .is_none_or(|to| !hex_eq(to, &config.eas_address))
    {
        return Err(CoreError::InvalidInput(
            "receipt destination did not match EAS".to_owned(),
        ));
    }
    if !hex_eq(&receipt.from, &signed.signer_address) {
        return Err(CoreError::InvalidInput(
            "receipt sender did not match the attestation signer".to_owned(),
        ));
    }
    let block_number = parse_hex_quantity(&receipt.block_number, "receipt block number")?;
    if receipt.block_hash.is_empty() {
        return Err(CoreError::InvalidInput(
            "receipt block hash was empty".to_owned(),
        ));
    }
    if submission.status == AttestationSubmissionStatus::Confirmed {
        if submission.block_hash.as_deref() != Some(receipt.block_hash.as_str())
            || submission.block_number != Some(block_number)
        {
            submission.status = AttestationSubmissionStatus::Reorged;
            submission.failure = Some("confirmed receipt changed block".to_owned());
            submission.last_checked_at_ns = now;
            intent.status = AttestationIntentStatus::Reorged;
            signer_state.pending_intent_id = Some(intent.id.clone());
            signer_state.updated_at_ns = now;
            persist_attestation_state(&submission, &intent, &signer_state)?;
            record_audit(
                caller,
                "attestation_submission_reorged",
                AuditSubject::attestation_intent(attestation_intent_key(
                    &organization_id,
                    &intent_id,
                )),
                now,
            )?;
        }
        return Ok(submission);
    }

    submission.block_number = Some(block_number);
    submission.block_hash = Some(receipt.block_hash.clone());
    submission.last_checked_at_ns = now;
    let receipt_status = receipt
        .status
        .as_deref()
        .map(|status| parse_hex_quantity(status, "receipt status"))
        .transpose()?;
    if receipt_status == Some(0) {
        submission.status = AttestationSubmissionStatus::Failed;
        submission.failure = Some("transaction reverted on chain".to_owned());
        intent.status = AttestationIntentStatus::Failed;
        if signer_state.pending_intent_id.as_deref() == Some(intent.id.as_str()) {
            signer_state.pending_intent_id = None;
        }
        signer_state.updated_at_ns = now;
        persist_attestation_state(&submission, &intent, &signer_state)?;
        record_audit(
            caller,
            "attestation_submission_failed",
            AuditSubject::attestation_intent(attestation_intent_key(&organization_id, &intent_id)),
            now,
        )?;
        return Ok(submission);
    }
    if receipt_status != Some(1) {
        submission.status = AttestationSubmissionStatus::Ambiguous;
        submission.failure = Some("receipt status was missing or unknown".to_owned());
        intent.status = AttestationIntentStatus::Ambiguous;
        signer_state.pending_intent_id = Some(intent.id.clone());
        signer_state.updated_at_ns = now;
        persist_attestation_state(&submission, &intent, &signer_state)?;
        return Ok(submission);
    }

    let latest_block = parse_hex_quantity(
        &call_evm_rpc_json(&config, block_number_request()).await?,
        "latest block",
    )?;
    if latest_block < block_number {
        return Err(CoreError::InvalidInput(
            "latest block preceded the receipt".to_owned(),
        ));
    }
    let confirmations = latest_block - block_number + 1;
    if confirmations < u64::from(config.required_confirmations) {
        submission.status = AttestationSubmissionStatus::Submitted;
        intent.status = AttestationIntentStatus::Submitted;
        signer_state.pending_intent_id = Some(intent.id.clone());
        signer_state.updated_at_ns = now;
        persist_attestation_state(&submission, &intent, &signer_state)?;
        return Ok(submission);
    }

    match attestation_uid_from_logs(&receipt.logs, &config, &signed.signer_address) {
        Some(uid) => {
            submission.status = AttestationSubmissionStatus::Confirmed;
            submission.attestation_uid = Some(uid);
            submission.confirmed_at_ns = Some(now);
            submission.failure = None;
            intent.status = AttestationIntentStatus::Confirmed;
            if signer_state.pending_intent_id.as_deref() == Some(intent.id.as_str()) {
                signer_state.pending_intent_id = None;
            }
        }
        None => {
            submission.status = AttestationSubmissionStatus::Failed;
            submission.failure = Some("expected Attested event was not found".to_owned());
            intent.status = AttestationIntentStatus::Failed;
            if signer_state.pending_intent_id.as_deref() == Some(intent.id.as_str()) {
                signer_state.pending_intent_id = None;
            }
        }
    }
    signer_state.updated_at_ns = now;
    persist_attestation_state(&submission, &intent, &signer_state)?;
    record_audit(
        caller,
        match submission.status {
            AttestationSubmissionStatus::Confirmed => "attestation_submission_confirmed",
            _ => "attestation_submission_failed",
        },
        AuditSubject::attestation_intent(attestation_intent_key(&organization_id, &intent_id)),
        now,
    )?;
    #[cfg(feature = "budget-instrumentation")]
    ic_cdk::println!(
        "attestation_budget reconcile instructions={} stable_pages_before={} stable_pages_after={}",
        ic_cdk::api::performance_counter(0).saturating_sub(budget_instructions),
        budget_stable_pages,
        ic_cdk::api::stable_size()
    );
    Ok(submission)
}

#[update]
fn get_my_attestation_submission(
    organization_id: String,
    intent_id: String,
) -> ApiResult<AttestationSubmission> {
    let caller = authenticated_caller()?;
    require_capability(caller, &organization_id, Capability::ReadRegistry)?;
    load_attestation_submission(&organization_id, &intent_id)?.ok_or(CoreError::NotFound)
}

// ---------------------------------------------------------------------------
// Phase 6 farm operations. Durable organization-scoped activity; authorization;
// replay; audit; evidence; governed lifecycle. No external effects.
// ---------------------------------------------------------------------------

use kokonut_farm::{
    FarmActivity as FarmActivityKernel, FarmError, Harvest as HarvestKernel, Quantity,
};
pub use kokonut_farm::{FarmActivityDetails, FarmActivityStatus, FarmActivityType, QuantityUnit};

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FarmActivityInput {
    pub organization_id: String,
    pub activity_key: String,
    pub location_id: String,
    pub plot_id: Option<String>,
    pub crop_cycle_id: Option<String>,
    pub activity_type: FarmActivityType,
    pub activity_date: String,
    pub description: Option<String>,
    pub evidence_refs: Vec<String>,
    pub source_record: Option<String>,
    pub source_version: Option<u32>,
    #[serde(default)]
    pub details: FarmActivityDetails,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FarmActivity {
    pub organization_id: String,
    pub activity_key: String,
    pub location_id: String,
    pub plot_id: Option<String>,
    pub crop_cycle_id: Option<String>,
    pub activity_type: FarmActivityType,
    pub activity_date: String,
    pub description: Option<String>,
    pub evidence_refs: Vec<String>,
    pub source_record: Option<String>,
    pub source_version: Option<u32>,
    #[serde(default)]
    pub details: FarmActivityDetails,
    pub status: FarmActivityStatus,
    pub created_by: Principal,
    pub submitted_by: Option<Principal>,
    pub reviewed_by: Option<Principal>,
    pub review_reason: Option<String>,
    pub created_at_ns: u64,
    pub updated_at_ns: u64,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FarmActivityPage {
    pub entries: Vec<FarmActivity>,
    pub next_after_activity_key: Option<String>,
    pub scanned: u32,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct FarmActivityCreateReceipt {
    input: FarmActivityInput,
    result: FarmActivity,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct FarmActivityTransitionReceipt {
    organization_id: String,
    activity_key: String,
    reason: Option<String>,
    #[serde(default)]
    input_digest: Option<String>,
    result: FarmActivity,
}

fn farm_activity_key(organization_id: &str, activity_key: &str) -> String {
    format!("farmactivity:{organization_id}:{activity_key}")
}

fn farm_activity_subject(organization_id: &str, activity_key: &str) -> AuditSubject {
    AuditSubject::farm_activity(format!("{organization_id}/{activity_key}"))
}

fn farm_input_error(error: FarmError) -> CoreError {
    CoreError::InvalidInput(error.message())
}

fn principal_from_kernel(value: &str) -> ApiResult<Principal> {
    Principal::from_text(value).map_err(|_| CoreError::StorageError)
}

fn to_farm_kernel(record: &FarmActivity) -> FarmActivityKernel {
    FarmActivityKernel {
        activity_key: record.activity_key.clone(),
        location_id: record.location_id.clone(),
        plot_id: record.plot_id.clone(),
        crop_cycle_id: record.crop_cycle_id.clone(),
        activity_type: record.activity_type,
        activity_date: record.activity_date.clone(),
        description: record.description.clone(),
        evidence_refs: record.evidence_refs.clone(),
        source_record: record.source_record.clone(),
        source_version: record.source_version,
        details: record.details.clone(),
        status: record.status,
        created_by: record.created_by.to_text(),
        submitted_by: record.submitted_by.map(|principal| principal.to_text()),
        reviewed_by: record.reviewed_by.map(|principal| principal.to_text()),
        review_reason: record.review_reason.clone(),
        created_at_ns: record.created_at_ns,
        updated_at_ns: record.updated_at_ns,
    }
}

fn from_farm_kernel(organization_id: &str, kernel: FarmActivityKernel) -> ApiResult<FarmActivity> {
    Ok(FarmActivity {
        organization_id: organization_id.to_owned(),
        activity_key: kernel.activity_key,
        location_id: kernel.location_id,
        plot_id: kernel.plot_id,
        crop_cycle_id: kernel.crop_cycle_id,
        activity_type: kernel.activity_type,
        activity_date: kernel.activity_date,
        description: kernel.description,
        evidence_refs: kernel.evidence_refs,
        source_record: kernel.source_record,
        source_version: kernel.source_version,
        details: kernel.details,
        status: kernel.status,
        created_by: principal_from_kernel(&kernel.created_by)?,
        submitted_by: match kernel.submitted_by {
            Some(value) => Some(principal_from_kernel(&value)?),
            None => None,
        },
        reviewed_by: match kernel.reviewed_by {
            Some(value) => Some(principal_from_kernel(&value)?),
            None => None,
        },
        review_reason: kernel.review_reason,
        created_at_ns: kernel.created_at_ns,
        updated_at_ns: kernel.updated_at_ns,
    })
}

fn load_farm_activity(organization_id: &str, activity_key: &str) -> ApiResult<FarmActivity> {
    let key = farm_activity_key(organization_id, activity_key);
    let stored = record_map_get(&FARM_ACTIVITY, &key).ok_or(CoreError::NotFound)?;
    decode(&stored.0)
}

fn save_farm_activity(record: &FarmActivity) -> ApiResult<()> {
    let key = farm_activity_key(&record.organization_id, &record.activity_key);
    let bytes = encode_record(record)?;
    record_map_put(&FARM_ACTIVITY, key, bytes);
    Ok(())
}

fn reject_registered_agent(caller: Principal) -> ApiResult<()> {
    if record_map_contains(&AGENT_REGISTRATIONS, &agent_key(caller)) {
        return Err(CoreError::NotFound);
    }
    Ok(())
}

fn record_farm_audit(
    caller: Principal,
    action: &str,
    organization_id: &str,
    activity_key: &str,
    occurred_at_ns: u64,
) -> ApiResult<()> {
    record_audit(
        caller,
        action,
        farm_activity_subject(organization_id, activity_key),
        occurred_at_ns,
    )
}

fn store_farm_transition_receipt(
    operation: &str,
    caller: Principal,
    idempotency_key: &str,
    receipt: FarmActivityTransitionReceipt,
) -> ApiResult<()> {
    let key = receipt_key(operation, caller, idempotency_key);
    let bytes = encode_record(&receipt)?;
    insert_idempotency_receipt(key, bytes);
    Ok(())
}

fn farm_activity_transition_replay(
    operation: &str,
    caller: Principal,
    idempotency_key: &str,
    organization_id: &str,
    activity_key: &str,
    reason: Option<&str>,
    input_digest: Option<&str>,
) -> ApiResult<Option<FarmActivity>> {
    let key = receipt_key(operation, caller, idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&key) {
        let receipt: FarmActivityTransitionReceipt = decode(&bytes.0)?;
        if receipt.organization_id != organization_id
            || receipt.activity_key != activity_key
            || receipt.reason.as_deref() != reason
            || receipt.input_digest.as_deref() != input_digest
        {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(Some(receipt.result));
    }
    Ok(None)
}

#[update]
fn create_farm_activity(
    input: FarmActivityInput,
    idempotency_key: String,
) -> ApiResult<FarmActivity> {
    #[cfg(feature = "budget-instrumentation")]
    let phase6_instructions_before = phase6_instructions_before();
    #[cfg(feature = "budget-instrumentation")]
    let phase6_stable_pages_before = phase6_stable_pages_before();

    let caller = authenticated_human_update_caller(&idempotency_key)?;

    let organization_id = input.organization_id.clone();
    require_capability(caller, &organization_id, Capability::ManageRegistry)?;

    let receipt_key = receipt_key("farm_activity_create", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: FarmActivityCreateReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }

    let key = farm_activity_key(&organization_id, &input.activity_key);
    // Reject collisions before validation returns a less precise error. The
    // actual replay was checked above; an existing record with a fresh key is
    // `AlreadyExists`, not an idempotent replay.
    if record_map_contains(&FARM_ACTIVITY, &key) {
        // Validate replay shape? No. Fresh `AlreadyExists`; changed idempotency
        // payloads were checked only when a receipt exists. No hidden overwrite.
        return Err(CoreError::AlreadyExists);
    }

    let created_at_ns = api::time();
    let kernel = FarmActivityKernel::new(
        input.activity_key.clone(),
        input.location_id.clone(),
        input.plot_id.clone(),
        input.crop_cycle_id.clone(),
        input.activity_type,
        input.activity_date.clone(),
        input.description.clone(),
        input.evidence_refs.clone(),
        input.source_record.clone(),
        input.source_version,
        input.details.clone(),
        caller.to_text(),
        created_at_ns,
    )
    .map_err(farm_input_error)?;

    // `kernel` trims/checks ids; verify scope against canonical records after
    // pure validation. `NotFound`, not `Unauthorized`, hides foreign scope.
    check_farm_location(
        &organization_id,
        &kernel.location_id,
        kernel.plot_id.as_deref(),
    )?;
    check_farm_activity_details_scope(&organization_id, &kernel.location_id, &kernel.details)?;

    let result = from_farm_kernel(&organization_id, kernel)?;
    // Recompute key with validated `activity_key`, in case leading/trailing
    // whitespace was trimmed. Check collision on canonical key too.
    let canonical_key = farm_activity_key(&organization_id, &result.activity_key);
    if canonical_key != key && record_map_contains(&FARM_ACTIVITY, &canonical_key) {
        return Err(CoreError::AlreadyExists);
    }
    let receipt_bytes = encode_record(&FarmActivityCreateReceipt {
        input: input.clone(),
        result: result.clone(),
    })?;
    save_farm_activity(&result)?;
    // `save_farm_activity` keys on validated `result.activity_key`. If caller
    // supplied whitespace, remove no other record; initial key check was a
    // conservative collision check. Nothing else has run.
    let _ = canonical_key;
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_farm_audit(
        caller,
        "farm_activity_created",
        &organization_id,
        &result.activity_key,
        created_at_ns,
    )?;
    #[cfg(feature = "budget-instrumentation")]
    phase6_budget(
        "farm_activity_create",
        phase6_instructions_before,
        phase6_stable_pages_before,
    );

    Ok(result)
}

fn farm_activity_edit_digest(
    plot_id: &Option<String>,
    crop_cycle_id: &Option<String>,
    activity_type: FarmActivityType,
    activity_date: &str,
    description: &Option<String>,
    evidence_refs: &[String],
    details: &Option<FarmActivityDetails>,
) -> ApiResult<String> {
    let encoded = encode_record(&(
        plot_id,
        crop_cycle_id,
        activity_type,
        activity_date,
        description,
        evidence_refs,
        details,
    ))?;
    Ok(sha256_hex(&encoded))
}

#[allow(clippy::too_many_arguments)]
#[update]
fn edit_farm_activity(
    organization_id: String,
    activity_key: String,
    plot_id: Option<String>,
    crop_cycle_id: Option<String>,
    activity_type: FarmActivityType,
    activity_date: String,
    description: Option<String>,
    evidence_refs: Vec<String>,
    details: Option<FarmActivityDetails>,
    reason: String,
    idempotency_key: String,
) -> ApiResult<FarmActivity> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    require_capability(caller, &organization_id, Capability::ManageRegistry)?;
    let input_digest = farm_activity_edit_digest(
        &plot_id,
        &crop_cycle_id,
        activity_type,
        &activity_date,
        &description,
        &evidence_refs,
        &details,
    )?;
    if let Some(result) = farm_activity_transition_replay(
        "farm_activity_edit",
        caller,
        &idempotency_key,
        &organization_id,
        &activity_key,
        Some(reason.as_str()),
        Some(input_digest.as_str()),
    )? {
        return Ok(result);
    }

    let mut kernel = to_farm_kernel(&load_farm_activity(&organization_id, &activity_key)?);
    let now = api::time();
    kernel
        .edit_draft(
            plot_id,
            crop_cycle_id,
            activity_type,
            activity_date,
            description,
            evidence_refs,
            details,
            &reason,
            now,
        )
        .map_err(farm_input_error)?;
    check_farm_location(
        &organization_id,
        &kernel.location_id,
        kernel.plot_id.as_deref(),
    )?;
    check_farm_activity_details_scope(&organization_id, &kernel.location_id, &kernel.details)?;
    let result = from_farm_kernel(&organization_id, kernel)?;
    save_farm_activity(&result)?;
    store_farm_transition_receipt(
        "farm_activity_edit",
        caller,
        &idempotency_key,
        FarmActivityTransitionReceipt {
            organization_id: organization_id.clone(),
            activity_key: activity_key.clone(),
            reason: Some(reason),
            input_digest: Some(input_digest),
            result: result.clone(),
        },
    )?;
    record_farm_audit(
        caller,
        kokonut_farm::FarmEventType::DraftEdited.as_str(),
        &organization_id,
        &result.activity_key,
        now,
    )?;
    Ok(result)
}

#[update]
fn submit_farm_activity(
    organization_id: String,
    activity_key: String,
    reason: Option<String>,
    idempotency_key: String,
) -> ApiResult<FarmActivity> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    require_capability(caller, &organization_id, Capability::ManageRegistry)?;

    if let Some(result) = farm_activity_transition_replay(
        "farm_activity_submit",
        caller,
        &idempotency_key,
        &organization_id,
        &activity_key,
        reason.as_deref(),
        None,
    )? {
        return Ok(result);
    }

    let mut kernel = to_farm_kernel(&load_farm_activity(&organization_id, &activity_key)?);
    let now = api::time();
    kernel
        .submit(&caller.to_text(), reason.as_deref(), now)
        .map_err(farm_input_error)?;
    let result = from_farm_kernel(&organization_id, kernel)?;
    save_farm_activity(&result)?;
    store_farm_transition_receipt(
        "farm_activity_submit",
        caller,
        &idempotency_key,
        FarmActivityTransitionReceipt {
            organization_id: organization_id.clone(),
            activity_key: activity_key.clone(),
            reason: reason.clone(),
            input_digest: None,
            result: result.clone(),
        },
    )?;
    record_farm_audit(
        caller,
        kokonut_farm::FarmEventType::Submitted.as_str(),
        &organization_id,
        &result.activity_key,
        now,
    )?;
    Ok(result)
}

#[update]
fn verify_farm_activity(
    organization_id: String,
    activity_key: String,
    reason: Option<String>,
    idempotency_key: String,
) -> ApiResult<FarmActivity> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    require_capability(caller, &organization_id, Capability::ReviewEvidence)?;

    if let Some(result) = farm_activity_transition_replay(
        "farm_activity_verify",
        caller,
        &idempotency_key,
        &organization_id,
        &activity_key,
        reason.as_deref(),
        None,
    )? {
        return Ok(result);
    }

    let mut kernel = to_farm_kernel(&load_farm_activity(&organization_id, &activity_key)?);
    let now = api::time();
    kernel
        .verify(&caller.to_text(), reason.as_deref(), now)
        .map_err(farm_input_error)?;
    let result = from_farm_kernel(&organization_id, kernel)?;
    save_farm_activity(&result)?;
    store_farm_transition_receipt(
        "farm_activity_verify",
        caller,
        &idempotency_key,
        FarmActivityTransitionReceipt {
            organization_id: organization_id.clone(),
            activity_key: activity_key.clone(),
            reason: reason.clone(),
            input_digest: None,
            result: result.clone(),
        },
    )?;
    record_farm_audit(
        caller,
        kokonut_farm::FarmEventType::Verified.as_str(),
        &organization_id,
        &result.activity_key,
        now,
    )?;
    Ok(result)
}

#[update]
fn reject_farm_activity(
    organization_id: String,
    activity_key: String,
    reason: String,
    idempotency_key: String,
) -> ApiResult<FarmActivity> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    require_capability(caller, &organization_id, Capability::ReviewEvidence)?;

    if let Some(result) = farm_activity_transition_replay(
        "farm_activity_reject",
        caller,
        &idempotency_key,
        &organization_id,
        &activity_key,
        Some(reason.as_str()),
        None,
    )? {
        return Ok(result);
    }

    let mut kernel = to_farm_kernel(&load_farm_activity(&organization_id, &activity_key)?);
    let now = api::time();
    kernel
        .reject(&caller.to_text(), &reason, now)
        .map_err(farm_input_error)?;
    let result = from_farm_kernel(&organization_id, kernel)?;
    save_farm_activity(&result)?;
    store_farm_transition_receipt(
        "farm_activity_reject",
        caller,
        &idempotency_key,
        FarmActivityTransitionReceipt {
            organization_id: organization_id.clone(),
            activity_key: activity_key.clone(),
            reason: Some(reason.clone()),
            input_digest: None,
            result: result.clone(),
        },
    )?;
    record_farm_audit(
        caller,
        kokonut_farm::FarmEventType::Rejected.as_str(),
        &organization_id,
        &result.activity_key,
        now,
    )?;
    Ok(result)
}

#[update]
fn request_farm_activity_rework(
    organization_id: String,
    activity_key: String,
    reason: String,
    idempotency_key: String,
) -> ApiResult<FarmActivity> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    require_capability(caller, &organization_id, Capability::ReviewEvidence)?;

    if let Some(result) = farm_activity_transition_replay(
        "farm_activity_rework",
        caller,
        &idempotency_key,
        &organization_id,
        &activity_key,
        Some(reason.as_str()),
        None,
    )? {
        return Ok(result);
    }

    let mut kernel = to_farm_kernel(&load_farm_activity(&organization_id, &activity_key)?);
    let now = api::time();
    kernel
        .request_rework(&caller.to_text(), &reason, now)
        .map_err(farm_input_error)?;
    let result = from_farm_kernel(&organization_id, kernel)?;
    save_farm_activity(&result)?;
    store_farm_transition_receipt(
        "farm_activity_rework",
        caller,
        &idempotency_key,
        FarmActivityTransitionReceipt {
            organization_id: organization_id.clone(),
            activity_key: activity_key.clone(),
            reason: Some(reason.clone()),
            input_digest: None,
            result: result.clone(),
        },
    )?;
    record_farm_audit(
        caller,
        kokonut_farm::FarmEventType::ReworkRequested.as_str(),
        &organization_id,
        &result.activity_key,
        now,
    )?;
    Ok(result)
}

#[update]
fn publish_farm_activity(
    organization_id: String,
    activity_key: String,
    reason: Option<String>,
    idempotency_key: String,
) -> ApiResult<FarmActivity> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    // Publication is a separate human review operation but intentionally no
    // public projection is emitted; `Verified` is required by the pure kernel.
    require_capability(caller, &organization_id, Capability::ReviewEvidence)?;

    if let Some(result) = farm_activity_transition_replay(
        "farm_activity_publish",
        caller,
        &idempotency_key,
        &organization_id,
        &activity_key,
        reason.as_deref(),
        None,
    )? {
        return Ok(result);
    }

    let mut kernel = to_farm_kernel(&load_farm_activity(&organization_id, &activity_key)?);
    let now = api::time();
    kernel
        .publish(&caller.to_text(), reason.as_deref(), now)
        .map_err(farm_input_error)?;
    let result = from_farm_kernel(&organization_id, kernel)?;
    save_farm_activity(&result)?;
    store_farm_transition_receipt(
        "farm_activity_publish",
        caller,
        &idempotency_key,
        FarmActivityTransitionReceipt {
            organization_id: organization_id.clone(),
            activity_key: activity_key.clone(),
            reason: reason.clone(),
            input_digest: None,
            result: result.clone(),
        },
    )?;
    record_farm_audit(
        caller,
        kokonut_farm::FarmEventType::Published.as_str(),
        &organization_id,
        &result.activity_key,
        now,
    )?;
    Ok(result)
}

#[update]
fn close_farm_activity_exception(
    organization_id: String,
    activity_key: String,
    reason: String,
    idempotency_key: String,
) -> ApiResult<FarmActivity> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    require_capability(caller, &organization_id, Capability::ReviewEvidence)?;

    if let Some(result) = farm_activity_transition_replay(
        "farm_activity_close_exception",
        caller,
        &idempotency_key,
        &organization_id,
        &activity_key,
        Some(reason.as_str()),
        None,
    )? {
        return Ok(result);
    }

    let mut kernel = to_farm_kernel(&load_farm_activity(&organization_id, &activity_key)?);
    let now = api::time();
    kernel
        .close_exception(&caller.to_text(), &reason, now)
        .map_err(farm_input_error)?;
    // `close_exception` appends event only; `Rejected` remains `Rejected`.
    // Re-save unchanged record? No. Audit append is the atomic event intent.
    let result = from_farm_kernel(&organization_id, kernel)?;
    store_farm_transition_receipt(
        "farm_activity_close_exception",
        caller,
        &idempotency_key,
        FarmActivityTransitionReceipt {
            organization_id: organization_id.clone(),
            activity_key: activity_key.clone(),
            reason: Some(reason.clone()),
            input_digest: None,
            result: result.clone(),
        },
    )?;
    record_farm_audit(
        caller,
        kokonut_farm::FarmEventType::ExceptionClosed.as_str(),
        &organization_id,
        &result.activity_key,
        now,
    )?;
    Ok(result)
}

#[query]
fn get_farm_activity(organization_id: String, activity_key: String) -> ApiResult<FarmActivity> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    require_capability(caller, &organization_id, Capability::ReadRegistry)?;
    load_farm_activity(&organization_id, &activity_key)
}

#[query]
fn list_farm_activity(
    organization_id: String,
    after_activity_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<FarmActivityPage> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    require_capability(caller, &organization_id, Capability::ReadRegistry)?;

    let limit = resolve_page_limit(limit)?;
    let prefix = format!("farmactivity:{organization_id}:");
    let start = match after_activity_key.as_deref() {
        Some(after) => RangeBound::Excluded(farm_activity_key(&organization_id, after)),
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = FARM_ACTIVITY.with(|activity| {
        let activity = activity.borrow();
        activity
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<FarmActivity>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_activity_key = if has_more {
        entries.last().map(|entry| entry.activity_key.clone())
    } else {
        None
    };
    Ok(FarmActivityPage {
        entries,
        next_after_activity_key,
        scanned,
    })
}

// ---------------------------------------------------------------------------
// Phase 6 PR3 inventory + harvest. Durable, organization-scoped, bounded,
// append-only. No conversion; no negative; no over-reserve; no external action;
// independent verification; replay + conflict; reversible compensating entries.
// ---------------------------------------------------------------------------

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum InventoryItemType {
    Seed,
    Tool,
    Equipment,
    Compost,
    Biofertilizer,
    Packaging,
    Other,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct InventoryItemInput {
    pub organization_id: String,
    pub item_key: String,
    pub name: String,
    pub location_id: String,
    pub unit: QuantityUnit,
    pub initial_on_hand: u64,
    pub evidence_refs: Vec<String>,
    pub source_record: Option<String>,
    pub source_version: Option<u32>,
    #[serde(default)]
    pub item_type: Option<InventoryItemType>,
    #[serde(default)]
    pub supplier: Option<String>,
    #[serde(default)]
    pub storage_location: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub unit_cost_ten_thousandths: Option<u64>,
    #[serde(default)]
    pub total_cost_hundredths: Option<u64>,
    #[serde(default)]
    pub currency: Option<String>,
    #[serde(default)]
    pub schema_version: Option<String>,
    #[serde(default)]
    pub source_system: Option<String>,
    #[serde(default)]
    pub source_id: Option<String>,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct InventoryItem {
    pub organization_id: String,
    pub item_key: String,
    pub name: String,
    pub location_id: String,
    pub unit: QuantityUnit,
    pub on_hand: u64,
    pub reserved: u64,
    pub evidence_refs: Vec<String>,
    pub source_record: Option<String>,
    pub source_version: Option<u32>,
    pub created_by: Principal,
    pub created_at_ns: u64,
    pub updated_at_ns: u64,
    #[serde(default)]
    pub item_type: Option<InventoryItemType>,
    #[serde(default)]
    pub supplier: Option<String>,
    #[serde(default)]
    pub storage_location: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub unit_cost_ten_thousandths: Option<u64>,
    #[serde(default)]
    pub total_cost_hundredths: Option<u64>,
    #[serde(default)]
    pub currency: Option<String>,
    #[serde(default)]
    pub schema_version: Option<String>,
    #[serde(default)]
    pub source_system: Option<String>,
    #[serde(default)]
    pub source_id: Option<String>,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum InventoryEventType {
    Created,
    Reserved,
    Released,
    ConsumedReserved,
    ConsumedAvailable,
    Replenished,
    Loss,
    ReconciliationIncrease,
    ReconciliationDecrease,
    ReconciliationNoChange,
    AdjustedIncrease,
    AdjustedDecrease,
}

impl InventoryEventType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Created => "inventory_created",
            Self::Reserved => "inventory_reserved",
            Self::Released => "inventory_released",
            Self::ConsumedReserved => "inventory_consumed_reserved",
            Self::ConsumedAvailable => "inventory_consumed_available",
            Self::Replenished => "inventory_replenished",
            Self::Loss => "inventory_loss",
            Self::ReconciliationIncrease => "inventory_reconciliation_increase",
            Self::ReconciliationDecrease => "inventory_reconciliation_decrease",
            Self::ReconciliationNoChange => "inventory_reconciliation_no_change",
            Self::AdjustedIncrease => "inventory_adjusted_increase",
            Self::AdjustedDecrease => "inventory_adjusted_decrease",
        }
    }
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct InventoryEvent {
    pub event_key: String,
    pub item_key: String,
    pub kind: InventoryEventType,
    pub amount: u64,
    pub unit: QuantityUnit,
    pub actor: Principal,
    pub reason: Option<String>,
    pub evidence_refs: Vec<String>,
    pub source_record: Option<String>,
    pub source_version: Option<u32>,
    pub corrects_event_key: Option<String>,
    pub occurred_at_ns: u64,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct InventoryItemPage {
    pub entries: Vec<InventoryItem>,
    pub next_after_item_key: Option<String>,
    pub scanned: u32,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct InventoryEventPage {
    pub entries: Vec<InventoryEvent>,
    pub next_after_event_key: Option<String>,
    pub scanned: u32,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum InventoryAdjustmentDirection {
    Increase,
    Decrease,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct InventoryCreateReceipt {
    input: InventoryItemInput,
    result: InventoryItem,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct InventoryMutationReceipt {
    request_json: String,
    result: InventoryItem,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum HarvestStatus {
    Draft,
    Submitted,
    Verified,
    Rejected,
    Published,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct HarvestInput {
    pub organization_id: String,
    pub harvest_key: String,
    pub location_id: String,
    pub plot_id: Option<String>,
    pub crop_cycle_id: Option<String>,
    pub harvest_date: String,
    pub quantity: u64,
    pub unit: QuantityUnit,
    pub loss_quantity: Option<u64>,
    pub loss_reason: Option<String>,
    pub quality_grade: Option<String>,
    pub destination: Option<String>,
    pub evidence_refs: Vec<String>,
    pub source_record: Option<String>,
    pub source_version: Option<u32>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub evidence_hashes: Vec<String>,
    #[serde(default)]
    pub loss_estimated_value_hundredths: Option<u64>,
    #[serde(default)]
    pub loss_unit: Option<QuantityUnit>,
    #[serde(default)]
    pub schema_version: Option<String>,
    #[serde(default)]
    pub source_system: Option<String>,
    #[serde(default)]
    pub source_id: Option<String>,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Harvest {
    pub organization_id: String,
    pub harvest_key: String,
    pub location_id: String,
    pub plot_id: Option<String>,
    pub crop_cycle_id: Option<String>,
    pub harvest_date: String,
    pub quantity: u64,
    pub unit: QuantityUnit,
    pub loss_quantity: Option<u64>,
    pub loss_reason: Option<String>,
    pub quality_grade: Option<String>,
    pub destination: Option<String>,
    pub evidence_refs: Vec<String>,
    pub source_record: Option<String>,
    pub source_version: Option<u32>,
    pub status: HarvestStatus,
    pub created_by: Principal,
    pub submitted_by: Option<Principal>,
    pub reviewed_by: Option<Principal>,
    pub review_reason: Option<String>,
    pub created_at_ns: u64,
    pub updated_at_ns: u64,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub evidence_hashes: Vec<String>,
    #[serde(default)]
    pub loss_estimated_value_hundredths: Option<u64>,
    #[serde(default)]
    pub loss_unit: Option<QuantityUnit>,
    #[serde(default)]
    pub schema_version: Option<String>,
    #[serde(default)]
    pub source_system: Option<String>,
    #[serde(default)]
    pub source_id: Option<String>,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct HarvestPage {
    pub entries: Vec<Harvest>,
    pub next_after_harvest_key: Option<String>,
    pub scanned: u32,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct HarvestCreateReceipt {
    input: HarvestInput,
    result: Harvest,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct HarvestTransitionReceipt {
    organization_id: String,
    harvest_key: String,
    reason: Option<String>,
    result: Harvest,
}

fn checked_inventory_id(value: &str, field: &str) -> ApiResult<String> {
    let value = value.trim();
    if value.is_empty() || value.len() > kokonut_farm::MAX_ID_BYTES {
        return Err(CoreError::InvalidInput(format!(
            "{field} must contain 1–{} UTF-8 bytes",
            kokonut_farm::MAX_ID_BYTES
        )));
    }
    Ok(value.to_owned())
}

fn checked_inventory_text(value: &str, field: &str, max: usize) -> ApiResult<String> {
    let value = value.trim();
    if value.is_empty() || value.len() > max {
        return Err(CoreError::InvalidInput(format!(
            "{field} must contain 1–{max} UTF-8 bytes"
        )));
    }
    Ok(value.to_owned())
}

fn checked_inventory_optional(value: Option<String>, field: &str) -> ApiResult<Option<String>> {
    match value {
        Some(value) => Ok(Some(checked_inventory_id(&value, field)?)),
        None => Ok(None),
    }
}

fn checked_inventory_optional_text(
    value: Option<String>,
    field: &str,
    max: usize,
) -> ApiResult<Option<String>> {
    match value {
        Some(value) => Ok(Some(checked_inventory_text(&value, field, max)?)),
        None => Ok(None),
    }
}

fn checked_inventory_reason(reason: Option<String>) -> ApiResult<Option<String>> {
    checked_inventory_optional_text(reason, "reason", kokonut_farm::MAX_TEXT_BYTES)
}

fn checked_inventory_evidence(references: Vec<String>) -> ApiResult<Vec<String>> {
    if references.len() > kokonut_farm::MAX_EVIDENCE_REFS {
        return Err(CoreError::InvalidInput("too many evidence refs".to_owned()));
    }
    references
        .into_iter()
        .map(|value| checked_inventory_id(&value, "evidence_ref"))
        .collect()
}

fn checked_inventory_source(
    source: Option<String>,
    version: Option<u32>,
) -> ApiResult<(Option<String>, Option<u32>)> {
    let source = checked_inventory_optional(source, "source_record")?;
    if version == Some(0) {
        return Err(CoreError::InvalidInput(
            "source_version must be at least 1".to_owned(),
        ));
    }
    Ok((source, version))
}

fn checked_harvest_evidence_hashes(hashes: Vec<String>) -> ApiResult<Vec<String>> {
    if hashes.len() > kokonut_farm::MAX_EVIDENCE_REFS {
        return Err(CoreError::InvalidInput(
            "too many evidence_hashes".to_owned(),
        ));
    }
    hashes
        .into_iter()
        .map(|value| checked_inventory_id(&value, "evidence_hash"))
        .collect()
}

fn checked_certificate_scope_areas(references: Vec<String>) -> ApiResult<Vec<String>> {
    if references.len() > kokonut_farm::MAX_EVIDENCE_REFS {
        return Err(CoreError::InvalidInput("too many scope_areas".to_owned()));
    }
    references
        .into_iter()
        .map(|value| checked_inventory_id(&value, "scope_area"))
        .collect()
}

fn checked_quality_bounded_u64(
    value: Option<u64>,
    field: &str,
    max: u64,
) -> ApiResult<Option<u64>> {
    match value {
        Some(value) if value > max => Err(CoreError::InvalidInput(format!(
            "{field} must be between 0 and {max}"
        ))),
        _ => Ok(value),
    }
}

fn checked_quality_bounded_i64(
    value: Option<i64>,
    field: &str,
    min: i64,
    max: i64,
) -> ApiResult<Option<i64>> {
    match value {
        Some(value) if !(min..=max).contains(&value) => Err(CoreError::InvalidInput(format!(
            "{field} must be between {min} and {max}"
        ))),
        _ => Ok(value),
    }
}

fn checked_amount(amount: u64, field: &str) -> ApiResult<u64> {
    if amount == 0 {
        Err(CoreError::InvalidInput(format!(
            "{field} must be at least 1"
        )))
    } else {
        Ok(amount)
    }
}

fn inventory_key(organization_id: &str, item_key: &str) -> String {
    format!("inventoryitem:{organization_id}:{item_key}")
}
fn inventory_event_storage_key(organization_id: &str, event_key: &str) -> String {
    format!("inventoryevent:{organization_id}:{event_key}")
}
fn inventory_event_key(item_key: &str, kind: InventoryEventType, idempotency_key: &str) -> String {
    format!(
        "{item_key}:{kind_str}:{idempotency_key}",
        kind_str = kind.as_str()
    )
}
fn inventory_audit_subject(organization_id: &str, item_key: &str) -> AuditSubject {
    AuditSubject::farm_activity(format!("{organization_id}/inventory/{item_key}"))
}
fn harvest_storage_key(organization_id: &str, harvest_key: &str) -> String {
    format!("harvest:{organization_id}:{harvest_key}")
}
fn harvest_audit_subject(organization_id: &str, harvest_key: &str) -> AuditSubject {
    AuditSubject::farm_activity(format!("{organization_id}/harvest/{harvest_key}"))
}

fn load_inventory_item(organization_id: &str, item_key: &str) -> ApiResult<InventoryItem> {
    let key = inventory_key(organization_id, item_key);
    let stored = record_map_get(&INVENTORY_ITEMS, &key).ok_or(CoreError::NotFound)?;
    decode(&stored.0)
}
fn save_inventory_item(record: &InventoryItem) -> ApiResult<()> {
    let key = inventory_key(&record.organization_id, &record.item_key);
    let bytes = encode_record(record)?;
    record_map_put(&INVENTORY_ITEMS, key, bytes);
    Ok(())
}

fn append_inventory_event(organization_id: &str, event: InventoryEvent) -> ApiResult<()> {
    let key = inventory_event_storage_key(organization_id, &event.event_key);
    if record_map_contains(&INVENTORY_EVENTS, &key) {
        return Err(CoreError::AlreadyExists);
    }
    let bytes = encode_record(&event)?;
    record_map_put(&INVENTORY_EVENTS, key, bytes);
    Ok(())
}

fn farm_manage_access(organization_id: &str, caller: Principal) -> ApiResult<()> {
    require_capability(caller, organization_id, Capability::ManageRegistry)?;
    Ok(())
}
fn farm_review_access(organization_id: &str, caller: Principal) -> ApiResult<()> {
    require_capability(caller, organization_id, Capability::ReviewEvidence)?;
    Ok(())
}
fn farm_read_access(organization_id: &str, caller: Principal) -> ApiResult<()> {
    require_capability(caller, organization_id, Capability::ReadRegistry)?;
    Ok(())
}

fn check_farm_location(
    organization_id: &str,
    location_id: &str,
    plot_id: Option<&str>,
) -> ApiResult<()> {
    let location_storage_key = location_key(organization_id, location_id);
    let location = record_map_get(&LOCATIONS, &location_storage_key).ok_or(CoreError::NotFound)?;
    let location: registry::Location = decode(&location.0)?;
    if location.organization_id != organization_id {
        return Err(CoreError::NotFound);
    }
    if let Some(plot_id) = plot_id {
        let farm_storage_key = farm_key(organization_id, plot_id);
        let farm = record_map_get(&FARMS, &farm_storage_key).ok_or(CoreError::NotFound)?;
        let farm: registry::Farm = decode(&farm.0)?;
        if farm.organization_id != organization_id || farm.location_id != location_id {
            return Err(CoreError::NotFound);
        }
    }
    Ok(())
}

fn check_farm_activity_details_scope(
    organization_id: &str,
    location_id: &str,
    details: &FarmActivityDetails,
) -> ApiResult<()> {
    let mut references = Vec::new();
    if let Some(farm_id) = &details.farm_id {
        references.push(farm_id.as_str());
    }
    references.extend(details.plot_ids.iter().map(String::as_str));
    for reference in references {
        let storage_key = farm_key(organization_id, reference);
        let farm = record_map_get(&FARMS, &storage_key).ok_or(CoreError::NotFound)?;
        let farm: registry::Farm = decode(&farm.0)?;
        if farm.organization_id != organization_id || farm.location_id != location_id {
            return Err(CoreError::NotFound);
        }
    }
    Ok(())
}

fn pure_inventory(record: &InventoryItem) -> kokonut_farm::InventoryItem {
    kokonut_farm::InventoryItem {
        item_key: record.item_key.clone(),
        name: record.name.clone(),
        location_id: record.location_id.clone(),
        unit: record.unit,
        on_hand: Quantity {
            minor_units: record.on_hand,
        },
        reserved: Quantity {
            minor_units: record.reserved,
        },
    }
}
fn sync_inventory(record: &mut InventoryItem, pure: kokonut_farm::InventoryItem, now_ns: u64) {
    record.on_hand = pure.on_hand.minor_units;
    record.reserved = pure.reserved.minor_units;
    record.updated_at_ns = now_ns;
}

fn inventory_request_json<T: Serialize>(request: &T) -> ApiResult<String> {
    serde_json::to_string(request).map_err(|_| CoreError::StorageError)
}
fn inventory_replay(
    operation: &str,
    caller: Principal,
    idempotency_key: &str,
    request_json: &str,
) -> ApiResult<Option<InventoryItem>> {
    let key = receipt_key(operation, caller, idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&key) {
        let receipt: InventoryMutationReceipt = decode(&bytes.0)?;
        if receipt.request_json != request_json {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(Some(receipt.result));
    }
    Ok(None)
}

#[allow(clippy::too_many_arguments)]
fn commit_inventory_mutation(
    operation: &str,
    caller: Principal,
    idempotency_key: &str,
    request_json: String,
    result: InventoryItem,
    event: InventoryEvent,
    occurred_at_ns: u64,
) -> ApiResult<InventoryItem> {
    save_inventory_item(&result)?;
    let key = receipt_key(operation, caller, idempotency_key);
    let receipt = InventoryMutationReceipt {
        request_json,
        result: result.clone(),
    };
    let receipt_bytes = encode_record(&receipt)?;
    insert_idempotency_receipt(key, receipt_bytes);
    let action = event.kind.as_str();
    let subject = inventory_audit_subject(&result.organization_id, &result.item_key);
    append_inventory_event(&result.organization_id, event)?;
    record_audit(caller, action, subject, occurred_at_ns)?;
    Ok(result)
}

#[allow(clippy::too_many_arguments)]
fn inventory_event(
    organization_item_key: &str,
    kind: InventoryEventType,
    amount: u64,
    unit: QuantityUnit,
    caller: Principal,
    reason: Option<String>,
    evidence_refs: Vec<String>,
    source_record: Option<String>,
    source_version: Option<u32>,
    corrects_event_key: Option<String>,
    occurred_at_ns: u64,
    event_key_idempotency_key: &str,
) -> InventoryEvent {
    let event_key = inventory_event_key(organization_item_key, kind, event_key_idempotency_key);
    InventoryEvent {
        event_key,
        item_key: organization_item_key.to_owned(),
        kind,
        amount,
        unit,
        actor: caller,
        reason,
        evidence_refs,
        source_record,
        source_version,
        corrects_event_key,
        occurred_at_ns,
    }
}

#[update]
fn create_inventory_item(
    input: InventoryItemInput,
    idempotency_key: String,
) -> ApiResult<InventoryItem> {
    #[cfg(feature = "budget-instrumentation")]
    let phase6_instructions_before = phase6_instructions_before();
    #[cfg(feature = "budget-instrumentation")]
    let phase6_stable_pages_before = phase6_stable_pages_before();

    let caller = authenticated_human_update_caller(&idempotency_key)?;

    let receipt_key = receipt_key("inventory_create", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: InventoryCreateReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }

    let organization_id = checked_inventory_id(&input.organization_id, "organization_id")?;
    let item_key = checked_inventory_id(&input.item_key, "item_key")?;
    let name = checked_inventory_text(&input.name, "name", kokonut_farm::MAX_ID_BYTES)?;
    let location_id = checked_inventory_id(&input.location_id, "location_id")?;
    let evidence_refs = checked_inventory_evidence(input.evidence_refs.clone())?;
    let (source_record, source_version) =
        checked_inventory_source(input.source_record.clone(), input.source_version)?;
    let supplier = checked_inventory_optional_text(input.supplier.clone(), "supplier", 255)?;
    let storage_location =
        checked_inventory_optional_text(input.storage_location.clone(), "storage_location", 255)?;
    let notes = checked_inventory_optional_text(input.notes.clone(), "notes", 4096)?;
    let currency = checked_inventory_optional_text(input.currency.clone(), "currency", 10)?;
    let schema_version =
        checked_inventory_optional_text(input.schema_version.clone(), "schema_version", 50)?;
    let source_system =
        checked_inventory_optional_text(input.source_system.clone(), "source_system", 100)?;
    let source_id = checked_inventory_optional_text(input.source_id.clone(), "source_id", 255)?;
    farm_manage_access(&organization_id, caller)?;
    check_farm_location(&organization_id, &location_id, None)?;

    let pure = kokonut_farm::InventoryItem {
        item_key: item_key.clone(),
        name: name.clone(),
        location_id: location_id.clone(),
        unit: input.unit,
        on_hand: Quantity::new(input.initial_on_hand).map_err(farm_input_error)?,
        reserved: Quantity::new(0).map_err(farm_input_error)?,
    }
    .checked()
    .map_err(farm_input_error)?;

    let storage_key = inventory_key(&organization_id, &item_key);
    if record_map_contains(&INVENTORY_ITEMS, &storage_key) {
        return Err(CoreError::AlreadyExists);
    }

    let created_at_ns = api::time();
    let result = InventoryItem {
        organization_id: organization_id.clone(),
        item_key: item_key.clone(),
        name,
        location_id,
        unit: pure.unit,
        on_hand: pure.on_hand.minor_units,
        reserved: pure.reserved.minor_units,
        evidence_refs: evidence_refs.clone(),
        source_record: source_record.clone(),
        source_version,
        created_by: caller,
        created_at_ns,
        updated_at_ns: created_at_ns,
        item_type: input.item_type,
        supplier,
        storage_location,
        notes,
        unit_cost_ten_thousandths: input.unit_cost_ten_thousandths,
        total_cost_hundredths: input.total_cost_hundredths,
        currency,
        schema_version,
        source_system,
        source_id,
    };
    let event = inventory_event(
        &item_key,
        InventoryEventType::Created,
        input.initial_on_hand,
        input.unit,
        caller,
        None,
        evidence_refs,
        source_record,
        source_version,
        None,
        created_at_ns,
        &idempotency_key,
    );
    let receipt_bytes = encode_record(&InventoryCreateReceipt {
        input,
        result: result.clone(),
    })?;
    save_inventory_item(&result)?;
    append_inventory_event(&organization_id, event.clone())?;
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        event.kind.as_str(),
        inventory_audit_subject(&organization_id, &item_key),
        created_at_ns,
    )?;
    #[cfg(feature = "budget-instrumentation")]
    phase6_budget(
        "inventory_create",
        phase6_instructions_before,
        phase6_stable_pages_before,
    );

    Ok(result)
}

#[allow(clippy::too_many_arguments)]
fn apply_inventory_quantity(
    operation: &str,
    caller: Principal,
    organization_id: String,
    item_key: String,
    amount: u64,
    kind: InventoryEventType,
    reason: Option<String>,
    evidence_refs: Vec<String>,
    corrects_event_key: Option<String>,
    idempotency_key: String,
    mutation: impl FnOnce(&mut kokonut_farm::InventoryItem, Quantity) -> Result<(), FarmError>,
) -> ApiResult<InventoryItem> {
    let item_key = checked_inventory_id(&item_key, "item_key")?;
    let amount = checked_amount(amount, "amount")?;
    let checked_reason = checked_inventory_reason(reason.clone())?;
    let checked_evidence = checked_inventory_evidence(evidence_refs.clone())?;
    let checked_corrects =
        checked_inventory_optional(corrects_event_key.clone(), "corrects_event_key")?;
    let request_json = inventory_request_json(&serde_json::json!({
        "organization_id": organization_id, "item_key": item_key, "amount": amount,
        "kind": kind.as_str(), "reason": reason, "evidence_refs": evidence_refs, "corrects_event_key": corrects_event_key,
    }))?;
    if let Some(replay) = inventory_replay(operation, caller, &idempotency_key, &request_json)? {
        return Ok(replay);
    }

    let mut record = load_inventory_item(&organization_id, &item_key)?;
    let mut pure = pure_inventory(&record);
    let quantity = Quantity::new(amount).map_err(farm_input_error)?;
    mutation(&mut pure, quantity).map_err(farm_input_error)?;
    let now = api::time();
    sync_inventory(&mut record, pure, now);
    let event = inventory_event(
        &item_key,
        kind,
        amount,
        record.unit,
        caller,
        checked_reason,
        checked_evidence,
        None,
        None,
        checked_corrects,
        now,
        &idempotency_key,
    );
    commit_inventory_mutation(
        operation,
        caller,
        &idempotency_key,
        request_json,
        record,
        event,
        now,
    )
}

fn inventory_access(
    caller: Principal,
    organization_id: &str,
    idempotency_key: &str,
) -> ApiResult<()> {
    reject_registered_agent(caller)?;
    validate_idempotency_key(idempotency_key)?;
    farm_manage_access(organization_id, caller)
}

fn inventory_review_access(
    caller: Principal,
    organization_id: &str,
    idempotency_key: &str,
) -> ApiResult<()> {
    reject_registered_agent(caller)?;
    validate_idempotency_key(idempotency_key)?;
    farm_review_access(organization_id, caller)
}

#[update]
fn reserve_inventory(
    organization_id: String,
    item_key: String,
    amount: u64,
    reason: Option<String>,
    evidence_refs: Vec<String>,
    idempotency_key: String,
) -> ApiResult<InventoryItem> {
    let caller = authenticated_caller()?;
    inventory_access(caller, &organization_id, &idempotency_key)?;
    apply_inventory_quantity(
        "inventory_reserve",
        caller,
        organization_id,
        item_key,
        amount,
        InventoryEventType::Reserved,
        reason,
        evidence_refs,
        None,
        idempotency_key,
        |item, quantity| item.reserve(quantity),
    )
}
#[update]
fn release_inventory(
    organization_id: String,
    item_key: String,
    amount: u64,
    reason: Option<String>,
    evidence_refs: Vec<String>,
    idempotency_key: String,
) -> ApiResult<InventoryItem> {
    let caller = authenticated_caller()?;
    inventory_access(caller, &organization_id, &idempotency_key)?;
    apply_inventory_quantity(
        "inventory_release",
        caller,
        organization_id,
        item_key,
        amount,
        InventoryEventType::Released,
        reason,
        evidence_refs,
        None,
        idempotency_key,
        |item, quantity| item.release(quantity),
    )
}
#[update]
fn consume_inventory(
    organization_id: String,
    item_key: String,
    amount: u64,
    reason: Option<String>,
    evidence_refs: Vec<String>,
    idempotency_key: String,
) -> ApiResult<InventoryItem> {
    let caller = authenticated_caller()?;
    inventory_access(caller, &organization_id, &idempotency_key)?;
    apply_inventory_quantity(
        "inventory_consume",
        caller,
        organization_id,
        item_key,
        amount,
        InventoryEventType::ConsumedReserved,
        reason,
        evidence_refs,
        None,
        idempotency_key,
        |item, quantity| item.consume_reserved(quantity),
    )
}
#[update]
fn consume_available_inventory(
    organization_id: String,
    item_key: String,
    amount: u64,
    reason: Option<String>,
    evidence_refs: Vec<String>,
    idempotency_key: String,
) -> ApiResult<InventoryItem> {
    let caller = authenticated_caller()?;
    inventory_access(caller, &organization_id, &idempotency_key)?;
    apply_inventory_quantity(
        "inventory_consume_available",
        caller,
        organization_id,
        item_key,
        amount,
        InventoryEventType::ConsumedAvailable,
        reason,
        evidence_refs,
        None,
        idempotency_key,
        |item, quantity| item.consume_available(quantity),
    )
}
#[update]
fn replenish_inventory(
    organization_id: String,
    item_key: String,
    amount: u64,
    reason: Option<String>,
    evidence_refs: Vec<String>,
    idempotency_key: String,
) -> ApiResult<InventoryItem> {
    let caller = authenticated_caller()?;
    inventory_access(caller, &organization_id, &idempotency_key)?;
    apply_inventory_quantity(
        "inventory_replenish",
        caller,
        organization_id,
        item_key,
        amount,
        InventoryEventType::Replenished,
        reason,
        evidence_refs,
        None,
        idempotency_key,
        |item, quantity| item.replenish(quantity),
    )
}
#[update]
fn record_inventory_loss(
    organization_id: String,
    item_key: String,
    amount: u64,
    reason: String,
    evidence_refs: Vec<String>,
    idempotency_key: String,
) -> ApiResult<InventoryItem> {
    let caller = authenticated_caller()?;
    inventory_access(caller, &organization_id, &idempotency_key)?;
    apply_inventory_quantity(
        "inventory_loss",
        caller,
        organization_id,
        item_key,
        amount,
        InventoryEventType::Loss,
        Some(reason),
        evidence_refs,
        None,
        idempotency_key,
        |item, quantity| item.consume_available(quantity),
    )
}

#[update]
fn reconcile_inventory(
    organization_id: String,
    item_key: String,
    counted_on_hand: u64,
    reason: String,
    evidence_refs: Vec<String>,
    idempotency_key: String,
) -> ApiResult<InventoryItem> {
    let caller = authenticated_caller()?;
    inventory_review_access(caller, &organization_id, &idempotency_key)?;
    let item_key = checked_inventory_id(&item_key, "item_key")?;
    let checked_reason = checked_inventory_text(&reason, "reason", kokonut_farm::MAX_TEXT_BYTES)?;
    let checked_evidence = checked_inventory_evidence(evidence_refs.clone())?;
    let request_json = inventory_request_json(&serde_json::json!({
        "organization_id": organization_id, "item_key": item_key, "counted_on_hand": counted_on_hand,
        "reason": reason, "evidence_refs": evidence_refs,
    }))?;
    if let Some(replay) = inventory_replay(
        "inventory_reconcile",
        caller,
        &idempotency_key,
        &request_json,
    )? {
        return Ok(replay);
    }

    let mut record = load_inventory_item(&organization_id, &item_key)?;
    if counted_on_hand < record.reserved {
        return Err(CoreError::InvalidInput(
            "counted_on_hand cannot be below reserved".to_owned(),
        ));
    }
    let before = record.on_hand;
    let (kind, amount) = if counted_on_hand > before {
        (
            InventoryEventType::ReconciliationIncrease,
            counted_on_hand - before,
        )
    } else if counted_on_hand < before {
        (
            InventoryEventType::ReconciliationDecrease,
            before - counted_on_hand,
        )
    } else {
        (InventoryEventType::ReconciliationNoChange, 0)
    };
    let now = api::time();
    record.on_hand = counted_on_hand;
    record.updated_at_ns = now;
    let event = inventory_event(
        &item_key,
        kind,
        amount,
        record.unit,
        caller,
        Some(checked_reason),
        checked_evidence,
        None,
        None,
        None,
        now,
        &idempotency_key,
    );
    commit_inventory_mutation(
        "inventory_reconcile",
        caller,
        &idempotency_key,
        request_json,
        record,
        event,
        now,
    )
}

#[allow(clippy::too_many_arguments)]
#[update]
fn adjust_inventory(
    organization_id: String,
    item_key: String,
    direction: InventoryAdjustmentDirection,
    amount: u64,
    reason: String,
    evidence_refs: Vec<String>,
    corrects_event_key: Option<String>,
    idempotency_key: String,
) -> ApiResult<InventoryItem> {
    let caller = authenticated_caller()?;
    inventory_access(caller, &organization_id, &idempotency_key)?;
    let checked_reason = checked_inventory_text(&reason, "reason", kokonut_farm::MAX_TEXT_BYTES)?;
    let evidence = evidence_refs;
    match direction {
        InventoryAdjustmentDirection::Increase => apply_inventory_quantity(
            "inventory_adjust",
            caller,
            organization_id,
            item_key,
            amount,
            InventoryEventType::AdjustedIncrease,
            Some(checked_reason),
            evidence,
            corrects_event_key,
            idempotency_key,
            |item, quantity| item.replenish(quantity),
        ),
        InventoryAdjustmentDirection::Decrease => apply_inventory_quantity(
            "inventory_adjust",
            caller,
            organization_id,
            item_key,
            amount,
            InventoryEventType::AdjustedDecrease,
            Some(checked_reason),
            evidence,
            corrects_event_key,
            idempotency_key,
            |item, quantity| item.consume_available(quantity),
        ),
    }
}

#[query]
fn get_inventory_item(organization_id: String, item_key: String) -> ApiResult<InventoryItem> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    load_inventory_item(&organization_id, &item_key)
}

#[query]
fn list_inventory_items(
    organization_id: String,
    after_item_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<InventoryItemPage> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let limit = resolve_page_limit(limit)?;
    let prefix = format!("inventoryitem:{organization_id}:");
    let start = match after_item_key.as_deref() {
        Some(after) => RangeBound::Excluded(inventory_key(&organization_id, after)),
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = INVENTORY_ITEMS.with(|items| {
        let items = items.borrow();
        items
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<InventoryItem>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_item_key = if has_more {
        entries.last().map(|entry| entry.item_key.clone())
    } else {
        None
    };
    Ok(InventoryItemPage {
        entries,
        next_after_item_key,
        scanned,
    })
}

#[query]
fn list_inventory_events(
    organization_id: String,
    item_key: Option<String>,
    after_event_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<InventoryEventPage> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let limit = resolve_page_limit(limit)?;
    let prefix = match &item_key {
        Some(item_key) => format!("inventoryevent:{organization_id}:{item_key}:"),
        None => format!("inventoryevent:{organization_id}:"),
    };
    let start = match after_event_key.as_deref() {
        Some(after) => RangeBound::Excluded(inventory_event_storage_key(&organization_id, after)),
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = INVENTORY_EVENTS.with(|events| {
        let events = events.borrow();
        events
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<InventoryEvent>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_event_key = if has_more {
        entries.last().map(|entry| entry.event_key.clone())
    } else {
        None
    };
    Ok(InventoryEventPage {
        entries,
        next_after_event_key,
        scanned,
    })
}

// ----------------------------- Harvest -------------------------------------

fn load_harvest(organization_id: &str, harvest_key: &str) -> ApiResult<Harvest> {
    let key = harvest_storage_key(organization_id, harvest_key);
    let stored = record_map_get(&HARVEST, &key).ok_or(CoreError::NotFound)?;
    decode(&stored.0)
}
fn save_harvest(record: &Harvest) -> ApiResult<()> {
    let key = harvest_storage_key(&record.organization_id, &record.harvest_key);
    let bytes = encode_record(record)?;
    record_map_put(&HARVEST, key, bytes);
    Ok(())
}

#[update]
fn record_harvest(input: HarvestInput, idempotency_key: String) -> ApiResult<Harvest> {
    #[cfg(feature = "budget-instrumentation")]
    let phase6_instructions_before = phase6_instructions_before();
    #[cfg(feature = "budget-instrumentation")]
    let phase6_stable_pages_before = phase6_stable_pages_before();

    let caller = authenticated_human_update_caller(&idempotency_key)?;
    let receipt_key = receipt_key("harvest_create", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: HarvestCreateReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }

    let organization_id = checked_inventory_id(&input.organization_id, "organization_id")?;
    let harvest_key = checked_inventory_id(&input.harvest_key, "harvest_key")?;
    let location_id = checked_inventory_id(&input.location_id, "location_id")?;
    let plot_id = checked_inventory_optional(input.plot_id.clone(), "plot_id")?;
    let crop_cycle_id = checked_inventory_optional(input.crop_cycle_id.clone(), "crop_cycle_id")?;
    let evidence_refs = checked_inventory_evidence(input.evidence_refs.clone())?;
    let (source_record, source_version) =
        checked_inventory_source(input.source_record.clone(), input.source_version)?;
    let loss_reason = checked_inventory_reason(input.loss_reason.clone())?;
    let quality_grade = checked_inventory_optional(input.quality_grade.clone(), "quality_grade")?;
    let destination = checked_inventory_optional(input.destination.clone(), "destination")?;
    let notes = checked_inventory_optional_text(input.notes.clone(), "notes", 4096)?;
    let evidence_hashes = checked_harvest_evidence_hashes(input.evidence_hashes.clone())?;
    let schema_version =
        checked_inventory_optional_text(input.schema_version.clone(), "schema_version", 50)?;
    let source_system =
        checked_inventory_optional_text(input.source_system.clone(), "source_system", 100)?;
    let source_id = checked_inventory_optional_text(input.source_id.clone(), "source_id", 255)?;
    farm_manage_access(&organization_id, caller)?;
    check_farm_location(&organization_id, &location_id, plot_id.as_deref())?;

    let pure = HarvestKernel {
        harvest_key: harvest_key.clone(),
        location_id: location_id.clone(),
        crop_cycle_id: crop_cycle_id.clone(),
        plot_id: plot_id.clone(),
        harvest_date: input.harvest_date.clone(),
        quantity: Quantity::new(input.quantity).map_err(farm_input_error)?,
        unit: input.unit,
        loss_quantity: match input.loss_quantity {
            Some(amount) => Some(Quantity::new(amount).map_err(farm_input_error)?),
            None => None,
        },
        loss_reason: loss_reason.clone(),
        quality_grade: quality_grade.clone(),
        destination: destination.clone(),
        evidence_refs: evidence_refs.clone(),
        source_record: source_record.clone(),
        source_version,
    }
    .checked()
    .map_err(farm_input_error)?;

    let storage_key = harvest_storage_key(&organization_id, &harvest_key);
    if record_map_contains(&HARVEST, &storage_key) {
        return Err(CoreError::AlreadyExists);
    }
    let created_at_ns = api::time();
    let result = Harvest {
        organization_id: organization_id.clone(),
        harvest_key: harvest_key.clone(),
        location_id,
        plot_id,
        crop_cycle_id,
        harvest_date: pure.harvest_date,
        quantity: pure.quantity.minor_units,
        unit: pure.unit,
        loss_quantity: pure.loss_quantity.map(|quantity| quantity.minor_units),
        loss_reason: pure.loss_reason,
        quality_grade: pure.quality_grade,
        destination: pure.destination,
        evidence_refs: pure.evidence_refs,
        source_record: pure.source_record,
        source_version: pure.source_version,
        status: HarvestStatus::Draft,
        created_by: caller,
        submitted_by: None,
        reviewed_by: None,
        review_reason: None,
        created_at_ns,
        updated_at_ns: created_at_ns,
        notes,
        evidence_hashes,
        loss_estimated_value_hundredths: input.loss_estimated_value_hundredths,
        loss_unit: input.loss_unit,
        schema_version,
        source_system,
        source_id,
    };
    let receipt_bytes = encode_record(&HarvestCreateReceipt {
        input,
        result: result.clone(),
    })?;
    save_harvest(&result)?;
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "harvest_created",
        harvest_audit_subject(&organization_id, &harvest_key),
        created_at_ns,
    )?;
    #[cfg(feature = "budget-instrumentation")]
    phase6_budget(
        "harvest_record",
        phase6_instructions_before,
        phase6_stable_pages_before,
    );

    Ok(result)
}

#[update]
fn submit_harvest(
    organization_id: String,
    harvest_key: String,
    reason: Option<String>,
    idempotency_key: String,
) -> ApiResult<Harvest> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    farm_manage_access(&organization_id, caller)?;
    let checked_reason = checked_inventory_reason(reason.clone())?;
    let receipt_key = receipt_key("harvest_submit", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: HarvestTransitionReceipt = decode(&bytes.0)?;
        if receipt.organization_id != organization_id
            || receipt.harvest_key != harvest_key
            || receipt.reason != reason
        {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let mut record = load_harvest(&organization_id, &harvest_key)?;
    if record.status != HarvestStatus::Draft {
        return Err(CoreError::InvalidInput(
            "harvest submit requires Draft".to_owned(),
        ));
    }
    let now = api::time();
    record.status = HarvestStatus::Submitted;
    record.submitted_by = Some(caller);
    record.updated_at_ns = now;
    save_harvest(&record)?;
    let _ = checked_reason;
    let receipt = HarvestTransitionReceipt {
        organization_id: organization_id.clone(),
        harvest_key: harvest_key.clone(),
        reason,
        result: record.clone(),
    };
    let bytes = encode_record(&receipt)?;
    insert_idempotency_receipt(receipt_key, bytes);
    record_audit(
        caller,
        "harvest_submitted",
        harvest_audit_subject(&organization_id, &harvest_key),
        now,
    )?;
    Ok(record)
}

#[update]
fn verify_harvest(
    organization_id: String,
    harvest_key: String,
    reason: Option<String>,
    idempotency_key: String,
) -> ApiResult<Harvest> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    farm_review_access(&organization_id, caller)?;
    let checked_reason = checked_inventory_reason(reason.clone())?;
    let receipt_key = receipt_key("harvest_verify", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: HarvestTransitionReceipt = decode(&bytes.0)?;
        if receipt.organization_id != organization_id
            || receipt.harvest_key != harvest_key
            || receipt.reason != reason
        {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let mut record = load_harvest(&organization_id, &harvest_key)?;
    if record.status != HarvestStatus::Submitted {
        return Err(CoreError::InvalidInput(
            "harvest verify requires Submitted".to_owned(),
        ));
    }
    if record.created_by == caller || record.submitted_by == Some(caller) {
        return Err(CoreError::InvalidInput(
            "creator cannot verify or approve own record".to_owned(),
        ));
    }
    let now = api::time();
    record.status = HarvestStatus::Verified;
    record.reviewed_by = Some(caller);
    record.review_reason = checked_reason;
    record.updated_at_ns = now;
    save_harvest(&record)?;
    let receipt = HarvestTransitionReceipt {
        organization_id: organization_id.clone(),
        harvest_key: harvest_key.clone(),
        reason,
        result: record.clone(),
    };
    let bytes = encode_record(&receipt)?;
    insert_idempotency_receipt(receipt_key, bytes);
    record_audit(
        caller,
        "harvest_verified",
        harvest_audit_subject(&organization_id, &harvest_key),
        now,
    )?;
    Ok(record)
}

#[update]
fn reject_harvest(
    organization_id: String,
    harvest_key: String,
    reason: String,
    idempotency_key: String,
) -> ApiResult<Harvest> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    farm_review_access(&organization_id, caller)?;
    let checked_reason = checked_inventory_text(&reason, "reason", kokonut_farm::MAX_TEXT_BYTES)?;
    let receipt_key = receipt_key("harvest_reject", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: HarvestTransitionReceipt = decode(&bytes.0)?;
        if receipt.organization_id != organization_id
            || receipt.harvest_key != harvest_key
            || receipt.reason.as_deref() != Some(reason.as_str())
        {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let mut record = load_harvest(&organization_id, &harvest_key)?;
    if record.status != HarvestStatus::Draft
        && record.status != HarvestStatus::Submitted
        && record.status != HarvestStatus::Verified
    {
        return Err(CoreError::InvalidInput(
            "harvest reject requires Draft, Submitted, or Verified".to_owned(),
        ));
    }
    if record.created_by == caller || record.submitted_by == Some(caller) {
        return Err(CoreError::InvalidInput(
            "creator cannot reject own record independently".to_owned(),
        ));
    }
    let now = api::time();
    record.status = HarvestStatus::Rejected;
    record.reviewed_by = Some(caller);
    record.review_reason = Some(checked_reason);
    record.updated_at_ns = now;
    save_harvest(&record)?;
    let receipt = HarvestTransitionReceipt {
        organization_id: organization_id.clone(),
        harvest_key: harvest_key.clone(),
        reason: Some(reason.clone()),
        result: record.clone(),
    };
    let bytes = encode_record(&receipt)?;
    insert_idempotency_receipt(receipt_key, bytes);
    record_audit(
        caller,
        "harvest_rejected",
        harvest_audit_subject(&organization_id, &harvest_key),
        now,
    )?;
    Ok(record)
}

// Human publication gate; no public projection is emitted and analytics/export
// consumers remain separate owner-gated parity work.
#[update]
fn publish_harvest(
    organization_id: String,
    harvest_key: String,
    reason: Option<String>,
    idempotency_key: String,
) -> ApiResult<Harvest> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    farm_review_access(&organization_id, caller)?;
    let _ = checked_inventory_reason(reason.clone())?;
    let receipt_key = receipt_key("harvest_publish", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: HarvestTransitionReceipt = decode(&bytes.0)?;
        if receipt.organization_id != organization_id
            || receipt.harvest_key != harvest_key
            || receipt.reason != reason
        {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let mut record = load_harvest(&organization_id, &harvest_key)?;
    if record.status != HarvestStatus::Verified {
        return Err(CoreError::InvalidInput(
            "harvest publish requires Verified".to_owned(),
        ));
    }
    if record.created_by == caller || record.submitted_by == Some(caller) {
        return Err(CoreError::InvalidInput(
            "creator cannot publish own record independently".to_owned(),
        ));
    }
    let now = api::time();
    record.status = HarvestStatus::Published;
    record.updated_at_ns = now;
    save_harvest(&record)?;
    let receipt = HarvestTransitionReceipt {
        organization_id: organization_id.clone(),
        harvest_key: harvest_key.clone(),
        reason,
        result: record.clone(),
    };
    let bytes = encode_record(&receipt)?;
    insert_idempotency_receipt(receipt_key, bytes);
    record_audit(
        caller,
        "harvest_published",
        harvest_audit_subject(&organization_id, &harvest_key),
        now,
    )?;
    Ok(record)
}

#[query]
fn get_harvest(organization_id: String, harvest_key: String) -> ApiResult<Harvest> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    load_harvest(&organization_id, &harvest_key)
}

#[query]
fn list_harvest(
    organization_id: String,
    after_harvest_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<HarvestPage> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let limit = resolve_page_limit(limit)?;
    let prefix = format!("harvest:{organization_id}:");
    let start = match after_harvest_key.as_deref() {
        Some(after) => RangeBound::Excluded(harvest_storage_key(&organization_id, after)),
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = HARVEST.with(|harvest| {
        let harvest = harvest.borrow();
        harvest
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<Harvest>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_harvest_key = if has_more {
        entries.last().map(|entry| entry.harvest_key.clone())
    } else {
        None
    };
    Ok(HarvestPage {
        entries,
        next_after_harvest_key,
        scanned,
    })
}

/// Analytics reporting source: one bounded filtered snapshot of Verified and
/// Published harvest loss metadata (first 512 organization harvest records,
/// location/date/status filtered), serialized as length-prefixed fixed metadata
/// rows for the configured Analytics integration canister on behalf of the
/// authenticated report requester.
#[update]
fn analytics_harvest_loss_summary(
    organization_id: String,
    location_id: String,
    harvest_date_from: Option<String>,
    harvest_date_to: Option<String>,
    principal: Principal,
) -> ApiResult<Vec<String>> {
    let (organization_id, location_id) =
        analytics_summary_source_scope(&organization_id, &location_id, None, None, principal)?;
    let harvest_date_from = harvest_date_from
        .map(|value| checked_organic_required_date(&value, "harvest_date_from"))
        .transpose()?;
    let harvest_date_to = harvest_date_to
        .map(|value| checked_organic_required_date(&value, "harvest_date_to"))
        .transpose()?;
    if let (Some(from), Some(to)) = (&harvest_date_from, &harvest_date_to) {
        if from.as_str() > to.as_str() {
            return Err(CoreError::InvalidInput(
                "harvest_date_from must not exceed harvest_date_to".to_owned(),
            ));
        }
    }
    let prefix = format!("harvest:{organization_id}:");
    HARVEST.with(|records| {
        let records = records.borrow();
        let mut rows = Vec::new();
        for entry in records
            .range((RangeBound::Included(prefix.clone()), RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(512)
        {
            let record = decode::<Harvest>(&entry.value().0)?;
            if record.location_id != location_id {
                continue;
            }
            let status = match record.status {
                HarvestStatus::Verified => "verified",
                HarvestStatus::Published => "published",
                _ => continue,
            };
            if !valid_organic_calendar_date(&record.harvest_date) {
                return Err(CoreError::InvalidInput(
                    "harvest_date must be a valid YYYY-MM-DD date".to_owned(),
                ));
            }
            if harvest_date_from
                .as_deref()
                .is_some_and(|from| record.harvest_date.as_str() < from)
                || harvest_date_to
                    .as_deref()
                    .is_some_and(|to| record.harvest_date.as_str() > to)
            {
                continue;
            }
            rows.push(format!(
                "{}:{}|{}|{}|{}|{}|{}|{}|{}",
                record.harvest_key.len(),
                record.harvest_key,
                record.harvest_date,
                record.quantity,
                record.unit.as_str(),
                record
                    .loss_quantity
                    .map(|value| value.to_string())
                    .unwrap_or_default(),
                record
                    .loss_estimated_value_hundredths
                    .map(|value| value.to_string())
                    .unwrap_or_default(),
                record.loss_unit.map(|unit| unit.as_str()).unwrap_or(""),
                status
            ));
        }
        Ok(rows)
    })
}

/// Bounded metadata rows for the Traceability batch/certificate summary.
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct TraceabilityBatchSummaryEntry {
    pub batch_key: String,
    pub name: String,
    pub plot_id: Option<String>,
    pub crop_cycle_id: Option<String>,
    pub harvest_key: Option<String>,
    pub quantity: u64,
    pub unit: String,
    pub harvest_date: String,
    pub crop_name: Option<String>,
    pub variety: Option<String>,
    pub organic: Option<bool>,
    pub expiry_date: Option<String>,
    pub origin_farm_name: Option<String>,
    pub status: String,
}

/// Bounded metadata rows for certificate events in the Traceability summary.
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct TraceabilityCertificateSummaryEntry {
    pub event_key: String,
    pub batch_key: String,
    pub certificate_key: String,
    pub name: String,
    pub issuing_body: String,
    pub certificate_number: Option<String>,
    pub issued_date: String,
    pub expiry_date: Option<String>,
    pub scope: Option<String>,
    pub scope_areas: Vec<String>,
    pub status: String,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct TraceabilityBatchCertificateSummarySnapshot {
    pub batches: Vec<TraceabilityBatchSummaryEntry>,
    pub certificates: Vec<TraceabilityCertificateSummaryEntry>,
}

fn traceability_summary_checked_date(value: &str, field: &str) -> ApiResult<String> {
    if !valid_organic_calendar_date(value) {
        return Err(CoreError::InvalidInput(format!(
            "{field} must be a valid YYYY-MM-DD date"
        )));
    }
    Ok(value.to_owned())
}

/// Analytics reporting source: one bounded snapshot of batches and certificate
/// event metadata (first 512 raw batch records and first 512 raw event records,
/// location/date filtered), with strict Gregorian validation of every emitted
/// stored date and fail-closed candidate handling for the configured Analytics
/// integration canister on behalf of the authenticated report requester.
#[update]
fn analytics_traceability_summary(
    organization_id: String,
    location_id: String,
    harvest_date_from: Option<String>,
    harvest_date_to: Option<String>,
    principal: Principal,
) -> ApiResult<TraceabilityBatchCertificateSummarySnapshot> {
    let (organization_id, location_id) =
        analytics_summary_source_scope(&organization_id, &location_id, None, None, principal)?;
    let harvest_date_from = harvest_date_from
        .map(|value| checked_organic_required_date(&value, "harvest_date_from"))
        .transpose()?;
    let harvest_date_to = harvest_date_to
        .map(|value| checked_organic_required_date(&value, "harvest_date_to"))
        .transpose()?;
    if let (Some(from), Some(to)) = (&harvest_date_from, &harvest_date_to) {
        if from.as_str() > to.as_str() {
            return Err(CoreError::InvalidInput(
                "harvest_date_from must not exceed harvest_date_to".to_owned(),
            ));
        }
    }
    let mut batches = Vec::new();
    let batch_prefix = format!("traceabilitybatch:{organization_id}:");
    TRACEABILITY_BATCHES.with(|records| -> ApiResult<()> {
        let records = records.borrow();
        for entry in records
            .range((
                RangeBound::Included(batch_prefix.clone()),
                RangeBound::Unbounded,
            ))
            .take_while(|entry| entry.key().starts_with(&batch_prefix))
            .take(512)
        {
            let record = decode::<Batch>(&entry.value().0)?;
            if record.location_id != location_id {
                continue;
            }
            let harvest_date =
                traceability_summary_checked_date(&record.harvest_date, "harvest_date")?;
            let expiry_date = record
                .expiry_date
                .as_deref()
                .map(|value| traceability_summary_checked_date(value, "expiry_date"))
                .transpose()?;
            if harvest_date_from
                .as_deref()
                .is_some_and(|from| harvest_date.as_str() < from)
                || harvest_date_to
                    .as_deref()
                    .is_some_and(|to| harvest_date.as_str() > to)
            {
                continue;
            }
            batches.push(TraceabilityBatchSummaryEntry {
                batch_key: record.batch_key,
                name: record.name,
                plot_id: record.plot_id,
                crop_cycle_id: record.crop_cycle_id,
                harvest_key: record.harvest_key,
                quantity: record.quantity,
                unit: record.unit.as_str().to_owned(),
                harvest_date,
                crop_name: record.crop_name,
                variety: record.variety,
                organic: record.organic,
                expiry_date,
                origin_farm_name: record.origin_farm_name,
                status: record.status.as_str().to_owned(),
            });
        }
        Ok(())
    })?;
    let mut certificates = Vec::new();
    let event_prefix = format!("traceabilityevent:{organization_id}:");
    TRACEABILITY_EVENTS.with(|events| -> ApiResult<()> {
        let events = events.borrow();
        for entry in events
            .range((
                RangeBound::Included(event_prefix.clone()),
                RangeBound::Unbounded,
            ))
            .take_while(|entry| entry.key().starts_with(&event_prefix))
            .take(512)
        {
            let event = decode::<TraceabilityEvent>(&entry.value().0)?;
            if event.kind != TraceabilityEventType::Certificate {
                continue;
            }
            let TraceabilityEvent {
                event_key,
                batch_key,
                detail,
                ..
            } = event;
            let TraceabilityDetail::Certificate(detail) = detail else {
                continue;
            };
            let batch = load_batch(&organization_id, &batch_key).map_err(|error| match error {
                CoreError::NotFound => {
                    CoreError::InvalidInput("traceability certificate batch is missing".to_owned())
                }
                other => other,
            })?;
            if batch.location_id != location_id {
                continue;
            }
            let batch_harvest_date =
                traceability_summary_checked_date(&batch.harvest_date, "harvest_date")?;
            if let Some(expiry) = batch.expiry_date.as_deref() {
                let _ = traceability_summary_checked_date(expiry, "expiry_date")?;
            }
            let issued_date =
                traceability_summary_checked_date(&detail.issued_date, "issued_date")?;
            let expiry_date = detail
                .expiry_date
                .as_deref()
                .map(|value| traceability_summary_checked_date(value, "expiry_date"))
                .transpose()?;
            if harvest_date_from
                .as_deref()
                .is_some_and(|from| batch_harvest_date.as_str() < from)
                || harvest_date_to
                    .as_deref()
                    .is_some_and(|to| batch_harvest_date.as_str() > to)
            {
                continue;
            }
            let status = match load_or_initialize_traceability_record_status(
                &organization_id,
                &batch_key,
                TraceabilityEventType::Certificate,
                &detail.certificate_key,
            )? {
                TraceabilityLifecycleStatus::Certificate(status) => status,
                _ => {
                    return Err(CoreError::InvalidInput(
                        "certificate lifecycle status mismatch".to_owned(),
                    ))
                }
            };
            certificates.push(TraceabilityCertificateSummaryEntry {
                event_key,
                batch_key,
                certificate_key: detail.certificate_key,
                name: detail.name,
                issuing_body: detail.issuing_body,
                certificate_number: detail.certificate_number,
                issued_date,
                expiry_date,
                scope: detail.scope,
                scope_areas: detail.scope_areas,
                status: status.as_str().to_owned(),
            });
        }
        Ok(())
    })?;
    Ok(TraceabilityBatchCertificateSummarySnapshot {
        batches,
        certificates,
    })
}

/// Analytics reporting source: one bounded organization-scoped snapshot of
/// durable workflow schedule metadata and outbox event metadata (first 512 raw
/// records per family), serialized as fixed JSON lines for the configured
/// Analytics integration canister on behalf of the authenticated requester.
#[update]
fn analytics_workflow_outbox_summary(
    organization_id: String,
    principal: Principal,
) -> ApiResult<Vec<String>> {
    integration_canister_caller(IntegrationDomain::Analytics)?;
    reject_registered_agent(principal)?;
    let organization_id = checked_inventory_id(&organization_id, "organization_id")?;
    let role = authorized_organization_role(&organization_id, principal)?;
    if !role_grants(role, Capability::ReadGovernance) {
        return Err(CoreError::NotFound);
    }
    let mut rows = Vec::new();
    let schedule_prefix = format!("workflowschedule:{organization_id}:");
    WORKFLOW_SCHEDULES.with(|schedules| -> ApiResult<()> {
        let schedules = schedules.borrow();
        for entry in schedules
            .range((
                RangeBound::Included(schedule_prefix.clone()),
                RangeBound::Unbounded,
            ))
            .take_while(|entry| entry.key().starts_with(&schedule_prefix))
            .take(512)
        {
            let stored = decode::<StoredWorkflowSchedule>(&entry.value().0)?;
            let run = stored.run;
            let row = serde_json::json!({
                "kind": "schedule",
                "run_id": run.run_id,
                "definition_id": run.definition_id,
                "due_at_ns": run.due_at_ns,
                "attempts": run.attempts,
                "status": run.status.as_str(),
                "lease_expires_at_ns": run.lease.as_ref().map(|lease| lease.expires_at_ns),
                "created_at_ns": run.created_at_ns,
                "updated_at_ns": run.updated_at_ns,
            });
            rows.push(serde_json::to_string(&row).map_err(|_| CoreError::StorageError)?);
        }
        Ok(())
    })?;
    let outbox_prefix = format!("workflowoutbox:{organization_id}:");
    WORKFLOW_OUTBOX.with(|outbox| -> ApiResult<()> {
        let outbox = outbox.borrow();
        for entry in outbox
            .range((
                RangeBound::Included(outbox_prefix.clone()),
                RangeBound::Unbounded,
            ))
            .take_while(|entry| entry.key().starts_with(&outbox_prefix))
            .take(512)
        {
            let event = decode::<kokonut_workflow::OutboxEvent>(&entry.value().0)?;
            let row = serde_json::json!({
                "kind": "outbox",
                "event_id": event.event_id,
                "idempotency_key": event.idempotency_key,
                "schema_version": event.schema_version,
                "payload_digest": event.payload_digest,
                "originating_workflow": event.originating_workflow,
                "status": event.status.as_str(),
                "attempts": event.attempts,
                "max_attempts": event.retry_policy.max_attempts(),
                "due_at_ns": event.due_at_ns,
                "poisoned": event.poisoned,
                "lease_expires_at_ns": event.lease.as_ref().map(|lease| lease.expires_at_ns),
                "created_at_ns": event.created_at_ns,
                "updated_at_ns": event.updated_at_ns,
                "delivered_at_ns": event.delivered_at_ns,
                "source_table": event.source_table,
                "source_id": event.source_id,
            });
            rows.push(serde_json::to_string(&row).map_err(|_| CoreError::StorageError)?);
        }
        Ok(())
    })?;
    Ok(rows)
}

// Phase 8 Wave 3 IH3 harvest handling records: bounded owner-managed record
// linked to an existing harvest. Adjacent organic certification workflow
// tables and raw source metadata remain deferred.
#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum HarvestHandlingType {
    Cleaning,
    Sorting,
    Grading,
    Drying,
    Processing,
    Packaging,
    Storage,
    Transport,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum HarvestContaminationRisk {
    Low,
    Medium,
    High,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct HarvestHandlingRecordInput {
    pub organization_id: String,
    pub handling_key: String,
    pub location_id: String,
    pub harvest_key: String,
    pub handling_date: String,
    pub handling_type: HarvestHandlingType,
    pub organic_segregated: Option<bool>,
    pub equipment_cleaned: Option<bool>,
    pub temperature_controlled: Option<bool>,
    pub buyer_requirements_met: Option<bool>,
    pub contamination_risk: Option<HarvestContaminationRisk>,
    pub storage_conditions: Option<String>,
    pub transport_conditions: Option<String>,
    pub organic_lot_number: Option<String>,
    pub notes: Option<String>,
    pub evidence_refs: Vec<String>,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct HarvestHandlingRecord {
    pub organization_id: String,
    pub handling_key: String,
    pub location_id: String,
    pub harvest_key: String,
    pub handling_date: String,
    pub handling_type: HarvestHandlingType,
    pub organic_segregated: Option<bool>,
    pub equipment_cleaned: Option<bool>,
    pub temperature_controlled: Option<bool>,
    pub buyer_requirements_met: Option<bool>,
    pub contamination_risk: Option<HarvestContaminationRisk>,
    pub storage_conditions: Option<String>,
    pub transport_conditions: Option<String>,
    pub organic_lot_number: Option<String>,
    pub notes: Option<String>,
    pub evidence_refs: Vec<String>,
    pub created_by: Principal,
    pub created_at_ns: u64,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct HarvestHandlingRecordPage {
    pub entries: Vec<HarvestHandlingRecord>,
    pub next_after_handling_key: Option<String>,
    pub scanned: u32,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct HarvestHandlingRecordCreateReceipt {
    input: HarvestHandlingRecordInput,
    result: HarvestHandlingRecord,
}

fn harvest_handling_storage_key(organization_id: &str, handling_key: &str) -> String {
    format!("harvesthandling:{organization_id}:{handling_key}")
}

fn harvest_handling_subject(organization_id: &str, handling_key: &str) -> AuditSubject {
    AuditSubject::farm_activity(format!("{organization_id}/harvest-handling/{handling_key}"))
}

fn load_harvest_handling_record(
    organization_id: &str,
    handling_key: &str,
) -> ApiResult<HarvestHandlingRecord> {
    let key = harvest_handling_storage_key(organization_id, handling_key);
    let stored = record_map_get(&HARVEST_HANDLING_RECORDS, &key).ok_or(CoreError::NotFound)?;
    decode(&stored.0)
}

#[update]
fn create_harvest_handling_record(
    input: HarvestHandlingRecordInput,
    idempotency_key: String,
) -> ApiResult<HarvestHandlingRecord> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    let receipt_key = receipt_key("harvest_handling_create", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: HarvestHandlingRecordCreateReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let organization_id = checked_inventory_id(&input.organization_id, "organization_id")?;
    let handling_key = checked_inventory_id(&input.handling_key, "handling_key")?;
    let location_id = checked_inventory_id(&input.location_id, "location_id")?;
    let harvest_key = checked_inventory_id(&input.harvest_key, "harvest_key")?;
    let handling_date = checked_certificate_date(&input.handling_date, "handling_date", true)?
        .ok_or_else(|| CoreError::InvalidInput("handling_date must not be empty".to_owned()))?;
    let storage_conditions = checked_inventory_optional_text(
        input.storage_conditions.clone(),
        "storage_conditions",
        200,
    )?;
    let transport_conditions = checked_inventory_optional_text(
        input.transport_conditions.clone(),
        "transport_conditions",
        200,
    )?;
    let organic_lot_number = checked_inventory_optional_text(
        input.organic_lot_number.clone(),
        "organic_lot_number",
        100,
    )?;
    let notes = checked_inventory_optional_text(input.notes.clone(), "notes", 4096)?;
    let evidence_refs = checked_inventory_evidence(input.evidence_refs.clone())?;
    farm_manage_access(&organization_id, caller)?;
    check_farm_location(&organization_id, &location_id, None)?;
    let _ = load_harvest(&organization_id, &harvest_key)?;
    let key = harvest_handling_storage_key(&organization_id, &handling_key);
    if record_map_contains(&HARVEST_HANDLING_RECORDS, &key) {
        return Err(CoreError::AlreadyExists);
    }
    let created_at_ns = api::time();
    let result = HarvestHandlingRecord {
        organization_id: organization_id.clone(),
        handling_key,
        location_id,
        harvest_key,
        handling_date,
        handling_type: input.handling_type,
        organic_segregated: input.organic_segregated,
        equipment_cleaned: input.equipment_cleaned,
        temperature_controlled: input.temperature_controlled,
        buyer_requirements_met: input.buyer_requirements_met,
        contamination_risk: input.contamination_risk,
        storage_conditions,
        transport_conditions,
        organic_lot_number,
        notes,
        evidence_refs,
        created_by: caller,
        created_at_ns,
    };
    let receipt_bytes = encode_record(&HarvestHandlingRecordCreateReceipt {
        input: input.clone(),
        result: result.clone(),
    })?;
    let record_bytes = encode_record(&result)?;
    record_map_put(
        &HARVEST_HANDLING_RECORDS,
        harvest_handling_storage_key(&result.organization_id, &result.handling_key),
        record_bytes,
    );
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "harvest_handling_record_created",
        harvest_handling_subject(&result.organization_id, &result.handling_key),
        created_at_ns,
    )?;
    Ok(result)
}

#[query]
fn get_harvest_handling_record(
    organization_id: String,
    handling_key: String,
) -> ApiResult<HarvestHandlingRecord> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let handling_key = checked_inventory_id(&handling_key, "handling_key")?;
    load_harvest_handling_record(&organization_id, &handling_key)
}

#[query]
fn list_harvest_handling_records(
    organization_id: String,
    after_handling_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<HarvestHandlingRecordPage> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let organization_id = checked_inventory_id(&organization_id, "organization_id")?;
    let limit = resolve_page_limit(limit)?;
    let prefix = format!("harvesthandling:{organization_id}:");
    let start = match after_handling_key.as_deref() {
        Some(after) => RangeBound::Excluded(harvest_handling_storage_key(&organization_id, after)),
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = HARVEST_HANDLING_RECORDS.with(|records| {
        let records = records.borrow();
        records
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<HarvestHandlingRecord>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_handling_key = if has_more {
        entries.last().map(|entry| entry.handling_key.clone())
    } else {
        None
    };
    Ok(HarvestHandlingRecordPage {
        entries,
        next_after_handling_key,
        scanned,
    })
}

// Phase 9 Inventory IH3b-1 organic certification, transition, checklist and
// readiness records. Bounded structured records; no score/formula/threshold,
// metadata/source_raw or public projection invented.
#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum OrganicCertificationType {
    Initial,
    Renewal,
    Extension,
}
#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum OrganicCertificationStatus {
    Planned,
    Preparing,
    Submitted,
    Inspected,
    Certified,
    Suspended,
    Revoked,
    Expired,
}
#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum OrganicCertificationScope {
    Full,
    Partial,
    Transitioning,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct OrganicCertificationRecordInput {
    pub organization_id: String,
    pub certification_key: String,
    pub location_id: String,
    pub standard: String,
    pub certification_type: OrganicCertificationType,
    pub certification_body: Option<String>,
    pub application_date: Option<String>,
    pub inspection_date: Option<String>,
    pub certification_date: Option<String>,
    pub expiration_date: Option<String>,
    pub certificate_number: Option<String>,
    pub status: OrganicCertificationStatus,
    pub scope: Option<OrganicCertificationScope>,
    pub scope_areas: Vec<String>,
    pub notes: Option<String>,
    pub evidence_refs: Vec<String>,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct OrganicCertificationRecord {
    pub organization_id: String,
    pub certification_key: String,
    pub location_id: String,
    pub standard: String,
    pub certification_type: OrganicCertificationType,
    pub certification_body: Option<String>,
    pub application_date: Option<String>,
    pub inspection_date: Option<String>,
    pub certification_date: Option<String>,
    pub expiration_date: Option<String>,
    pub certificate_number: Option<String>,
    pub status: OrganicCertificationStatus,
    pub scope: Option<OrganicCertificationScope>,
    pub scope_areas: Vec<String>,
    pub notes: Option<String>,
    pub evidence_refs: Vec<String>,
    pub created_by: Principal,
    pub created_at_ns: u64,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct OrganicCertificationRecordPage {
    pub entries: Vec<OrganicCertificationRecord>,
    pub next_after_certification_key: Option<String>,
    pub scanned: u32,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct OrganicCertificationRecordCreateReceipt {
    input: OrganicCertificationRecordInput,
    result: OrganicCertificationRecord,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum OrganicTransitionStatus {
    Planned,
    Active,
    Paused,
    Completed,
    Failed,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct OrganicTransitionPlanInput {
    pub organization_id: String,
    pub plan_key: String,
    pub location_id: String,
    pub plot_id: Option<String>,
    pub standard: String,
    pub transition_start_date: String,
    pub expected_certification_date: Option<String>,
    pub current_year: u32,
    pub total_years_required: u32,
    pub status: OrganicTransitionStatus,
    pub prohibited_substance_free_date: Option<String>,
    pub buffer_zone_established_date: Option<String>,
    pub record_keeping_ready_date: Option<String>,
    pub training_completed_date: Option<String>,
    pub organic_management_plan_date: Option<String>,
    pub readiness_score_hundredths: Option<u64>,
    pub barriers: Vec<String>,
    pub notes: Option<String>,
    pub evidence_refs: Vec<String>,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct OrganicTransitionPlan {
    pub organization_id: String,
    pub plan_key: String,
    pub location_id: String,
    pub plot_id: Option<String>,
    pub standard: String,
    pub transition_start_date: String,
    pub expected_certification_date: Option<String>,
    pub current_year: u32,
    pub total_years_required: u32,
    pub status: OrganicTransitionStatus,
    pub prohibited_substance_free_date: Option<String>,
    pub buffer_zone_established_date: Option<String>,
    pub record_keeping_ready_date: Option<String>,
    pub training_completed_date: Option<String>,
    pub organic_management_plan_date: Option<String>,
    pub readiness_score_hundredths: Option<u64>,
    pub barriers: Vec<String>,
    pub notes: Option<String>,
    pub evidence_refs: Vec<String>,
    pub created_by: Principal,
    pub created_at_ns: u64,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct OrganicTransitionPlanPage {
    pub entries: Vec<OrganicTransitionPlan>,
    pub next_after_plan_key: Option<String>,
    pub scanned: u32,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct OrganicTransitionPlanCreateReceipt {
    input: OrganicTransitionPlanInput,
    result: OrganicTransitionPlan,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum OrganicInspectionType {
    Initial,
    Renewal,
    FollowUp,
    Unannounced,
}
#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum OrganicChecklistResult {
    Pass,
    Conditional,
    Fail,
    Pending,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct OrganicComplianceChecklistInput {
    pub organization_id: String,
    pub checklist_key: String,
    pub location_id: String,
    pub certification_record_key: Option<String>,
    pub inspection_date: String,
    pub inspector_name: Option<String>,
    pub inspector_organization: Option<String>,
    pub inspection_type: OrganicInspectionType,
    pub checklist_items: Vec<String>,
    pub findings: Option<String>,
    pub non_conformances: Vec<String>,
    pub corrective_actions_required: Vec<String>,
    pub follow_up_date: Option<String>,
    pub overall_result: OrganicChecklistResult,
    pub notes: Option<String>,
    pub evidence_refs: Vec<String>,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct OrganicComplianceChecklist {
    pub organization_id: String,
    pub checklist_key: String,
    pub location_id: String,
    pub certification_record_key: Option<String>,
    pub inspection_date: String,
    pub inspector_name: Option<String>,
    pub inspector_organization: Option<String>,
    pub inspection_type: OrganicInspectionType,
    pub checklist_items: Vec<String>,
    pub findings: Option<String>,
    pub non_conformances: Vec<String>,
    pub corrective_actions_required: Vec<String>,
    pub follow_up_date: Option<String>,
    pub overall_result: OrganicChecklistResult,
    pub notes: Option<String>,
    pub evidence_refs: Vec<String>,
    pub created_by: Principal,
    pub created_at_ns: u64,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct OrganicComplianceChecklistPage {
    pub entries: Vec<OrganicComplianceChecklist>,
    pub next_after_checklist_key: Option<String>,
    pub scanned: u32,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct OrganicComplianceChecklistCreateReceipt {
    input: OrganicComplianceChecklistInput,
    result: OrganicComplianceChecklist,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct OrganicReadinessAssessmentInput {
    pub organization_id: String,
    pub assessment_key: String,
    pub location_id: String,
    pub assessment_date: String,
    pub standard: String,
    pub overall_score_hundredths: Option<u64>,
    pub transition_progress_pct_hundredths: Option<u64>,
    pub soil_health_score_hundredths: Option<u64>,
    pub input_compliance_pct_hundredths: Option<u64>,
    pub pest_management_score_hundredths: Option<u64>,
    pub biodiversity_score_hundredths: Option<u64>,
    pub buffer_zone_score_hundredths: Option<u64>,
    pub record_completeness_pct_hundredths: Option<u64>,
    pub training_completion_pct_hundredths: Option<u64>,
    pub harvest_segregation_score_hundredths: Option<u64>,
    pub barriers: Vec<String>,
    pub recommendations: Vec<String>,
    pub assessor: Option<String>,
    pub notes: Option<String>,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct OrganicReadinessAssessment {
    pub organization_id: String,
    pub assessment_key: String,
    pub location_id: String,
    pub assessment_date: String,
    pub standard: String,
    pub overall_score_hundredths: Option<u64>,
    pub transition_progress_pct_hundredths: Option<u64>,
    pub soil_health_score_hundredths: Option<u64>,
    pub input_compliance_pct_hundredths: Option<u64>,
    pub pest_management_score_hundredths: Option<u64>,
    pub biodiversity_score_hundredths: Option<u64>,
    pub buffer_zone_score_hundredths: Option<u64>,
    pub record_completeness_pct_hundredths: Option<u64>,
    pub training_completion_pct_hundredths: Option<u64>,
    pub harvest_segregation_score_hundredths: Option<u64>,
    pub barriers: Vec<String>,
    pub recommendations: Vec<String>,
    pub assessor: Option<String>,
    pub notes: Option<String>,
    pub created_by: Principal,
    pub created_at_ns: u64,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct OrganicReadinessAssessmentPage {
    pub entries: Vec<OrganicReadinessAssessment>,
    pub next_after_assessment_key: Option<String>,
    pub scanned: u32,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct OrganicReadinessAssessmentCreateReceipt {
    input: OrganicReadinessAssessmentInput,
    result: OrganicReadinessAssessment,
}

fn valid_organic_calendar_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    if !bytes
        .iter()
        .enumerate()
        .all(|(index, byte)| index == 4 || index == 7 || byte.is_ascii_digit())
    {
        return false;
    }
    let Ok(year) = value[0..4].parse::<u32>() else {
        return false;
    };
    let Ok(month) = value[5..7].parse::<u32>() else {
        return false;
    };
    let Ok(day) = value[8..10].parse::<u32>() else {
        return false;
    };
    if year == 0 || !(1..=12).contains(&month) || day == 0 {
        return false;
    }
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    day <= max_day
}
fn checked_organic_date(value: &str, field: &str, required: bool) -> ApiResult<Option<String>> {
    let Some(value) = checked_certificate_date(value, field, required)? else {
        return Ok(None);
    };
    if !valid_organic_calendar_date(&value) {
        return Err(CoreError::InvalidInput(format!(
            "{field} must be a valid YYYY-MM-DD date"
        )));
    }
    Ok(Some(value))
}
fn checked_organic_required_date(value: &str, field: &str) -> ApiResult<String> {
    checked_organic_date(value, field, true)?
        .ok_or_else(|| CoreError::InvalidInput(format!("{field} must not be empty")))
}
fn checked_organic_score(value: Option<u64>, field: &str) -> ApiResult<Option<u64>> {
    checked_quality_bounded_u64(value, field, 10_000)
}
fn checked_organic_year(value: u32, field: &str, min: u32, max: u32) -> ApiResult<u32> {
    if !(min..=max).contains(&value) {
        return Err(CoreError::InvalidInput(format!(
            "{field} must be between {min} and {max}"
        )));
    }
    Ok(value)
}

fn organic_certification_storage_key(organization_id: &str, key: &str) -> String {
    format!("organiccertification:{organization_id}:{key}")
}
fn organic_transition_storage_key(organization_id: &str, key: &str) -> String {
    format!("organictransitionplan:{organization_id}:{key}")
}
fn organic_checklist_storage_key(organization_id: &str, key: &str) -> String {
    format!("organiccompliancechecklist:{organization_id}:{key}")
}
fn organic_readiness_storage_key(organization_id: &str, key: &str) -> String {
    format!("organicreadinessassessment:{organization_id}:{key}")
}
fn load_organic_certification_record(
    organization_id: &str,
    key: &str,
) -> ApiResult<OrganicCertificationRecord> {
    let stored = record_map_get(
        &ORGANIC_CERTIFICATION_RECORDS,
        &organic_certification_storage_key(organization_id, key),
    )
    .ok_or(CoreError::NotFound)?;
    decode(&stored.0)
}
fn load_organic_transition_plan(
    organization_id: &str,
    key: &str,
) -> ApiResult<OrganicTransitionPlan> {
    let stored = record_map_get(
        &ORGANIC_TRANSITION_PLANS,
        &organic_transition_storage_key(organization_id, key),
    )
    .ok_or(CoreError::NotFound)?;
    decode(&stored.0)
}
fn load_organic_compliance_checklist(
    organization_id: &str,
    key: &str,
) -> ApiResult<OrganicComplianceChecklist> {
    let stored = record_map_get(
        &ORGANIC_COMPLIANCE_CHECKLISTS,
        &organic_checklist_storage_key(organization_id, key),
    )
    .ok_or(CoreError::NotFound)?;
    decode(&stored.0)
}
fn load_organic_readiness_assessment(
    organization_id: &str,
    key: &str,
) -> ApiResult<OrganicReadinessAssessment> {
    let stored = record_map_get(
        &ORGANIC_READINESS_ASSESSMENTS,
        &organic_readiness_storage_key(organization_id, key),
    )
    .ok_or(CoreError::NotFound)?;
    decode(&stored.0)
}

#[update]
fn create_organic_certification_record(
    input: OrganicCertificationRecordInput,
    idempotency_key: String,
) -> ApiResult<OrganicCertificationRecord> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    let receipt_key = receipt_key("organic_certification_create", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: OrganicCertificationRecordCreateReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let organization_id = checked_inventory_id(&input.organization_id, "organization_id")?;
    let certification_key = checked_inventory_id(&input.certification_key, "certification_key")?;
    let location_id = checked_inventory_id(&input.location_id, "location_id")?;
    let standard = checked_inventory_text(&input.standard, "standard", 100)?;
    let certification_body = checked_inventory_optional_text(
        input.certification_body.clone(),
        "certification_body",
        200,
    )?;
    let application_date = match input.application_date.clone() {
        Some(value) => checked_organic_date(&value, "application_date", true)?,
        None => None,
    };
    let inspection_date = match input.inspection_date.clone() {
        Some(value) => checked_organic_date(&value, "inspection_date", true)?,
        None => None,
    };
    let certification_date = match input.certification_date.clone() {
        Some(value) => checked_organic_date(&value, "certification_date", true)?,
        None => None,
    };
    let expiration_date = match input.expiration_date.clone() {
        Some(value) => checked_organic_date(&value, "expiration_date", true)?,
        None => None,
    };
    let certificate_number = checked_inventory_optional_text(
        input.certificate_number.clone(),
        "certificate_number",
        100,
    )?;
    let scope_areas = checked_inventory_evidence(input.scope_areas.clone())?;
    let notes = checked_inventory_optional_text(input.notes.clone(), "notes", 4096)?;
    let evidence_refs = checked_inventory_evidence(input.evidence_refs.clone())?;
    farm_manage_access(&organization_id, caller)?;
    check_farm_location(&organization_id, &location_id, None)?;
    let key = organic_certification_storage_key(&organization_id, &certification_key);
    if record_map_contains(&ORGANIC_CERTIFICATION_RECORDS, &key) {
        return Err(CoreError::AlreadyExists);
    }
    let created_at_ns = api::time();
    let result = OrganicCertificationRecord {
        organization_id: organization_id.clone(),
        certification_key,
        location_id,
        standard,
        certification_type: input.certification_type,
        certification_body,
        application_date,
        inspection_date,
        certification_date,
        expiration_date,
        certificate_number,
        status: input.status,
        scope: input.scope,
        scope_areas,
        notes,
        evidence_refs,
        created_by: caller,
        created_at_ns,
    };
    let receipt_bytes = encode_record(&OrganicCertificationRecordCreateReceipt {
        input: input.clone(),
        result: result.clone(),
    })?;
    let record_bytes = encode_record(&result)?;
    record_map_put(
        &ORGANIC_CERTIFICATION_RECORDS,
        organic_certification_storage_key(&result.organization_id, &result.certification_key),
        record_bytes,
    );
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "organic_certification_record_created",
        AuditSubject::farm_activity(format!(
            "{organization_id}/organic-certification/{}",
            result.certification_key
        )),
        created_at_ns,
    )?;
    Ok(result)
}

#[query]
fn get_organic_certification_record(
    organization_id: String,
    certification_key: String,
) -> ApiResult<OrganicCertificationRecord> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let certification_key = checked_inventory_id(&certification_key, "certification_key")?;
    load_organic_certification_record(&organization_id, &certification_key)
}

#[query]
fn list_organic_certification_records(
    organization_id: String,
    after_certification_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<OrganicCertificationRecordPage> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let organization_id = checked_inventory_id(&organization_id, "organization_id")?;
    let limit = resolve_page_limit(limit)?;
    let prefix = format!("organiccertification:{organization_id}:");
    let start = match after_certification_key.as_deref() {
        Some(after) => {
            RangeBound::Excluded(organic_certification_storage_key(&organization_id, after))
        }
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = ORGANIC_CERTIFICATION_RECORDS.with(|records| {
        let records = records.borrow();
        records
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<OrganicCertificationRecord>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_certification_key = if has_more {
        entries.last().map(|entry| entry.certification_key.clone())
    } else {
        None
    };
    Ok(OrganicCertificationRecordPage {
        entries,
        next_after_certification_key,
        scanned,
    })
}

#[allow(clippy::too_many_arguments)]
#[update]
fn create_organic_transition_plan(
    input: OrganicTransitionPlanInput,
    idempotency_key: String,
) -> ApiResult<OrganicTransitionPlan> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    let receipt_key = receipt_key("organic_transition_create", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: OrganicTransitionPlanCreateReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let organization_id = checked_inventory_id(&input.organization_id, "organization_id")?;
    let plan_key = checked_inventory_id(&input.plan_key, "plan_key")?;
    let location_id = checked_inventory_id(&input.location_id, "location_id")?;
    let plot_id = checked_inventory_optional(input.plot_id.clone(), "plot_id")?;
    let standard = checked_inventory_text(&input.standard, "standard", 100)?;
    let transition_start_date =
        checked_organic_required_date(&input.transition_start_date, "transition_start_date")?;
    let expected_certification_date = match input.expected_certification_date.clone() {
        Some(value) => checked_organic_date(&value, "expected_certification_date", true)?,
        None => None,
    };
    let current_year = checked_organic_year(input.current_year, "current_year", 1, 5)?;
    let total_years_required =
        checked_organic_year(input.total_years_required, "total_years_required", 2, 5)?;
    let milestone = |value: Option<String>, field: &str| -> ApiResult<Option<String>> {
        match value {
            Some(value) => checked_organic_date(&value, field, true),
            None => Ok(None),
        }
    };
    let prohibited_substance_free_date = milestone(
        input.prohibited_substance_free_date.clone(),
        "prohibited_substance_free_date",
    )?;
    let buffer_zone_established_date = milestone(
        input.buffer_zone_established_date.clone(),
        "buffer_zone_established_date",
    )?;
    let record_keeping_ready_date = milestone(
        input.record_keeping_ready_date.clone(),
        "record_keeping_ready_date",
    )?;
    let training_completed_date = milestone(
        input.training_completed_date.clone(),
        "training_completed_date",
    )?;
    let organic_management_plan_date = milestone(
        input.organic_management_plan_date.clone(),
        "organic_management_plan_date",
    )?;
    let readiness_score_hundredths = checked_organic_score(
        input.readiness_score_hundredths,
        "readiness_score_hundredths",
    )?;
    let barriers = checked_inventory_evidence(input.barriers.clone())?;
    let notes = checked_inventory_optional_text(input.notes.clone(), "notes", 4096)?;
    let evidence_refs = checked_inventory_evidence(input.evidence_refs.clone())?;
    farm_manage_access(&organization_id, caller)?;
    check_farm_location(&organization_id, &location_id, plot_id.as_deref())?;
    let key = organic_transition_storage_key(&organization_id, &plan_key);
    if record_map_contains(&ORGANIC_TRANSITION_PLANS, &key) {
        return Err(CoreError::AlreadyExists);
    }
    let created_at_ns = api::time();
    let result = OrganicTransitionPlan {
        organization_id: organization_id.clone(),
        plan_key,
        location_id,
        plot_id,
        standard,
        transition_start_date,
        expected_certification_date,
        current_year,
        total_years_required,
        status: input.status,
        prohibited_substance_free_date,
        buffer_zone_established_date,
        record_keeping_ready_date,
        training_completed_date,
        organic_management_plan_date,
        readiness_score_hundredths,
        barriers,
        notes,
        evidence_refs,
        created_by: caller,
        created_at_ns,
    };
    let receipt_bytes = encode_record(&OrganicTransitionPlanCreateReceipt {
        input: input.clone(),
        result: result.clone(),
    })?;
    let record_bytes = encode_record(&result)?;
    record_map_put(
        &ORGANIC_TRANSITION_PLANS,
        organic_transition_storage_key(&result.organization_id, &result.plan_key),
        record_bytes,
    );
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "organic_transition_plan_created",
        AuditSubject::farm_activity(format!(
            "{organization_id}/organic-transition/{}",
            result.plan_key
        )),
        created_at_ns,
    )?;
    Ok(result)
}

#[query]
fn get_organic_transition_plan(
    organization_id: String,
    plan_key: String,
) -> ApiResult<OrganicTransitionPlan> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let plan_key = checked_inventory_id(&plan_key, "plan_key")?;
    load_organic_transition_plan(&organization_id, &plan_key)
}

#[query]
fn list_organic_transition_plans(
    organization_id: String,
    after_plan_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<OrganicTransitionPlanPage> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let organization_id = checked_inventory_id(&organization_id, "organization_id")?;
    let limit = resolve_page_limit(limit)?;
    let prefix = format!("organictransitionplan:{organization_id}:");
    let start = match after_plan_key.as_deref() {
        Some(after) => {
            RangeBound::Excluded(organic_transition_storage_key(&organization_id, after))
        }
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = ORGANIC_TRANSITION_PLANS.with(|records| {
        let records = records.borrow();
        records
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<OrganicTransitionPlan>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_plan_key = if has_more {
        entries.last().map(|entry| entry.plan_key.clone())
    } else {
        None
    };
    Ok(OrganicTransitionPlanPage {
        entries,
        next_after_plan_key,
        scanned,
    })
}

#[update]
fn create_organic_compliance_checklist(
    input: OrganicComplianceChecklistInput,
    idempotency_key: String,
) -> ApiResult<OrganicComplianceChecklist> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    let receipt_key = receipt_key("organic_checklist_create", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: OrganicComplianceChecklistCreateReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let organization_id = checked_inventory_id(&input.organization_id, "organization_id")?;
    let checklist_key = checked_inventory_id(&input.checklist_key, "checklist_key")?;
    let location_id = checked_inventory_id(&input.location_id, "location_id")?;
    let certification_record_key = checked_inventory_optional(
        input.certification_record_key.clone(),
        "certification_record_key",
    )?;
    let inspection_date = checked_organic_required_date(&input.inspection_date, "inspection_date")?;
    let inspector_name =
        checked_inventory_optional_text(input.inspector_name.clone(), "inspector_name", 200)?;
    let inspector_organization = checked_inventory_optional_text(
        input.inspector_organization.clone(),
        "inspector_organization",
        200,
    )?;
    let checklist_items = checked_inventory_evidence(input.checklist_items.clone())?;
    let findings = checked_inventory_optional_text(input.findings.clone(), "findings", 4096)?;
    let non_conformances = checked_inventory_evidence(input.non_conformances.clone())?;
    let corrective_actions_required =
        checked_inventory_evidence(input.corrective_actions_required.clone())?;
    let follow_up_date = match input.follow_up_date.clone() {
        Some(value) => checked_organic_date(&value, "follow_up_date", true)?,
        None => None,
    };
    let notes = checked_inventory_optional_text(input.notes.clone(), "notes", 4096)?;
    let evidence_refs = checked_inventory_evidence(input.evidence_refs.clone())?;
    farm_manage_access(&organization_id, caller)?;
    check_farm_location(&organization_id, &location_id, None)?;
    if let Some(reference) = &certification_record_key {
        let _ = load_organic_certification_record(&organization_id, reference)?;
    }
    let key = organic_checklist_storage_key(&organization_id, &checklist_key);
    if record_map_contains(&ORGANIC_COMPLIANCE_CHECKLISTS, &key) {
        return Err(CoreError::AlreadyExists);
    }
    let created_at_ns = api::time();
    let result = OrganicComplianceChecklist {
        organization_id: organization_id.clone(),
        checklist_key,
        location_id,
        certification_record_key,
        inspection_date,
        inspector_name,
        inspector_organization,
        inspection_type: input.inspection_type,
        checklist_items,
        findings,
        non_conformances,
        corrective_actions_required,
        follow_up_date,
        overall_result: input.overall_result,
        notes,
        evidence_refs,
        created_by: caller,
        created_at_ns,
    };
    let receipt_bytes = encode_record(&OrganicComplianceChecklistCreateReceipt {
        input: input.clone(),
        result: result.clone(),
    })?;
    let record_bytes = encode_record(&result)?;
    record_map_put(
        &ORGANIC_COMPLIANCE_CHECKLISTS,
        organic_checklist_storage_key(&result.organization_id, &result.checklist_key),
        record_bytes,
    );
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "organic_compliance_checklist_created",
        AuditSubject::farm_activity(format!(
            "{organization_id}/organic-compliance/{}",
            result.checklist_key
        )),
        created_at_ns,
    )?;
    Ok(result)
}

#[query]
fn get_organic_compliance_checklist(
    organization_id: String,
    checklist_key: String,
) -> ApiResult<OrganicComplianceChecklist> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let checklist_key = checked_inventory_id(&checklist_key, "checklist_key")?;
    load_organic_compliance_checklist(&organization_id, &checklist_key)
}

#[query]
fn list_organic_compliance_checklists(
    organization_id: String,
    after_checklist_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<OrganicComplianceChecklistPage> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let organization_id = checked_inventory_id(&organization_id, "organization_id")?;
    let limit = resolve_page_limit(limit)?;
    let prefix = format!("organiccompliancechecklist:{organization_id}:");
    let start = match after_checklist_key.as_deref() {
        Some(after) => RangeBound::Excluded(organic_checklist_storage_key(&organization_id, after)),
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = ORGANIC_COMPLIANCE_CHECKLISTS.with(|records| {
        let records = records.borrow();
        records
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<OrganicComplianceChecklist>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_checklist_key = if has_more {
        entries.last().map(|entry| entry.checklist_key.clone())
    } else {
        None
    };
    Ok(OrganicComplianceChecklistPage {
        entries,
        next_after_checklist_key,
        scanned,
    })
}

#[update]
fn create_organic_readiness_assessment(
    input: OrganicReadinessAssessmentInput,
    idempotency_key: String,
) -> ApiResult<OrganicReadinessAssessment> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    let receipt_key = receipt_key("organic_readiness_create", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: OrganicReadinessAssessmentCreateReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let organization_id = checked_inventory_id(&input.organization_id, "organization_id")?;
    let assessment_key = checked_inventory_id(&input.assessment_key, "assessment_key")?;
    let location_id = checked_inventory_id(&input.location_id, "location_id")?;
    let assessment_date = checked_organic_required_date(&input.assessment_date, "assessment_date")?;
    let standard = checked_inventory_text(&input.standard, "standard", 100)?;
    let overall_score_hundredths =
        checked_organic_score(input.overall_score_hundredths, "overall_score_hundredths")?;
    let transition_progress_pct_hundredths = checked_organic_score(
        input.transition_progress_pct_hundredths,
        "transition_progress_pct_hundredths",
    )?;
    let soil_health_score_hundredths = checked_organic_score(
        input.soil_health_score_hundredths,
        "soil_health_score_hundredths",
    )?;
    let input_compliance_pct_hundredths = checked_organic_score(
        input.input_compliance_pct_hundredths,
        "input_compliance_pct_hundredths",
    )?;
    let pest_management_score_hundredths = checked_organic_score(
        input.pest_management_score_hundredths,
        "pest_management_score_hundredths",
    )?;
    let biodiversity_score_hundredths = checked_organic_score(
        input.biodiversity_score_hundredths,
        "biodiversity_score_hundredths",
    )?;
    let buffer_zone_score_hundredths = checked_organic_score(
        input.buffer_zone_score_hundredths,
        "buffer_zone_score_hundredths",
    )?;
    let record_completeness_pct_hundredths = checked_organic_score(
        input.record_completeness_pct_hundredths,
        "record_completeness_pct_hundredths",
    )?;
    let training_completion_pct_hundredths = checked_organic_score(
        input.training_completion_pct_hundredths,
        "training_completion_pct_hundredths",
    )?;
    let harvest_segregation_score_hundredths = checked_organic_score(
        input.harvest_segregation_score_hundredths,
        "harvest_segregation_score_hundredths",
    )?;
    let barriers = checked_inventory_evidence(input.barriers.clone())?;
    let recommendations = checked_inventory_evidence(input.recommendations.clone())?;
    let assessor = checked_inventory_optional_text(input.assessor.clone(), "assessor", 200)?;
    let notes = checked_inventory_optional_text(input.notes.clone(), "notes", 4096)?;
    farm_manage_access(&organization_id, caller)?;
    check_farm_location(&organization_id, &location_id, None)?;
    let key = organic_readiness_storage_key(&organization_id, &assessment_key);
    if record_map_contains(&ORGANIC_READINESS_ASSESSMENTS, &key) {
        return Err(CoreError::AlreadyExists);
    }
    let created_at_ns = api::time();
    let result = OrganicReadinessAssessment {
        organization_id: organization_id.clone(),
        assessment_key,
        location_id,
        assessment_date,
        standard,
        overall_score_hundredths,
        transition_progress_pct_hundredths,
        soil_health_score_hundredths,
        input_compliance_pct_hundredths,
        pest_management_score_hundredths,
        biodiversity_score_hundredths,
        buffer_zone_score_hundredths,
        record_completeness_pct_hundredths,
        training_completion_pct_hundredths,
        harvest_segregation_score_hundredths,
        barriers,
        recommendations,
        assessor,
        notes,
        created_by: caller,
        created_at_ns,
    };
    let receipt_bytes = encode_record(&OrganicReadinessAssessmentCreateReceipt {
        input: input.clone(),
        result: result.clone(),
    })?;
    let record_bytes = encode_record(&result)?;
    record_map_put(
        &ORGANIC_READINESS_ASSESSMENTS,
        organic_readiness_storage_key(&result.organization_id, &result.assessment_key),
        record_bytes,
    );
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "organic_readiness_assessment_created",
        AuditSubject::farm_activity(format!(
            "{organization_id}/organic-readiness/{}",
            result.assessment_key
        )),
        created_at_ns,
    )?;
    Ok(result)
}

#[query]
fn get_organic_readiness_assessment(
    organization_id: String,
    assessment_key: String,
) -> ApiResult<OrganicReadinessAssessment> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let assessment_key = checked_inventory_id(&assessment_key, "assessment_key")?;
    load_organic_readiness_assessment(&organization_id, &assessment_key)
}

#[query]
fn list_organic_readiness_assessments(
    organization_id: String,
    after_assessment_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<OrganicReadinessAssessmentPage> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let organization_id = checked_inventory_id(&organization_id, "organization_id")?;
    let limit = resolve_page_limit(limit)?;
    let prefix = format!("organicreadinessassessment:{organization_id}:");
    let start = match after_assessment_key.as_deref() {
        Some(after) => RangeBound::Excluded(organic_readiness_storage_key(&organization_id, after)),
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = ORGANIC_READINESS_ASSESSMENTS.with(|records| {
        let records = records.borrow();
        records
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<OrganicReadinessAssessment>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_assessment_key = if has_more {
        entries.last().map(|entry| entry.assessment_key.clone())
    } else {
        None
    };
    Ok(OrganicReadinessAssessmentPage {
        entries,
        next_after_assessment_key,
        scanned,
    })
}

// Phase 9 Inventory IH3b-2 organic compliance records: prohibited substance,
// buffer zone and input audit. Bounded structured records; no formulas,
// thresholds, metadata/source_raw, geometry or public projections.
#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ProhibitedSubstanceCategory {
    SyntheticPesticide,
    SyntheticFertilizer,
    GmoSeed,
    SewageSludge,
    IonizingRadiation,
    ProhibitedAdditive,
    Other,
}
#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ProhibitedSubstanceComplianceStatus {
    Cleared,
    Violation,
    PendingRemediation,
    UnderReview,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ProhibitedSubstanceRecordInput {
    pub organization_id: String,
    pub prohibited_substance_key: String,
    pub location_id: String,
    pub plot_id: Option<String>,
    pub substance_name: String,
    pub substance_category: ProhibitedSubstanceCategory,
    pub cas_number: Option<String>,
    pub date_used: String,
    pub quantity_hundredths: Option<u64>,
    pub unit: Option<QuantityUnit>,
    pub withdrawal_period_days: Option<u32>,
    pub withdrawal_end_date: Option<String>,
    pub compliance_status: ProhibitedSubstanceComplianceStatus,
    pub notes: Option<String>,
    pub evidence_refs: Vec<String>,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ProhibitedSubstanceRecord {
    pub organization_id: String,
    pub prohibited_substance_key: String,
    pub location_id: String,
    pub plot_id: Option<String>,
    pub substance_name: String,
    pub substance_category: ProhibitedSubstanceCategory,
    pub cas_number: Option<String>,
    pub date_used: String,
    pub quantity_hundredths: Option<u64>,
    pub unit: Option<QuantityUnit>,
    pub withdrawal_period_days: Option<u32>,
    pub withdrawal_end_date: Option<String>,
    pub compliance_status: ProhibitedSubstanceComplianceStatus,
    pub notes: Option<String>,
    pub evidence_refs: Vec<String>,
    pub created_by: Principal,
    pub created_at_ns: u64,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ProhibitedSubstanceRecordPage {
    pub entries: Vec<ProhibitedSubstanceRecord>,
    pub next_after_prohibited_substance_key: Option<String>,
    pub scanned: u32,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct ProhibitedSubstanceRecordCreateReceipt {
    input: ProhibitedSubstanceRecordInput,
    result: ProhibitedSubstanceRecord,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum BufferZoneType {
    PhysicalFence,
    VegetativeBarrier,
    UncultivatedStrip,
    WaterBarrier,
    Road,
    Hedgerow,
    Other,
}
#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum BufferZoneConditionStatus {
    Adequate,
    NeedsRepair,
    NonCompliant,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BufferZoneInput {
    pub organization_id: String,
    pub buffer_zone_key: String,
    pub location_id: String,
    pub plot_id: Option<String>,
    pub buffer_name: String,
    pub buffer_type: BufferZoneType,
    pub width_m_hundredths: u64,
    pub length_m_hundredths: Option<u64>,
    pub area_m2_hundredths: Option<u64>,
    pub condition_status: BufferZoneConditionStatus,
    pub last_inspection_date: Option<String>,
    pub notes: Option<String>,
    pub evidence_refs: Vec<String>,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BufferZone {
    pub organization_id: String,
    pub buffer_zone_key: String,
    pub location_id: String,
    pub plot_id: Option<String>,
    pub buffer_name: String,
    pub buffer_type: BufferZoneType,
    pub width_m_hundredths: u64,
    pub length_m_hundredths: Option<u64>,
    pub area_m2_hundredths: Option<u64>,
    pub condition_status: BufferZoneConditionStatus,
    pub last_inspection_date: Option<String>,
    pub notes: Option<String>,
    pub evidence_refs: Vec<String>,
    pub created_by: Principal,
    pub created_at_ns: u64,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BufferZonePage {
    pub entries: Vec<BufferZone>,
    pub next_after_buffer_zone_key: Option<String>,
    pub scanned: u32,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct BufferZoneCreateReceipt {
    input: BufferZoneInput,
    result: BufferZone,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum OrganicInputCategory {
    Fertilizer,
    Pesticide,
    Fungicide,
    Herbicide,
    SeedTreatment,
    SoilAmendment,
    Mulch,
    Other,
}
#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum OrganicInputSource {
    OnFarm,
    Purchased,
    Traded,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct OrganicInputAuditInput {
    pub organization_id: String,
    pub input_audit_key: String,
    pub location_id: String,
    pub plot_id: Option<String>,
    pub crop_cycle_id: Option<String>,
    pub application_date: String,
    pub input_category: OrganicInputCategory,
    pub input_name: String,
    pub input_source: OrganicInputSource,
    pub organic_certified: Option<bool>,
    pub supplier_name: Option<String>,
    pub quantity_hundredths: u64,
    pub unit: QuantityUnit,
    pub notes: Option<String>,
    pub evidence_refs: Vec<String>,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct OrganicInputAudit {
    pub organization_id: String,
    pub input_audit_key: String,
    pub location_id: String,
    pub plot_id: Option<String>,
    pub crop_cycle_id: Option<String>,
    pub application_date: String,
    pub input_category: OrganicInputCategory,
    pub input_name: String,
    pub input_source: OrganicInputSource,
    pub organic_certified: Option<bool>,
    pub supplier_name: Option<String>,
    pub quantity_hundredths: u64,
    pub unit: QuantityUnit,
    pub notes: Option<String>,
    pub evidence_refs: Vec<String>,
    pub created_by: Principal,
    pub created_at_ns: u64,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct OrganicInputAuditPage {
    pub entries: Vec<OrganicInputAudit>,
    pub next_after_input_audit_key: Option<String>,
    pub scanned: u32,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct OrganicInputAuditCreateReceipt {
    input: OrganicInputAuditInput,
    result: OrganicInputAudit,
}

fn checked_organic_scaled_optional(
    value: Option<u64>,
    field: &str,
    max: u64,
) -> ApiResult<Option<u64>> {
    checked_quality_bounded_u64(value, field, max)
}
fn checked_organic_scaled_required(value: u64, field: &str, min: u64, max: u64) -> ApiResult<u64> {
    if value < min || value > max {
        return Err(CoreError::InvalidInput(format!(
            "{field} must be between {min} and {max}"
        )));
    }
    Ok(value)
}

fn prohibited_substance_storage_key(organization_id: &str, key: &str) -> String {
    format!("prohibitedsubstance:{organization_id}:{key}")
}
fn buffer_zone_storage_key(organization_id: &str, key: &str) -> String {
    format!("bufferzone:{organization_id}:{key}")
}
fn organic_input_audit_storage_key(organization_id: &str, key: &str) -> String {
    format!("organicinputaudit:{organization_id}:{key}")
}
fn load_prohibited_substance_record(
    organization_id: &str,
    key: &str,
) -> ApiResult<ProhibitedSubstanceRecord> {
    let stored = record_map_get(
        &PROHIBITED_SUBSTANCE_RECORDS,
        &prohibited_substance_storage_key(organization_id, key),
    )
    .ok_or(CoreError::NotFound)?;
    decode(&stored.0)
}
fn load_buffer_zone(organization_id: &str, key: &str) -> ApiResult<BufferZone> {
    let stored = record_map_get(
        &BUFFER_ZONES,
        &buffer_zone_storage_key(organization_id, key),
    )
    .ok_or(CoreError::NotFound)?;
    decode(&stored.0)
}
fn load_organic_input_audit(organization_id: &str, key: &str) -> ApiResult<OrganicInputAudit> {
    let stored = record_map_get(
        &ORGANIC_INPUT_AUDITS,
        &organic_input_audit_storage_key(organization_id, key),
    )
    .ok_or(CoreError::NotFound)?;
    decode(&stored.0)
}

#[update]
fn create_prohibited_substance_record(
    input: ProhibitedSubstanceRecordInput,
    idempotency_key: String,
) -> ApiResult<ProhibitedSubstanceRecord> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    let receipt_key = receipt_key("prohibited_substance_create", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: ProhibitedSubstanceRecordCreateReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let organization_id = checked_inventory_id(&input.organization_id, "organization_id")?;
    let prohibited_substance_key =
        checked_inventory_id(&input.prohibited_substance_key, "prohibited_substance_key")?;
    let location_id = checked_inventory_id(&input.location_id, "location_id")?;
    let plot_id = checked_inventory_optional(input.plot_id.clone(), "plot_id")?;
    let substance_name = checked_inventory_text(&input.substance_name, "substance_name", 200)?;
    let cas_number = checked_inventory_optional_text(input.cas_number.clone(), "cas_number", 50)?;
    let date_used = checked_organic_required_date(&input.date_used, "date_used")?;
    let quantity_hundredths = checked_organic_scaled_optional(
        input.quantity_hundredths,
        "quantity_hundredths",
        9_999_999_999,
    )?;
    let withdrawal_end_date = match input.withdrawal_end_date.clone() {
        Some(value) => checked_organic_date(&value, "withdrawal_end_date", true)?,
        None => None,
    };
    let notes = checked_inventory_optional_text(input.notes.clone(), "notes", 4096)?;
    let evidence_refs = checked_inventory_evidence(input.evidence_refs.clone())?;
    farm_manage_access(&organization_id, caller)?;
    check_farm_location(&organization_id, &location_id, plot_id.as_deref())?;
    let key = prohibited_substance_storage_key(&organization_id, &prohibited_substance_key);
    if record_map_contains(&PROHIBITED_SUBSTANCE_RECORDS, &key) {
        return Err(CoreError::AlreadyExists);
    }
    let created_at_ns = api::time();
    let result = ProhibitedSubstanceRecord {
        organization_id: organization_id.clone(),
        prohibited_substance_key,
        location_id,
        plot_id,
        substance_name,
        substance_category: input.substance_category,
        cas_number,
        date_used,
        quantity_hundredths,
        unit: input.unit,
        withdrawal_period_days: input.withdrawal_period_days,
        withdrawal_end_date,
        compliance_status: input.compliance_status,
        notes,
        evidence_refs,
        created_by: caller,
        created_at_ns,
    };
    let receipt_bytes = encode_record(&ProhibitedSubstanceRecordCreateReceipt {
        input: input.clone(),
        result: result.clone(),
    })?;
    let record_bytes = encode_record(&result)?;
    record_map_put(
        &PROHIBITED_SUBSTANCE_RECORDS,
        prohibited_substance_storage_key(&result.organization_id, &result.prohibited_substance_key),
        record_bytes,
    );
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "prohibited_substance_record_created",
        AuditSubject::farm_activity(format!(
            "{organization_id}/prohibited-substance/{}",
            result.prohibited_substance_key
        )),
        created_at_ns,
    )?;
    Ok(result)
}

#[query]
fn get_prohibited_substance_record(
    organization_id: String,
    prohibited_substance_key: String,
) -> ApiResult<ProhibitedSubstanceRecord> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let prohibited_substance_key =
        checked_inventory_id(&prohibited_substance_key, "prohibited_substance_key")?;
    load_prohibited_substance_record(&organization_id, &prohibited_substance_key)
}

#[query]
fn list_prohibited_substance_records(
    organization_id: String,
    after_prohibited_substance_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<ProhibitedSubstanceRecordPage> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let organization_id = checked_inventory_id(&organization_id, "organization_id")?;
    let limit = resolve_page_limit(limit)?;
    let prefix = format!("prohibitedsubstance:{organization_id}:");
    let start = match after_prohibited_substance_key.as_deref() {
        Some(after) => {
            RangeBound::Excluded(prohibited_substance_storage_key(&organization_id, after))
        }
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = PROHIBITED_SUBSTANCE_RECORDS.with(|records| {
        let records = records.borrow();
        records
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<ProhibitedSubstanceRecord>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_prohibited_substance_key = if has_more {
        entries
            .last()
            .map(|entry| entry.prohibited_substance_key.clone())
    } else {
        None
    };
    Ok(ProhibitedSubstanceRecordPage {
        entries,
        next_after_prohibited_substance_key,
        scanned,
    })
}

#[update]
fn create_buffer_zone(input: BufferZoneInput, idempotency_key: String) -> ApiResult<BufferZone> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    let receipt_key = receipt_key("buffer_zone_create", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: BufferZoneCreateReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let organization_id = checked_inventory_id(&input.organization_id, "organization_id")?;
    let buffer_zone_key = checked_inventory_id(&input.buffer_zone_key, "buffer_zone_key")?;
    let location_id = checked_inventory_id(&input.location_id, "location_id")?;
    let plot_id = checked_inventory_optional(input.plot_id.clone(), "plot_id")?;
    let buffer_name = checked_inventory_text(&input.buffer_name, "buffer_name", 200)?;
    let width_m_hundredths = checked_organic_scaled_required(
        input.width_m_hundredths,
        "width_m_hundredths",
        1,
        999_999,
    )?;
    let length_m_hundredths = checked_organic_scaled_optional(
        input.length_m_hundredths,
        "length_m_hundredths",
        99_999_999,
    )?;
    let area_m2_hundredths = checked_organic_scaled_optional(
        input.area_m2_hundredths,
        "area_m2_hundredths",
        9_999_999_999,
    )?;
    let last_inspection_date = match input.last_inspection_date.clone() {
        Some(value) => checked_organic_date(&value, "last_inspection_date", true)?,
        None => None,
    };
    let notes = checked_inventory_optional_text(input.notes.clone(), "notes", 4096)?;
    let evidence_refs = checked_inventory_evidence(input.evidence_refs.clone())?;
    farm_manage_access(&organization_id, caller)?;
    check_farm_location(&organization_id, &location_id, plot_id.as_deref())?;
    let key = buffer_zone_storage_key(&organization_id, &buffer_zone_key);
    if record_map_contains(&BUFFER_ZONES, &key) {
        return Err(CoreError::AlreadyExists);
    }
    let created_at_ns = api::time();
    let result = BufferZone {
        organization_id: organization_id.clone(),
        buffer_zone_key,
        location_id,
        plot_id,
        buffer_name,
        buffer_type: input.buffer_type,
        width_m_hundredths,
        length_m_hundredths,
        area_m2_hundredths,
        condition_status: input.condition_status,
        last_inspection_date,
        notes,
        evidence_refs,
        created_by: caller,
        created_at_ns,
    };
    let receipt_bytes = encode_record(&BufferZoneCreateReceipt {
        input: input.clone(),
        result: result.clone(),
    })?;
    let record_bytes = encode_record(&result)?;
    record_map_put(
        &BUFFER_ZONES,
        buffer_zone_storage_key(&result.organization_id, &result.buffer_zone_key),
        record_bytes,
    );
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "buffer_zone_created",
        AuditSubject::farm_activity(format!(
            "{organization_id}/buffer-zone/{}",
            result.buffer_zone_key
        )),
        created_at_ns,
    )?;
    Ok(result)
}

#[query]
fn get_buffer_zone(organization_id: String, buffer_zone_key: String) -> ApiResult<BufferZone> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let buffer_zone_key = checked_inventory_id(&buffer_zone_key, "buffer_zone_key")?;
    load_buffer_zone(&organization_id, &buffer_zone_key)
}

#[query]
fn list_buffer_zones(
    organization_id: String,
    after_buffer_zone_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<BufferZonePage> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let organization_id = checked_inventory_id(&organization_id, "organization_id")?;
    let limit = resolve_page_limit(limit)?;
    let prefix = format!("bufferzone:{organization_id}:");
    let start = match after_buffer_zone_key.as_deref() {
        Some(after) => RangeBound::Excluded(buffer_zone_storage_key(&organization_id, after)),
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = BUFFER_ZONES.with(|records| {
        let records = records.borrow();
        records
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<BufferZone>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_buffer_zone_key = if has_more {
        entries.last().map(|entry| entry.buffer_zone_key.clone())
    } else {
        None
    };
    Ok(BufferZonePage {
        entries,
        next_after_buffer_zone_key,
        scanned,
    })
}

#[update]
fn create_organic_input_audit(
    input: OrganicInputAuditInput,
    idempotency_key: String,
) -> ApiResult<OrganicInputAudit> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    let receipt_key = receipt_key("organic_input_audit_create", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: OrganicInputAuditCreateReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let organization_id = checked_inventory_id(&input.organization_id, "organization_id")?;
    let input_audit_key = checked_inventory_id(&input.input_audit_key, "input_audit_key")?;
    let location_id = checked_inventory_id(&input.location_id, "location_id")?;
    let plot_id = checked_inventory_optional(input.plot_id.clone(), "plot_id")?;
    let crop_cycle_id = checked_inventory_optional(input.crop_cycle_id.clone(), "crop_cycle_id")?;
    let application_date =
        checked_organic_required_date(&input.application_date, "application_date")?;
    let input_name = checked_inventory_text(&input.input_name, "input_name", 200)?;
    let supplier_name =
        checked_inventory_optional_text(input.supplier_name.clone(), "supplier_name", 200)?;
    let quantity_hundredths = checked_organic_scaled_required(
        input.quantity_hundredths,
        "quantity_hundredths",
        0,
        9_999_999_999,
    )?;
    let notes = checked_inventory_optional_text(input.notes.clone(), "notes", 4096)?;
    let evidence_refs = checked_inventory_evidence(input.evidence_refs.clone())?;
    farm_manage_access(&organization_id, caller)?;
    check_farm_location(&organization_id, &location_id, plot_id.as_deref())?;
    let key = organic_input_audit_storage_key(&organization_id, &input_audit_key);
    if record_map_contains(&ORGANIC_INPUT_AUDITS, &key) {
        return Err(CoreError::AlreadyExists);
    }
    let created_at_ns = api::time();
    let result = OrganicInputAudit {
        organization_id: organization_id.clone(),
        input_audit_key,
        location_id,
        plot_id,
        crop_cycle_id,
        application_date,
        input_category: input.input_category,
        input_name,
        input_source: input.input_source,
        organic_certified: input.organic_certified,
        supplier_name,
        quantity_hundredths,
        unit: input.unit,
        notes,
        evidence_refs,
        created_by: caller,
        created_at_ns,
    };
    let receipt_bytes = encode_record(&OrganicInputAuditCreateReceipt {
        input: input.clone(),
        result: result.clone(),
    })?;
    let record_bytes = encode_record(&result)?;
    record_map_put(
        &ORGANIC_INPUT_AUDITS,
        organic_input_audit_storage_key(&result.organization_id, &result.input_audit_key),
        record_bytes,
    );
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "organic_input_audit_created",
        AuditSubject::farm_activity(format!(
            "{organization_id}/organic-input-audit/{}",
            result.input_audit_key
        )),
        created_at_ns,
    )?;
    Ok(result)
}

#[query]
fn get_organic_input_audit(
    organization_id: String,
    input_audit_key: String,
) -> ApiResult<OrganicInputAudit> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let input_audit_key = checked_inventory_id(&input_audit_key, "input_audit_key")?;
    load_organic_input_audit(&organization_id, &input_audit_key)
}

#[query]
fn list_organic_input_audits(
    organization_id: String,
    after_input_audit_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<OrganicInputAuditPage> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let organization_id = checked_inventory_id(&organization_id, "organization_id")?;
    let limit = resolve_page_limit(limit)?;
    let prefix = format!("organicinputaudit:{organization_id}:");
    let start = match after_input_audit_key.as_deref() {
        Some(after) => {
            RangeBound::Excluded(organic_input_audit_storage_key(&organization_id, after))
        }
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = ORGANIC_INPUT_AUDITS.with(|records| {
        let records = records.borrow();
        records
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<OrganicInputAudit>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_input_audit_key = if has_more {
        entries.last().map(|entry| entry.input_audit_key.clone())
    } else {
        None
    };
    Ok(OrganicInputAuditPage {
        entries,
        next_after_input_audit_key,
        scanned,
    })
}

// Phase 6 PR4 traceability: Batch, Custody, Quality, Certificate, Shipment,
// provenance links. Append-only; bounded; organization-scoped; replay;
// independent verification where applicable; no external attestation.
#[derive(CandidType, Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum BatchStatus {
    #[default]
    Active,
    InTransit,
    Delivered,
    Consumed,
    Rejected,
    Expired,
}
impl BatchStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::InTransit => "in_transit",
            Self::Delivered => "delivered",
            Self::Consumed => "consumed",
            Self::Rejected => "rejected",
            Self::Expired => "expired",
        }
    }
    pub fn can_transition_to(self, to: Self) -> bool {
        matches!(
            (self, to),
            (
                Self::Active,
                Self::InTransit | Self::Consumed | Self::Rejected | Self::Expired
            ) | (
                Self::InTransit,
                Self::Delivered | Self::Rejected | Self::Expired
            ) | (
                Self::Delivered,
                Self::Consumed | Self::Rejected | Self::Expired
            )
        )
    }
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BatchStatusDetail {
    pub from: BatchStatus,
    pub to: BatchStatus,
}

#[derive(CandidType, Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum CustodyStatus {
    #[default]
    Pending,
    InTransit,
    Received,
    Rejected,
    Cancelled,
}
impl CustodyStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::InTransit => "in_transit",
            Self::Received => "received",
            Self::Rejected => "rejected",
            Self::Cancelled => "cancelled",
        }
    }
    pub fn can_transition_to(self, to: Self) -> bool {
        matches!(
            (self, to),
            (Self::Pending, Self::InTransit | Self::Cancelled)
                | (
                    Self::InTransit,
                    Self::Received | Self::Rejected | Self::Cancelled
                )
        )
    }
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CustodyStatusDetail {
    pub custody_key: String,
    pub from: CustodyStatus,
    pub to: CustodyStatus,
}

#[derive(CandidType, Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum QualityStatus {
    #[default]
    Recorded,
    Reviewed,
    Escalated,
    Closed,
}
impl QualityStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Recorded => "recorded",
            Self::Reviewed => "reviewed",
            Self::Escalated => "escalated",
            Self::Closed => "closed",
        }
    }
    pub fn can_transition_to(self, to: Self) -> bool {
        matches!(
            (self, to),
            (
                Self::Recorded,
                Self::Reviewed | Self::Escalated | Self::Closed
            ) | (Self::Reviewed, Self::Escalated | Self::Closed)
                | (Self::Escalated, Self::Closed)
        )
    }
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct QualityStatusDetail {
    pub quality_key: String,
    pub from: QualityStatus,
    pub to: QualityStatus,
}

#[derive(CandidType, Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum CertificateStatus {
    #[default]
    Pending,
    Verified,
    Expired,
    Revoked,
    Suspended,
}
impl CertificateStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Verified => "verified",
            Self::Expired => "expired",
            Self::Revoked => "revoked",
            Self::Suspended => "suspended",
        }
    }
    pub fn can_transition_to(self, to: Self) -> bool {
        matches!(
            (self, to),
            (
                Self::Pending,
                Self::Verified | Self::Expired | Self::Revoked | Self::Suspended
            ) | (
                Self::Verified,
                Self::Expired | Self::Revoked | Self::Suspended
            ) | (
                Self::Suspended,
                Self::Verified | Self::Expired | Self::Revoked
            )
        )
    }
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CertificateStatusDetail {
    pub certificate_key: String,
    pub from: CertificateStatus,
    pub to: CertificateStatus,
}

#[derive(CandidType, Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum ProvenanceStatus {
    #[default]
    Recorded,
    Verified,
    Disputed,
}
impl ProvenanceStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Recorded => "recorded",
            Self::Verified => "verified",
            Self::Disputed => "disputed",
        }
    }
    pub fn can_transition_to(self, to: Self) -> bool {
        matches!(
            (self, to),
            (Self::Recorded, Self::Verified | Self::Disputed)
                | (Self::Verified, Self::Disputed)
                | (Self::Disputed, Self::Verified)
        )
    }
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ProvenanceStatusDetail {
    pub provenance_key: String,
    pub from: ProvenanceStatus,
    pub to: ProvenanceStatus,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
enum TraceabilityLifecycleStatus {
    Custody(CustodyStatus),
    Quality(QualityStatus),
    Certificate(CertificateStatus),
    Provenance(ProvenanceStatus),
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Batch {
    pub organization_id: String,
    pub batch_key: String,
    pub name: String,
    pub location_id: String,
    pub plot_id: Option<String>,
    pub crop_cycle_id: Option<String>,
    pub harvest_key: Option<String>,
    pub quantity: u64,
    pub unit: QuantityUnit,
    pub harvest_date: String,
    #[serde(default)]
    pub crop_name: Option<String>,
    #[serde(default)]
    pub variety: Option<String>,
    #[serde(default)]
    pub organic: Option<bool>,
    #[serde(default)]
    pub expiry_date: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub origin_point: Option<GeoPoint>,
    #[serde(default)]
    pub origin_farm_name: Option<String>,
    #[serde(default)]
    pub source_system: Option<String>,
    #[serde(default)]
    pub source_id: Option<String>,
    #[serde(default)]
    pub status: BatchStatus,
    pub source_record: Option<String>,
    pub source_version: Option<u32>,
    pub created_by: Principal,
    pub created_at_ns: u64,
    #[serde(default)]
    pub updated_by: Option<Principal>,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BatchInput {
    pub organization_id: String,
    pub batch_key: String,
    pub name: String,
    pub location_id: String,
    pub plot_id: Option<String>,
    pub crop_cycle_id: Option<String>,
    pub harvest_key: Option<String>,
    pub quantity: u64,
    pub unit: QuantityUnit,
    pub harvest_date: String,
    #[serde(default)]
    pub crop_name: Option<String>,
    #[serde(default)]
    pub variety: Option<String>,
    #[serde(default)]
    pub organic: Option<bool>,
    #[serde(default)]
    pub expiry_date: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub origin_point: Option<GeoPoint>,
    #[serde(default)]
    pub origin_farm_name: Option<String>,
    #[serde(default)]
    pub source_system: Option<String>,
    #[serde(default)]
    pub source_id: Option<String>,
    pub source_record: Option<String>,
    pub source_version: Option<u32>,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BatchPage {
    pub entries: Vec<Batch>,
    pub next_after_batch_key: Option<String>,
    pub scanned: u32,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Custody {
    pub custody_key: String,
    pub from: Principal,
    pub to: Principal,
    pub from_location: Option<String>,
    pub to_location: String,
    pub quantity: u64,
    pub unit: QuantityUnit,
    pub reason: String,
    pub evidence_refs: Vec<String>,
    #[serde(default)]
    pub transfer_method: Option<String>,
    #[serde(default)]
    pub vehicle_id: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub received_at_ns: Option<u64>,
    #[serde(default)]
    pub temperature_at_transfer_c_scaled: Option<u64>,
    #[serde(default)]
    pub gps_point: Option<GeoPoint>,
    #[serde(default)]
    pub from_actor_name: Option<String>,
    #[serde(default)]
    pub from_actor_type: Option<String>,
    #[serde(default)]
    pub to_actor_name: Option<String>,
    #[serde(default)]
    pub to_actor_type: Option<String>,
    #[serde(default)]
    pub sequence_num: Option<u64>,
    #[serde(default)]
    pub source_system: Option<String>,
    #[serde(default)]
    pub source_id: Option<String>,
    #[serde(default)]
    pub status: CustodyStatus,
}
#[derive(CandidType, Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct CustodyDetailsInput {
    #[serde(default)]
    pub received_at_ns: Option<u64>,
    #[serde(default)]
    pub temperature_at_transfer_c_scaled: Option<u64>,
    #[serde(default)]
    pub gps_point: Option<GeoPoint>,
    #[serde(default)]
    pub from_actor_name: Option<String>,
    #[serde(default)]
    pub from_actor_type: Option<String>,
    #[serde(default)]
    pub to_actor_name: Option<String>,
    #[serde(default)]
    pub to_actor_type: Option<String>,
    #[serde(default)]
    pub sequence_num: Option<u64>,
    #[serde(default)]
    pub source_system: Option<String>,
    #[serde(default)]
    pub source_id: Option<String>,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Quality {
    pub quality_key: String,
    pub inspection_point: String,
    pub passed: bool,
    pub grade: Option<String>,
    pub reason: Option<String>,
    pub evidence_refs: Vec<String>,
    #[serde(default)]
    pub inspector_name: Option<String>,
    #[serde(default)]
    pub inspector_org: Option<String>,
    #[serde(default)]
    pub score_scaled: Option<u64>,
    #[serde(default)]
    pub moisture_pct_scaled: Option<i64>,
    #[serde(default)]
    pub foreign_material_pct_scaled: Option<i64>,
    #[serde(default)]
    pub temperature_c_scaled: Option<u64>,
    #[serde(default)]
    pub appearance_score_scaled: Option<i64>,
    #[serde(default)]
    pub freshness_score_scaled: Option<i64>,
    #[serde(default)]
    pub size_uniformity_scaled: Option<i64>,
    #[serde(default)]
    pub defect_count: Option<u32>,
    #[serde(default)]
    pub defect_notes: Option<String>,
    #[serde(default)]
    pub corrective_action: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub status: QualityStatus,
}
#[derive(CandidType, Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct QualityMeasurementsInput {
    pub inspector_name: Option<String>,
    pub inspector_org: Option<String>,
    pub score_scaled: Option<u64>,
    pub moisture_pct_scaled: Option<i64>,
    pub foreign_material_pct_scaled: Option<i64>,
    pub temperature_c_scaled: Option<u64>,
    pub appearance_score_scaled: Option<i64>,
    pub freshness_score_scaled: Option<i64>,
    pub size_uniformity_scaled: Option<i64>,
    pub defect_count: Option<u32>,
    pub defect_notes: Option<String>,
    pub corrective_action: Option<String>,
    pub notes: Option<String>,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Certificate {
    pub certificate_key: String,
    pub name: String,
    pub issuing_body: String,
    pub certificate_number: Option<String>,
    pub issued_date: String,
    pub expiry_date: Option<String>,
    pub evidence_refs: Vec<String>,
    pub created_by: Principal,
    #[serde(default)]
    pub scope: Option<String>,
    #[serde(default)]
    pub scope_areas: Vec<String>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub status: CertificateStatus,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Shipment {
    pub shipment_key: String,
    pub destination: String,
    pub quantity: u64,
    pub unit: QuantityUnit,
    pub shipped_at_ns: u64,
    pub received_at_ns: Option<u64>,
    pub evidence_refs: Vec<String>,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ProvenanceLink {
    pub provenance_key: String,
    pub linked_batch_key: String,
    pub relationship: String,
    pub reason: Option<String>,
    pub evidence_refs: Vec<String>,
    #[serde(default)]
    pub location_name: Option<String>,
    #[serde(default)]
    pub status: ProvenanceStatus,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum TraceabilityDetail {
    Custody(Custody),
    Quality(Quality),
    Certificate(Certificate),
    Shipment(Shipment),
    Provenance(ProvenanceLink),
    BatchStatus(BatchStatusDetail),
    CustodyStatus(CustodyStatusDetail),
    QualityStatus(QualityStatusDetail),
    CertificateStatus(CertificateStatusDetail),
    ProvenanceStatus(ProvenanceStatusDetail),
}
#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum TraceabilityEventType {
    Custody,
    Quality,
    Certificate,
    Shipment,
    Provenance,
    BatchStatus,
    CustodyStatus,
    QualityStatus,
    CertificateStatus,
    ProvenanceStatus,
}
impl TraceabilityEventType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Custody => "custody",
            Self::Quality => "quality",
            Self::Certificate => "certificate",
            Self::Shipment => "shipment",
            Self::Provenance => "provenance",
            Self::BatchStatus => "batch_status",
            Self::CustodyStatus => "custody_status",
            Self::QualityStatus => "quality_status",
            Self::CertificateStatus => "certificate_status",
            Self::ProvenanceStatus => "provenance_status",
        }
    }
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct TraceabilityEvent {
    pub event_key: String,
    pub batch_key: String,
    pub kind: TraceabilityEventType,
    pub actor: Principal,
    pub reason: Option<String>,
    pub evidence_refs: Vec<String>,
    pub occurred_at_ns: u64,
    pub detail: TraceabilityDetail,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct TraceabilityEventPage {
    pub entries: Vec<TraceabilityEvent>,
    pub next_after_event_key: Option<String>,
    pub scanned: u32,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct TraceabilityEventReceipt {
    request_json: String,
    result: TraceabilityEvent,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct BatchCreateReceipt {
    input: BatchInput,
    result: Batch,
}

fn batch_storage_key(organization_id: &str, batch_key: &str) -> String {
    format!("traceabilitybatch:{organization_id}:{batch_key}")
}
fn traceability_event_storage_key(organization_id: &str, event_key: &str) -> String {
    format!("traceabilityevent:{organization_id}:{event_key}")
}
fn traceability_subject(organization_id: &str, batch_key: &str) -> AuditSubject {
    AuditSubject::farm_activity(format!("{organization_id}/traceability/{batch_key}"))
}
fn checked_harvest_key(
    organization_id: &str,
    harvest_key: Option<String>,
) -> ApiResult<Option<String>> {
    let harvest_key = checked_inventory_optional(harvest_key, "harvest_key")?;
    if let Some(harvest_key) = &harvest_key {
        let key = harvest_storage_key(organization_id, harvest_key);
        if !record_map_contains(&HARVEST, &key) {
            return Err(CoreError::NotFound);
        }
    }
    Ok(harvest_key)
}
fn checked_certificate_date(value: &str, field: &str, required: bool) -> ApiResult<Option<String>> {
    if value.trim().is_empty() {
        if required {
            Err(CoreError::InvalidInput(format!(
                "{field} must not be empty"
            )))
        } else {
            Ok(None)
        }
    } else {
        let value = checked_inventory_id(value, field)?;
        if value.len() != 10 {
            return Err(CoreError::InvalidInput(format!(
                "{field} must be YYYY-MM-DD"
            )));
        }
        Ok(Some(value))
    }
}

fn load_batch(organization_id: &str, batch_key: &str) -> ApiResult<Batch> {
    let key = batch_storage_key(organization_id, batch_key);
    let stored = record_map_get(&TRACEABILITY_BATCHES, &key).ok_or(CoreError::NotFound)?;
    decode(&stored.0)
}
fn append_traceability_event(organization_id: &str, event: TraceabilityEvent) -> ApiResult<()> {
    let key = traceability_event_storage_key(organization_id, &event.event_key);
    if record_map_contains(&TRACEABILITY_EVENTS, &key) {
        return Err(CoreError::AlreadyExists);
    }
    let bytes = encode_record(&event)?;
    record_map_put(&TRACEABILITY_EVENTS, key, bytes);
    Ok(())
}
fn traceability_replay(
    operation: &str,
    caller: Principal,
    idempotency_key: &str,
    request_json: &str,
) -> ApiResult<Option<TraceabilityEvent>> {
    let key = receipt_key(operation, caller, idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&key) {
        let receipt: TraceabilityEventReceipt = decode(&bytes.0)?;
        if receipt.request_json != request_json {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(Some(receipt.result));
    }
    Ok(None)
}

fn traceability_record_status_storage_key(
    organization_id: &str,
    batch_key: &str,
    kind: TraceabilityEventType,
    record_key: &str,
) -> String {
    format!(
        "traceabilitystatus:{organization_id}:{batch_key}:{}:{record_key}",
        kind.as_str()
    )
}

fn save_traceability_record_status(
    organization_id: &str,
    batch_key: &str,
    kind: TraceabilityEventType,
    record_key: &str,
    status: TraceabilityLifecycleStatus,
) -> ApiResult<()> {
    let key = traceability_record_status_storage_key(organization_id, batch_key, kind, record_key);
    let bytes = encode_record(&status)?;
    record_map_put(&TRACEABILITY_RECORD_STATUSES, key, bytes);
    Ok(())
}

fn find_traceability_record_event(
    organization_id: &str,
    batch_key: &str,
    kind: TraceabilityEventType,
    record_key: &str,
) -> ApiResult<Option<TraceabilityEvent>> {
    if matches!(
        kind,
        TraceabilityEventType::Custody | TraceabilityEventType::Quality
    ) {
        let prefix = format!("{batch_key}:");
        let Some(idempotency_key) = record_key.strip_prefix(&prefix) else {
            return Ok(None);
        };
        let event_key = match kind {
            TraceabilityEventType::Custody => {
                format!("{batch_key}:custody:transfer:{idempotency_key}")
            }
            TraceabilityEventType::Quality => {
                format!("{batch_key}:quality:inspection:{idempotency_key}")
            }
            _ => unreachable!(),
        };
        let Some(bytes) = record_map_get(
            &TRACEABILITY_EVENTS,
            &traceability_event_storage_key(organization_id, &event_key),
        ) else {
            return Ok(None);
        };
        let event = decode::<TraceabilityEvent>(&bytes.0)?;
        return if event.batch_key == batch_key {
            Ok(Some(event))
        } else {
            Ok(None)
        };
    }
    if matches!(
        kind,
        TraceabilityEventType::Certificate | TraceabilityEventType::Provenance
    ) {
        let prefix = format!("traceabilityevent:{organization_id}:{batch_key}:");
        return TRACEABILITY_EVENTS.with(|events| -> ApiResult<Option<TraceabilityEvent>> {
            let events = events.borrow();
            for entry in events
                .range((RangeBound::Included(prefix.clone()), RangeBound::Unbounded))
                .take_while(|entry| entry.key().starts_with(&prefix))
            {
                let event: TraceabilityEvent = decode(&entry.value().0)?;
                let matches = event.batch_key == batch_key
                    && match (kind, &event.detail) {
                        (
                            TraceabilityEventType::Certificate,
                            TraceabilityDetail::Certificate(detail),
                        ) => detail.certificate_key == record_key,
                        (
                            TraceabilityEventType::Provenance,
                            TraceabilityDetail::Provenance(detail),
                        ) => detail.provenance_key == record_key,
                        _ => false,
                    };
                if matches {
                    return Ok(Some(event));
                }
            }
            Ok(None)
        });
    }
    Ok(None)
}

fn traceability_status_from_event(
    kind: TraceabilityEventType,
    record_key: &str,
    event: &TraceabilityEvent,
) -> ApiResult<TraceabilityLifecycleStatus> {
    match (kind, &event.detail) {
        (TraceabilityEventType::Custody, TraceabilityDetail::Custody(detail))
            if detail.custody_key == record_key =>
        {
            Ok(TraceabilityLifecycleStatus::Custody(detail.status))
        }
        (TraceabilityEventType::Quality, TraceabilityDetail::Quality(detail))
            if detail.quality_key == record_key =>
        {
            Ok(TraceabilityLifecycleStatus::Quality(detail.status))
        }
        (TraceabilityEventType::Certificate, TraceabilityDetail::Certificate(detail))
            if detail.certificate_key == record_key =>
        {
            Ok(TraceabilityLifecycleStatus::Certificate(detail.status))
        }
        (TraceabilityEventType::Provenance, TraceabilityDetail::Provenance(detail))
            if detail.provenance_key == record_key =>
        {
            Ok(TraceabilityLifecycleStatus::Provenance(detail.status))
        }
        _ => Err(CoreError::NotFound),
    }
}

fn load_or_initialize_traceability_record_status(
    organization_id: &str,
    batch_key: &str,
    kind: TraceabilityEventType,
    record_key: &str,
) -> ApiResult<TraceabilityLifecycleStatus> {
    let key = traceability_record_status_storage_key(organization_id, batch_key, kind, record_key);
    if let Some(bytes) = record_map_get(&TRACEABILITY_RECORD_STATUSES, &key) {
        return decode(&bytes.0);
    }
    let event = find_traceability_record_event(organization_id, batch_key, kind, record_key)?
        .ok_or(CoreError::NotFound)?;
    let status = traceability_status_from_event(kind, record_key, &event)?;
    save_traceability_record_status(organization_id, batch_key, kind, record_key, status.clone())?;
    Ok(status)
}

#[allow(clippy::too_many_arguments)]
fn complete_traceability_status_transition(
    operation: &str,
    caller: Principal,
    idempotency_key: &str,
    request_json: String,
    organization_id: &str,
    batch_key: &str,
    record_kind: TraceabilityEventType,
    event_kind: TraceabilityEventType,
    record_key: &str,
    reason: String,
    evidence_refs: Vec<String>,
    detail: TraceabilityDetail,
    status: TraceabilityLifecycleStatus,
) -> ApiResult<TraceabilityEvent> {
    let now = api::time();
    let event = TraceabilityEvent {
        event_key: format!(
            "{batch_key}:{}:status:{idempotency_key}",
            event_kind.as_str()
        ),
        batch_key: batch_key.to_owned(),
        kind: event_kind,
        actor: caller,
        reason: Some(reason),
        evidence_refs,
        occurred_at_ns: now,
        detail,
    };
    append_traceability_event(organization_id, event.clone())?;
    let receipt = TraceabilityEventReceipt {
        request_json,
        result: event.clone(),
    };
    let receipt_bytes = encode_record(&receipt)?;
    insert_idempotency_receipt(
        receipt_key(operation, caller, idempotency_key),
        receipt_bytes,
    );
    save_traceability_record_status(organization_id, batch_key, record_kind, record_key, status)?;
    record_audit(
        caller,
        &format!("traceability_{}", event_kind.as_str()),
        traceability_subject(organization_id, batch_key),
        now,
    )?;
    Ok(event)
}

#[allow(clippy::too_many_arguments)]
fn commit_traceability_event(
    operation: &str,
    caller: Principal,
    idempotency_key: &str,
    request_json: String,
    organization_id: &str,
    batch_key: &str,
    kind: TraceabilityEventType,
    reason: Option<String>,
    evidence_refs: Vec<String>,
    detail: TraceabilityDetail,
    event_suffix: &str,
) -> ApiResult<TraceabilityEvent> {
    #[cfg(feature = "budget-instrumentation")]
    let phase6_instructions_before = phase6_instructions_before();
    #[cfg(feature = "budget-instrumentation")]
    let phase6_stable_pages_before = phase6_stable_pages_before();

    let now = api::time();
    let event_key = format!(
        "{batch_key}:{}:{event_suffix}:{idempotency_key}",
        kind.as_str()
    );
    let event = TraceabilityEvent {
        event_key,
        batch_key: batch_key.to_owned(),
        kind,
        actor: caller,
        reason,
        evidence_refs,
        occurred_at_ns: now,
        detail,
    };
    append_traceability_event(organization_id, event.clone())?;
    let key = receipt_key(operation, caller, idempotency_key);
    let receipt = TraceabilityEventReceipt {
        request_json,
        result: event.clone(),
    };
    let bytes = encode_record(&receipt)?;
    insert_idempotency_receipt(key, bytes);
    record_audit(
        caller,
        &format!("traceability_{}", kind.as_str()),
        traceability_subject(organization_id, batch_key),
        now,
    )?;
    #[cfg(feature = "budget-instrumentation")]
    phase6_budget(
        &format!("traceability_{}", kind.as_str()),
        phase6_instructions_before,
        phase6_stable_pages_before,
    );

    Ok(event)
}

#[update]
fn create_batch(input: BatchInput, idempotency_key: String) -> ApiResult<Batch> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    let receipt_key = receipt_key("traceability_batch_create", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: BatchCreateReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let organization_id = checked_inventory_id(&input.organization_id, "organization_id")?;
    let batch_key = checked_inventory_id(&input.batch_key, "batch_key")?;
    let name = checked_inventory_text(&input.name, "name", kokonut_farm::MAX_ID_BYTES)?;
    let location_id = checked_inventory_id(&input.location_id, "location_id")?;
    let plot_id = checked_inventory_optional(input.plot_id.clone(), "plot_id")?;
    let crop_cycle_id = checked_inventory_optional(input.crop_cycle_id.clone(), "crop_cycle_id")?;
    let harvest_key = checked_harvest_key(&organization_id, input.harvest_key.clone())?;
    let (source_record, source_version) =
        checked_inventory_source(input.source_record.clone(), input.source_version)?;
    let harvest_date = checked_inventory_id(&input.harvest_date, "harvest_date")?;
    if harvest_date.len() != 10 {
        return Err(CoreError::InvalidInput(
            "harvest_date must be YYYY-MM-DD".to_owned(),
        ));
    }
    let crop_name = checked_inventory_optional_text(input.crop_name.clone(), "crop_name", 200)?;
    let variety = checked_inventory_optional_text(input.variety.clone(), "variety", 200)?;
    let expiry_date = match input.expiry_date.clone() {
        Some(value) => checked_certificate_date(&value, "expiry_date", true)?,
        None => None,
    };
    let notes = checked_inventory_optional_text(
        input.notes.clone(),
        "notes",
        kokonut_farm::MAX_TEXT_BYTES,
    )?;
    let origin_farm_name =
        checked_inventory_optional_text(input.origin_farm_name.clone(), "origin_farm_name", 250)?;
    let source_system =
        checked_inventory_optional_text(input.source_system.clone(), "source_system", 100)?;
    let source_id = checked_inventory_optional_text(input.source_id.clone(), "source_id", 255)?;
    checked_amount(input.quantity, "quantity")?;
    farm_manage_access(&organization_id, caller)?;
    check_farm_location(&organization_id, &location_id, plot_id.as_deref())?;
    let key = batch_storage_key(&organization_id, &batch_key);
    if record_map_contains(&TRACEABILITY_BATCHES, &key) {
        return Err(CoreError::AlreadyExists);
    }
    let created_at_ns = api::time();
    let result = Batch {
        organization_id: organization_id.clone(),
        batch_key,
        name,
        location_id,
        plot_id,
        crop_cycle_id,
        harvest_key,
        quantity: input.quantity,
        unit: input.unit,
        harvest_date,
        crop_name,
        variety,
        organic: input.organic,
        expiry_date,
        notes,
        origin_point: input.origin_point,
        origin_farm_name,
        source_system,
        source_id,
        status: BatchStatus::Active,
        source_record,
        source_version,
        created_by: caller,
        created_at_ns,
        updated_by: Some(caller),
    };
    let receipt_bytes = encode_record(&BatchCreateReceipt {
        input,
        result: result.clone(),
    })?;
    let bytes = encode_record(&result)?;
    record_map_put(&TRACEABILITY_BATCHES, key, bytes);
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "traceability_batch_created",
        traceability_subject(&organization_id, &result.batch_key),
        created_at_ns,
    )?;
    Ok(result)
}

#[query]
fn get_batch(organization_id: String, batch_key: String) -> ApiResult<Batch> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    load_batch(&organization_id, &batch_key)
}
#[query]
fn list_batches(
    organization_id: String,
    after_batch_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<BatchPage> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let limit = resolve_page_limit(limit)?;
    let prefix = format!("traceabilitybatch:{organization_id}:");
    let start = match after_batch_key.as_deref() {
        Some(after) => RangeBound::Excluded(batch_storage_key(&organization_id, after)),
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = TRACEABILITY_BATCHES.with(|batches| {
        let batches = batches.borrow();
        batches
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<Batch>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_batch_key = if has_more {
        entries.last().map(|entry| entry.batch_key.clone())
    } else {
        None
    };
    Ok(BatchPage {
        entries,
        next_after_batch_key,
        scanned,
    })
}

#[allow(clippy::too_many_arguments)]
#[update]
fn transition_batch_status(
    organization_id: String,
    batch_key: String,
    to: BatchStatus,
    reason: String,
    evidence_refs: Vec<String>,
    idempotency_key: String,
) -> ApiResult<TraceabilityEvent> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    farm_manage_access(&organization_id, caller)?;
    let batch_key = checked_inventory_id(&batch_key, "batch_key")?;
    let checked_reason = checked_inventory_text(&reason, "reason", kokonut_farm::MAX_TEXT_BYTES)?;
    let evidence_refs = checked_inventory_evidence(evidence_refs.clone())?;
    let request_json = inventory_request_json(
        &serde_json::json!({"organization_id":organization_id,"batch_key":batch_key,"to":to.as_str(),"reason":reason,"evidence_refs":evidence_refs}),
    )?;
    if let Some(replay) = traceability_replay(
        "traceability_batch_status",
        caller,
        &idempotency_key,
        &request_json,
    )? {
        return Ok(replay);
    }
    let mut batch = load_batch(&organization_id, &batch_key)?;
    let from = batch.status;
    if !from.can_transition_to(to) {
        return Err(CoreError::InvalidInput(format!(
            "batch status transition from {} to {} is not allowed",
            from.as_str(),
            to.as_str()
        )));
    }
    let now = api::time();
    batch.status = to;
    batch.updated_by = Some(caller);
    let event = TraceabilityEvent {
        event_key: format!("{batch_key}:batch_status:status:{idempotency_key}"),
        batch_key: batch_key.clone(),
        kind: TraceabilityEventType::BatchStatus,
        actor: caller,
        reason: Some(checked_reason),
        evidence_refs,
        occurred_at_ns: now,
        detail: TraceabilityDetail::BatchStatus(BatchStatusDetail { from, to }),
    };
    let event_key = traceability_event_storage_key(&organization_id, &event.event_key);
    if record_map_contains(&TRACEABILITY_EVENTS, &event_key) {
        return Err(CoreError::AlreadyExists);
    }
    let receipt = TraceabilityEventReceipt {
        request_json,
        result: event.clone(),
    };
    let batch_bytes = encode_record(&batch)?;
    let event_bytes = encode_record(&event)?;
    let receipt_bytes = encode_record(&receipt)?;
    record_map_put(
        &TRACEABILITY_BATCHES,
        batch_storage_key(&organization_id, &batch_key),
        batch_bytes,
    );
    TRACEABILITY_EVENTS.with(|events| {
        events
            .borrow_mut()
            .insert(event_key, StableBytes(event_bytes));
    });
    record_map_put(
        &IDEMPOTENCY_RECEIPTS,
        receipt_key("traceability_batch_status", caller, &idempotency_key),
        receipt_bytes,
    );
    record_audit(
        caller,
        "traceability_batch_status",
        traceability_subject(&organization_id, &batch_key),
        now,
    )?;
    Ok(event)
}

#[allow(clippy::too_many_arguments)]
#[update]
fn transition_custody_status(
    organization_id: String,
    batch_key: String,
    custody_key: String,
    to: CustodyStatus,
    reason: String,
    evidence_refs: Vec<String>,
    idempotency_key: String,
) -> ApiResult<TraceabilityEvent> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    farm_manage_access(&organization_id, caller)?;
    let batch_key = checked_inventory_id(&batch_key, "batch_key")?;
    let custody_key = checked_inventory_id(&custody_key, "custody_key")?;
    let checked_reason = checked_inventory_text(&reason, "reason", kokonut_farm::MAX_TEXT_BYTES)?;
    let evidence_refs = checked_inventory_evidence(evidence_refs.clone())?;
    let request_json = inventory_request_json(
        &serde_json::json!({"organization_id":organization_id,"batch_key":batch_key,"custody_key":custody_key,"to":to.as_str(),"reason":reason,"evidence_refs":evidence_refs}),
    )?;
    if let Some(replay) = traceability_replay(
        "traceability_custody_status",
        caller,
        &idempotency_key,
        &request_json,
    )? {
        return Ok(replay);
    }
    let current = match load_or_initialize_traceability_record_status(
        &organization_id,
        &batch_key,
        TraceabilityEventType::Custody,
        &custody_key,
    )? {
        TraceabilityLifecycleStatus::Custody(status) => status,
        _ => return Err(CoreError::NotFound),
    };
    if !current.can_transition_to(to) {
        return Err(CoreError::InvalidInput(format!(
            "custody status transition from {} to {} is not allowed",
            current.as_str(),
            to.as_str()
        )));
    }
    let detail = TraceabilityDetail::CustodyStatus(CustodyStatusDetail {
        custody_key: custody_key.clone(),
        from: current,
        to,
    });
    complete_traceability_status_transition(
        "traceability_custody_status",
        caller,
        &idempotency_key,
        request_json,
        &organization_id,
        &batch_key,
        TraceabilityEventType::Custody,
        TraceabilityEventType::CustodyStatus,
        &custody_key,
        checked_reason,
        evidence_refs,
        detail,
        TraceabilityLifecycleStatus::Custody(to),
    )
}

#[allow(clippy::too_many_arguments)]
#[update]
fn transition_quality_status(
    organization_id: String,
    batch_key: String,
    quality_key: String,
    to: QualityStatus,
    reason: String,
    evidence_refs: Vec<String>,
    idempotency_key: String,
) -> ApiResult<TraceabilityEvent> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    farm_manage_access(&organization_id, caller)?;
    let batch_key = checked_inventory_id(&batch_key, "batch_key")?;
    let quality_key = checked_inventory_id(&quality_key, "quality_key")?;
    let checked_reason = checked_inventory_text(&reason, "reason", kokonut_farm::MAX_TEXT_BYTES)?;
    let evidence_refs = checked_inventory_evidence(evidence_refs.clone())?;
    let request_json = inventory_request_json(
        &serde_json::json!({"organization_id":organization_id,"batch_key":batch_key,"quality_key":quality_key,"to":to.as_str(),"reason":reason,"evidence_refs":evidence_refs}),
    )?;
    if let Some(replay) = traceability_replay(
        "traceability_quality_status",
        caller,
        &idempotency_key,
        &request_json,
    )? {
        return Ok(replay);
    }
    let current = match load_or_initialize_traceability_record_status(
        &organization_id,
        &batch_key,
        TraceabilityEventType::Quality,
        &quality_key,
    )? {
        TraceabilityLifecycleStatus::Quality(status) => status,
        _ => return Err(CoreError::NotFound),
    };
    if !current.can_transition_to(to) {
        return Err(CoreError::InvalidInput(format!(
            "quality status transition from {} to {} is not allowed",
            current.as_str(),
            to.as_str()
        )));
    }
    let detail = TraceabilityDetail::QualityStatus(QualityStatusDetail {
        quality_key: quality_key.clone(),
        from: current,
        to,
    });
    complete_traceability_status_transition(
        "traceability_quality_status",
        caller,
        &idempotency_key,
        request_json,
        &organization_id,
        &batch_key,
        TraceabilityEventType::Quality,
        TraceabilityEventType::QualityStatus,
        &quality_key,
        checked_reason,
        evidence_refs,
        detail,
        TraceabilityLifecycleStatus::Quality(to),
    )
}

#[allow(clippy::too_many_arguments)]
#[update]
fn transition_certificate_status(
    organization_id: String,
    batch_key: String,
    certificate_key: String,
    to: CertificateStatus,
    reason: String,
    evidence_refs: Vec<String>,
    idempotency_key: String,
) -> ApiResult<TraceabilityEvent> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    farm_manage_access(&organization_id, caller)?;
    let batch_key = checked_inventory_id(&batch_key, "batch_key")?;
    let certificate_key = checked_inventory_id(&certificate_key, "certificate_key")?;
    let checked_reason = checked_inventory_text(&reason, "reason", kokonut_farm::MAX_TEXT_BYTES)?;
    let evidence_refs = checked_inventory_evidence(evidence_refs.clone())?;
    let request_json = inventory_request_json(
        &serde_json::json!({"organization_id":organization_id,"batch_key":batch_key,"certificate_key":certificate_key,"to":to.as_str(),"reason":reason,"evidence_refs":evidence_refs}),
    )?;
    if let Some(replay) = traceability_replay(
        "traceability_certificate_status",
        caller,
        &idempotency_key,
        &request_json,
    )? {
        return Ok(replay);
    }
    let current = match load_or_initialize_traceability_record_status(
        &organization_id,
        &batch_key,
        TraceabilityEventType::Certificate,
        &certificate_key,
    )? {
        TraceabilityLifecycleStatus::Certificate(status) => status,
        _ => return Err(CoreError::NotFound),
    };
    if !current.can_transition_to(to) {
        return Err(CoreError::InvalidInput(format!(
            "certificate status transition from {} to {} is not allowed",
            current.as_str(),
            to.as_str()
        )));
    }
    let detail = TraceabilityDetail::CertificateStatus(CertificateStatusDetail {
        certificate_key: certificate_key.clone(),
        from: current,
        to,
    });
    complete_traceability_status_transition(
        "traceability_certificate_status",
        caller,
        &idempotency_key,
        request_json,
        &organization_id,
        &batch_key,
        TraceabilityEventType::Certificate,
        TraceabilityEventType::CertificateStatus,
        &certificate_key,
        checked_reason,
        evidence_refs,
        detail,
        TraceabilityLifecycleStatus::Certificate(to),
    )
}

#[allow(clippy::too_many_arguments)]
#[update]
fn transition_provenance_status(
    organization_id: String,
    batch_key: String,
    provenance_key: String,
    to: ProvenanceStatus,
    reason: String,
    evidence_refs: Vec<String>,
    idempotency_key: String,
) -> ApiResult<TraceabilityEvent> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    farm_manage_access(&organization_id, caller)?;
    let batch_key = checked_inventory_id(&batch_key, "batch_key")?;
    let provenance_key = checked_inventory_id(&provenance_key, "provenance_key")?;
    let checked_reason = checked_inventory_text(&reason, "reason", kokonut_farm::MAX_TEXT_BYTES)?;
    let evidence_refs = checked_inventory_evidence(evidence_refs.clone())?;
    let request_json = inventory_request_json(
        &serde_json::json!({"organization_id":organization_id,"batch_key":batch_key,"provenance_key":provenance_key,"to":to.as_str(),"reason":reason,"evidence_refs":evidence_refs}),
    )?;
    if let Some(replay) = traceability_replay(
        "traceability_provenance_status",
        caller,
        &idempotency_key,
        &request_json,
    )? {
        return Ok(replay);
    }
    let current = match load_or_initialize_traceability_record_status(
        &organization_id,
        &batch_key,
        TraceabilityEventType::Provenance,
        &provenance_key,
    )? {
        TraceabilityLifecycleStatus::Provenance(status) => status,
        _ => return Err(CoreError::NotFound),
    };
    if !current.can_transition_to(to) {
        return Err(CoreError::InvalidInput(format!(
            "provenance status transition from {} to {} is not allowed",
            current.as_str(),
            to.as_str()
        )));
    }
    let detail = TraceabilityDetail::ProvenanceStatus(ProvenanceStatusDetail {
        provenance_key: provenance_key.clone(),
        from: current,
        to,
    });
    complete_traceability_status_transition(
        "traceability_provenance_status",
        caller,
        &idempotency_key,
        request_json,
        &organization_id,
        &batch_key,
        TraceabilityEventType::Provenance,
        TraceabilityEventType::ProvenanceStatus,
        &provenance_key,
        checked_reason,
        evidence_refs,
        detail,
        TraceabilityLifecycleStatus::Provenance(to),
    )
}

#[allow(clippy::too_many_arguments)]
#[update]
fn transfer_custody(
    organization_id: String,
    batch_key: String,
    to: Principal,
    to_location: String,
    quantity: u64,
    reason: String,
    transfer_method: Option<String>,
    vehicle_id: Option<String>,
    notes: Option<String>,
    evidence_refs: Vec<String>,
    idempotency_key: String,
    details: Option<CustodyDetailsInput>,
) -> ApiResult<TraceabilityEvent> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    farm_manage_access(&organization_id, caller)?;
    let batch_key = checked_inventory_id(&batch_key, "batch_key")?;
    let to_location = checked_inventory_id(&to_location, "to_location")?;
    let checked_reason = checked_inventory_text(&reason, "reason", kokonut_farm::MAX_TEXT_BYTES)?;
    let transfer_method = checked_inventory_optional_text(transfer_method, "transfer_method", 100)?;
    let vehicle_id = checked_inventory_optional_text(vehicle_id, "vehicle_id", 100)?;
    let notes = checked_inventory_optional_text(notes, "notes", kokonut_farm::MAX_TEXT_BYTES)?;
    let details = details.unwrap_or_default();
    let received_at_ns = details.received_at_ns;
    let temperature_at_transfer_c_scaled = checked_quality_bounded_u64(
        details.temperature_at_transfer_c_scaled,
        "temperature_at_transfer_c_scaled",
        99_999,
    )?;
    let gps_point = details.gps_point;
    let from_actor_name =
        checked_inventory_optional_text(details.from_actor_name, "from_actor_name", 250)?;
    let from_actor_type =
        checked_inventory_optional_text(details.from_actor_type, "from_actor_type", 100)?;
    let to_actor_name =
        checked_inventory_optional_text(details.to_actor_name, "to_actor_name", 250)?;
    let to_actor_type =
        checked_inventory_optional_text(details.to_actor_type, "to_actor_type", 100)?;
    let sequence_num = details.sequence_num;
    let source_system =
        checked_inventory_optional_text(details.source_system, "source_system", 100)?;
    let source_id = checked_inventory_optional_text(details.source_id, "source_id", 255)?;
    let evidence_refs = checked_inventory_evidence(evidence_refs.clone())?;
    checked_amount(quantity, "quantity")?;
    let request_json = inventory_request_json(
        &serde_json::json!({"organization_id":organization_id,"batch_key":batch_key,"to":to.to_text(),"to_location":to_location,"quantity":quantity,"reason":reason,"transfer_method":transfer_method,"vehicle_id":vehicle_id,"notes":notes,"received_at_ns":received_at_ns,"temperature_at_transfer_c_scaled":temperature_at_transfer_c_scaled,"gps_point":gps_point,"from_actor_name":from_actor_name,"from_actor_type":from_actor_type,"to_actor_name":to_actor_name,"to_actor_type":to_actor_type,"sequence_num":sequence_num,"source_system":source_system,"source_id":source_id,"evidence_refs":evidence_refs}),
    )?;
    if let Some(replay) = traceability_replay(
        "traceability_custody",
        caller,
        &idempotency_key,
        &request_json,
    )? {
        return Ok(replay);
    }
    let batch = load_batch(&organization_id, &batch_key)?;
    if quantity > batch.quantity {
        return Err(CoreError::InvalidInput(
            "custody quantity cannot exceed batch quantity".to_owned(),
        ));
    }
    if to == Principal::anonymous() {
        return Err(CoreError::InvalidInput("to cannot be anonymous".to_owned()));
    }
    let custody_key = format!("{batch_key}:{idempotency_key}");
    let detail = Custody {
        custody_key: custody_key.clone(),
        from: caller,
        to,
        from_location: Some(batch.location_id.clone()),
        to_location,
        quantity,
        unit: batch.unit,
        reason: checked_reason.clone(),
        evidence_refs: evidence_refs.clone(),
        transfer_method,
        vehicle_id,
        notes,
        received_at_ns,
        temperature_at_transfer_c_scaled,
        gps_point,
        from_actor_name,
        from_actor_type,
        to_actor_name,
        to_actor_type,
        sequence_num,
        source_system,
        source_id,
        status: CustodyStatus::Pending,
    };
    let event = commit_traceability_event(
        "traceability_custody",
        caller,
        &idempotency_key,
        request_json,
        &organization_id,
        &batch_key,
        TraceabilityEventType::Custody,
        Some(checked_reason),
        evidence_refs,
        TraceabilityDetail::Custody(detail),
        "transfer",
    )?;
    save_traceability_record_status(
        &organization_id,
        &batch_key,
        TraceabilityEventType::Custody,
        &custody_key,
        TraceabilityLifecycleStatus::Custody(CustodyStatus::Pending),
    )?;
    Ok(event)
}

#[allow(clippy::too_many_arguments)]
#[update]
fn record_quality(
    organization_id: String,
    batch_key: String,
    inspection_point: String,
    passed: bool,
    grade: Option<String>,
    reason: Option<String>,
    measurements: Option<QualityMeasurementsInput>,
    evidence_refs: Vec<String>,
    idempotency_key: String,
) -> ApiResult<TraceabilityEvent> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    farm_review_access(&organization_id, caller)?;
    let batch_key = checked_inventory_id(&batch_key, "batch_key")?;
    let inspection_point = checked_inventory_id(&inspection_point, "inspection_point")?;
    let grade = checked_inventory_optional(grade, "grade")?;
    let checked_reason = checked_inventory_reason(reason.clone())?;
    let measurements = measurements.unwrap_or_default();
    let inspector_name =
        checked_inventory_optional_text(measurements.inspector_name, "inspector_name", 250)?;
    let inspector_org =
        checked_inventory_optional_text(measurements.inspector_org, "inspector_org", 250)?;
    let score_scaled =
        checked_quality_bounded_u64(measurements.score_scaled, "score_scaled", 10_000)?;
    let moisture_pct_scaled = checked_quality_bounded_i64(
        measurements.moisture_pct_scaled,
        "moisture_pct_scaled",
        -99_999,
        99_999,
    )?;
    let foreign_material_pct_scaled = checked_quality_bounded_i64(
        measurements.foreign_material_pct_scaled,
        "foreign_material_pct_scaled",
        -99_999,
        99_999,
    )?;
    let temperature_c_scaled = checked_quality_bounded_u64(
        measurements.temperature_c_scaled,
        "temperature_c_scaled",
        99_999,
    )?;
    let appearance_score_scaled = checked_quality_bounded_i64(
        measurements.appearance_score_scaled,
        "appearance_score_scaled",
        -99_999,
        99_999,
    )?;
    let freshness_score_scaled = checked_quality_bounded_i64(
        measurements.freshness_score_scaled,
        "freshness_score_scaled",
        -99_999,
        99_999,
    )?;
    let size_uniformity_scaled = checked_quality_bounded_i64(
        measurements.size_uniformity_scaled,
        "size_uniformity_scaled",
        -99_999,
        99_999,
    )?;
    let defect_count = measurements.defect_count;
    let defect_notes =
        checked_inventory_optional_text(measurements.defect_notes, "defect_notes", 4096)?;
    let corrective_action =
        checked_inventory_optional_text(measurements.corrective_action, "corrective_action", 4096)?;
    let notes = checked_inventory_optional_text(measurements.notes, "notes", 4096)?;
    let evidence_refs = checked_inventory_evidence(evidence_refs.clone())?;
    let request_json = inventory_request_json(
        &serde_json::json!({"organization_id":organization_id,"batch_key":batch_key,"inspection_point":inspection_point,"passed":passed,"grade":grade,"reason":reason,"inspector_name":inspector_name,"inspector_org":inspector_org,"score_scaled":score_scaled,"moisture_pct_scaled":moisture_pct_scaled,"foreign_material_pct_scaled":foreign_material_pct_scaled,"temperature_c_scaled":temperature_c_scaled,"appearance_score_scaled":appearance_score_scaled,"freshness_score_scaled":freshness_score_scaled,"size_uniformity_scaled":size_uniformity_scaled,"defect_count":defect_count,"defect_notes":defect_notes,"corrective_action":corrective_action,"notes":notes,"evidence_refs":evidence_refs}),
    )?;
    if let Some(replay) = traceability_replay(
        "traceability_quality",
        caller,
        &idempotency_key,
        &request_json,
    )? {
        return Ok(replay);
    }
    let _ = load_batch(&organization_id, &batch_key)?;
    let quality_key = format!("{batch_key}:{idempotency_key}");
    let detail = Quality {
        quality_key: quality_key.clone(),
        inspection_point,
        passed,
        grade,
        reason: checked_reason.clone(),
        evidence_refs: evidence_refs.clone(),
        inspector_name,
        inspector_org,
        score_scaled,
        moisture_pct_scaled,
        foreign_material_pct_scaled,
        temperature_c_scaled,
        appearance_score_scaled,
        freshness_score_scaled,
        size_uniformity_scaled,
        defect_count,
        defect_notes,
        corrective_action,
        notes,
        status: QualityStatus::Recorded,
    };
    let event = commit_traceability_event(
        "traceability_quality",
        caller,
        &idempotency_key,
        request_json,
        &organization_id,
        &batch_key,
        TraceabilityEventType::Quality,
        checked_reason,
        evidence_refs,
        TraceabilityDetail::Quality(detail),
        "inspection",
    )?;
    save_traceability_record_status(
        &organization_id,
        &batch_key,
        TraceabilityEventType::Quality,
        &quality_key,
        TraceabilityLifecycleStatus::Quality(QualityStatus::Recorded),
    )?;
    Ok(event)
}

#[allow(clippy::too_many_arguments)]
#[update]
fn record_certificate(
    organization_id: String,
    batch_key: String,
    certificate_key: String,
    name: String,
    issuing_body: String,
    certificate_number: Option<String>,
    issued_date: String,
    expiry_date: Option<String>,
    scope: Option<String>,
    scope_areas: Vec<String>,
    notes: Option<String>,
    evidence_refs: Vec<String>,
    idempotency_key: String,
) -> ApiResult<TraceabilityEvent> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    farm_review_access(&organization_id, caller)?;
    let batch_key = checked_inventory_id(&batch_key, "batch_key")?;
    let certificate_key = checked_inventory_id(&certificate_key, "certificate_key")?;
    let name = checked_inventory_id(&name, "name")?;
    let issuing_body = checked_inventory_id(&issuing_body, "issuing_body")?;
    let certificate_number = checked_inventory_optional(certificate_number, "certificate_number")?;
    let issued = checked_certificate_date(&issued_date, "issued_date", true)?
        .ok_or(CoreError::InvalidInput("issued_date required".to_owned()))?;
    let expiry_date = match expiry_date {
        Some(date) => checked_certificate_date(&date, "expiry_date", false)?,
        None => None,
    };
    let scope = checked_inventory_optional_text(scope, "scope", 100)?;
    let scope_areas = checked_certificate_scope_areas(scope_areas)?;
    let notes = checked_inventory_optional_text(notes, "notes", 4096)?;
    let evidence_refs = checked_inventory_evidence(evidence_refs.clone())?;
    let request_json = inventory_request_json(
        &serde_json::json!({"organization_id":organization_id,"batch_key":batch_key,"certificate_key":certificate_key,"name":name,"issuing_body":issuing_body,"certificate_number":certificate_number,"issued_date":issued_date,"expiry_date":expiry_date,"scope":scope,"scope_areas":scope_areas,"notes":notes,"evidence_refs":evidence_refs}),
    )?;
    if let Some(replay) = traceability_replay(
        "traceability_certificate",
        caller,
        &idempotency_key,
        &request_json,
    )? {
        return Ok(replay);
    }
    let _ = load_batch(&organization_id, &batch_key)?;
    let detail = Certificate {
        certificate_key: certificate_key.clone(),
        name,
        issuing_body,
        certificate_number,
        issued_date: issued,
        expiry_date,
        evidence_refs: evidence_refs.clone(),
        created_by: caller,
        scope,
        scope_areas,
        notes,
        status: CertificateStatus::Pending,
    };
    let event = commit_traceability_event(
        "traceability_certificate",
        caller,
        &idempotency_key,
        request_json,
        &organization_id,
        &batch_key,
        TraceabilityEventType::Certificate,
        Some("certificate recorded".to_owned()),
        evidence_refs,
        TraceabilityDetail::Certificate(detail),
        "certificate",
    )?;
    save_traceability_record_status(
        &organization_id,
        &batch_key,
        TraceabilityEventType::Certificate,
        &certificate_key,
        TraceabilityLifecycleStatus::Certificate(CertificateStatus::Pending),
    )?;
    Ok(event)
}

#[allow(clippy::too_many_arguments)]
#[update]
fn record_shipment(
    organization_id: String,
    batch_key: String,
    shipment_key: String,
    destination: String,
    quantity: u64,
    shipped_at_ns: u64,
    received_at_ns: Option<u64>,
    evidence_refs: Vec<String>,
    idempotency_key: String,
) -> ApiResult<TraceabilityEvent> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    farm_manage_access(&organization_id, caller)?;
    let batch_key = checked_inventory_id(&batch_key, "batch_key")?;
    let shipment_key = checked_inventory_id(&shipment_key, "shipment_key")?;
    let destination = checked_inventory_id(&destination, "destination")?;
    checked_amount(quantity, "quantity")?;
    if let Some(received_at_ns) = received_at_ns {
        if received_at_ns < shipped_at_ns {
            return Err(CoreError::InvalidInput(
                "received_at cannot precede shipped_at".to_owned(),
            ));
        }
    }
    let evidence_refs = checked_inventory_evidence(evidence_refs.clone())?;
    let request_json = inventory_request_json(
        &serde_json::json!({"organization_id":organization_id,"batch_key":batch_key,"shipment_key":shipment_key,"destination":destination,"quantity":quantity,"shipped_at_ns":shipped_at_ns,"received_at_ns":received_at_ns,"evidence_refs":evidence_refs}),
    )?;
    if let Some(replay) = traceability_replay(
        "traceability_shipment",
        caller,
        &idempotency_key,
        &request_json,
    )? {
        return Ok(replay);
    }
    let batch = load_batch(&organization_id, &batch_key)?;
    if quantity > batch.quantity {
        return Err(CoreError::InvalidInput(
            "shipment quantity cannot exceed batch quantity".to_owned(),
        ));
    }
    let detail = Shipment {
        shipment_key,
        destination,
        quantity,
        unit: batch.unit,
        shipped_at_ns,
        received_at_ns,
        evidence_refs: evidence_refs.clone(),
    };
    commit_traceability_event(
        "traceability_shipment",
        caller,
        &idempotency_key,
        request_json,
        &organization_id,
        &batch_key,
        TraceabilityEventType::Shipment,
        Some("shipment".to_owned()),
        evidence_refs,
        TraceabilityDetail::Shipment(detail),
        "shipment",
    )
}

#[allow(clippy::too_many_arguments)]
#[update]
fn add_provenance_link(
    organization_id: String,
    batch_key: String,
    provenance_key: String,
    linked_batch_key: String,
    relationship: String,
    reason: Option<String>,
    location_name: Option<String>,
    evidence_refs: Vec<String>,
    idempotency_key: String,
) -> ApiResult<TraceabilityEvent> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    farm_manage_access(&organization_id, caller)?;
    let batch_key = checked_inventory_id(&batch_key, "batch_key")?;
    let provenance_key = checked_inventory_id(&provenance_key, "provenance_key")?;
    let linked_batch_key = checked_inventory_id(&linked_batch_key, "linked_batch_key")?;
    let relationship = checked_inventory_id(&relationship, "relationship")?;
    let checked_reason = checked_inventory_reason(reason.clone())?;
    let location_name = checked_inventory_optional_text(location_name, "location_name", 250)?;
    let evidence_refs = checked_inventory_evidence(evidence_refs.clone())?;
    let request_json = inventory_request_json(
        &serde_json::json!({"organization_id":organization_id,"batch_key":batch_key,"provenance_key":provenance_key,"linked_batch_key":linked_batch_key,"relationship":relationship,"reason":reason,"location_name":location_name,"evidence_refs":evidence_refs}),
    )?;
    if let Some(replay) = traceability_replay(
        "traceability_provenance",
        caller,
        &idempotency_key,
        &request_json,
    )? {
        return Ok(replay);
    }
    let _ = load_batch(&organization_id, &batch_key)?;
    let _ = load_batch(&organization_id, &linked_batch_key)?;
    let detail = ProvenanceLink {
        provenance_key: provenance_key.clone(),
        linked_batch_key,
        relationship,
        reason: checked_reason.clone(),
        evidence_refs: evidence_refs.clone(),
        location_name,
        status: ProvenanceStatus::Recorded,
    };
    let event = commit_traceability_event(
        "traceability_provenance",
        caller,
        &idempotency_key,
        request_json,
        &organization_id,
        &batch_key,
        TraceabilityEventType::Provenance,
        checked_reason,
        evidence_refs,
        TraceabilityDetail::Provenance(detail),
        "provenance",
    )?;
    save_traceability_record_status(
        &organization_id,
        &batch_key,
        TraceabilityEventType::Provenance,
        &provenance_key,
        TraceabilityLifecycleStatus::Provenance(ProvenanceStatus::Recorded),
    )?;
    Ok(event)
}

#[query]
fn list_traceability_events(
    organization_id: String,
    batch_key: Option<String>,
    after_event_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<TraceabilityEventPage> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let limit = resolve_page_limit(limit)?;
    let prefix = match &batch_key {
        Some(batch_key) => format!("traceabilityevent:{organization_id}:{batch_key}:"),
        None => format!("traceabilityevent:{organization_id}:"),
    };
    let start = match after_event_key.as_deref() {
        Some(after) => {
            RangeBound::Excluded(traceability_event_storage_key(&organization_id, after))
        }
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = TRACEABILITY_EVENTS.with(|events| {
        let events = events.borrow();
        events
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<TraceabilityEvent>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_event_key = if has_more {
        entries.last().map(|entry| entry.event_key.clone())
    } else {
        None
    };
    Ok(TraceabilityEventPage {
        entries,
        next_after_event_key,
        scanned,
    })
}

// Phase 6 true-cost canister. Durable ledger, verified-only true-cost
// statement, allocation, budget, capital flow, reserve, reconciliation.
// Append-only where required; no credit; no payments; no 8 Forms.
pub use kokonut_true_cost::{
    Budget, CapitalFlow, CapitalFlowType, CostAllocation, CostCategory, LedgerEntryKind,
    LedgerEntryStatus, Reconciliation, Reserve, ReserveStatus, TrueCostStatement,
    TrueCostStatementSummaryEntry, TrueCostStatementSummarySnapshot, UsdCents, ValuationMethod,
};
use kokonut_true_cost::{
    LedgerEntry as TrueCostLedgerEntryKernel, LedgerEntryStatus as KernelLedgerStatus,
    TrueCostError,
};

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct TrueCostEntryInput {
    pub organization_id: String,
    pub entry_key: String,
    pub kind: LedgerEntryKind,
    pub amount: i64,
    pub location_id: String,
    pub period_start_ns: u64,
    pub period_end_ns: u64,
    pub source_record: Option<String>,
    pub source_version: Option<u32>,
    pub evidence_refs: Vec<String>,
    pub cost_category: Option<CostCategory>,
    pub valuation_method: ValuationMethod,
    pub description: Option<String>,
    #[serde(default)]
    pub cost_subcategory: Option<String>,
    #[serde(default)]
    pub affected_population: Option<String>,
    #[serde(default)]
    pub uncertainty_level: Option<String>,
    #[serde(default)]
    pub source_system: Option<String>,
    #[serde(default)]
    pub source_id: Option<String>,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct TrueCostEntry {
    pub organization_id: String,
    pub entry_key: String,
    pub kind: LedgerEntryKind,
    pub amount: i64,
    pub location_id: String,
    pub period_start_ns: u64,
    pub period_end_ns: u64,
    pub source_record: Option<String>,
    pub source_version: Option<u32>,
    pub evidence_refs: Vec<String>,
    pub cost_category: Option<CostCategory>,
    pub valuation_method: ValuationMethod,
    pub description: Option<String>,
    #[serde(default)]
    pub cost_subcategory: Option<String>,
    #[serde(default)]
    pub affected_population: Option<String>,
    #[serde(default)]
    pub uncertainty_level: Option<String>,
    #[serde(default)]
    pub source_system: Option<String>,
    #[serde(default)]
    pub source_id: Option<String>,
    #[serde(default)]
    pub updated_by: Option<Principal>,
    pub status: LedgerEntryStatus,
    pub created_by: Principal,
    pub submitted_by: Option<Principal>,
    pub reviewed_by: Option<Principal>,
    pub review_reason: Option<String>,
    pub created_at_ns: u64,
    pub updated_at_ns: u64,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct TrueCostEntryPage {
    pub entries: Vec<TrueCostEntry>,
    pub next_after_entry_key: Option<String>,
    pub scanned: u32,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct TrueCostEntryReceipt {
    input: TrueCostEntryInput,
    result: TrueCostEntry,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct TrueCostEntryTransitionReceipt {
    organization_id: String,
    entry_key: String,
    reason: String,
    result: TrueCostEntry,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct TrueCostControlReceipt {
    request_json: String,
    result: JsonValue,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CostAllocationInput {
    pub organization_id: String,
    pub allocation_key: String,
    pub source_entry_key: String,
    pub target_entry_key: String,
    pub amount: i64,
    pub reason: String,
    pub evidence_refs: Vec<String>,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BudgetInput {
    pub organization_id: String,
    pub budget_key: String,
    pub period_start_ns: u64,
    pub period_end_ns: u64,
    pub planned: i64,
    pub actual: i64,
    pub reason: String,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CapitalFlowInput {
    pub organization_id: String,
    pub flow_key: String,
    pub from: String,
    pub to: String,
    pub amount: i64,
    pub reason: String,
    pub evidence_refs: Vec<String>,
    #[serde(default)]
    pub location_id: Option<String>,
    #[serde(default)]
    pub flow_type: Option<CapitalFlowType>,
    #[serde(default)]
    pub source_record: Option<String>,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ReserveInput {
    pub organization_id: String,
    pub reserve_key: String,
    pub amount: i64,
    pub reason: String,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ReconciliationInput {
    pub organization_id: String,
    pub reconciliation_key: String,
    pub expected: i64,
    pub actual: i64,
    pub reason: String,
}
fn true_cost_entry_key(organization_id: &str, entry_key: &str) -> String {
    format!("truecostentry:{organization_id}:{entry_key}")
}
fn true_cost_allocation_key(organization_id: &str, key: &str) -> String {
    format!("truecostallocation:{organization_id}:{key}")
}
fn true_cost_control_key(prefix: &str, organization_id: &str, key: &str) -> String {
    format!("truecost{prefix}:{organization_id}:{key}")
}
fn checked_choice_option(
    value: Option<String>,
    field: &str,
    allowed: &[&str],
) -> ApiResult<Option<String>> {
    match value {
        Some(value) => {
            let value = checked_inventory_id(&value, field)?;
            if !allowed.contains(&value.as_str()) {
                return Err(CoreError::InvalidInput(format!(
                    "{field} must be one of the source-defined values"
                )));
            }
            Ok(Some(value))
        }
        None => Ok(None),
    }
}

fn true_cost_error(error: TrueCostError) -> CoreError {
    CoreError::InvalidInput(error.message())
}
fn true_cost_subject(organization_id: &str, key: &str) -> AuditSubject {
    AuditSubject::farm_activity(format!("{organization_id}/true_cost/{key}"))
}
fn to_true_cost_kernel(entry: &TrueCostEntry) -> TrueCostLedgerEntryKernel {
    TrueCostLedgerEntryKernel {
        entry_key: entry.entry_key.clone(),
        kind: entry.kind,
        amount: UsdCents(entry.amount),
        location_id: entry.location_id.clone(),
        period_start_ns: entry.period_start_ns,
        period_end_ns: entry.period_end_ns,
        source_record: entry.source_record.clone(),
        source_version: entry.source_version,
        evidence_refs: entry.evidence_refs.clone(),
        cost_category: entry.cost_category,
        valuation_method: entry.valuation_method,
        description: entry.description.clone(),
        cost_subcategory: entry.cost_subcategory.clone(),
        affected_population: entry.affected_population.clone(),
        uncertainty_level: entry.uncertainty_level.clone(),
        source_system: entry.source_system.clone(),
        source_id: entry.source_id.clone(),
        updated_by: entry.updated_by.map(|p| p.to_text()),
        status: match entry.status {
            LedgerEntryStatus::Draft => KernelLedgerStatus::Draft,
            LedgerEntryStatus::Verified => KernelLedgerStatus::Verified,
            LedgerEntryStatus::Published => KernelLedgerStatus::Published,
            LedgerEntryStatus::Rejected => KernelLedgerStatus::Rejected,
        },
        created_by: entry.created_by.to_text(),
        submitted_by: entry.submitted_by.map(|p| p.to_text()),
        reviewed_by: entry.reviewed_by.map(|p| p.to_text()),
        review_reason: entry.review_reason.clone(),
        created_at_ns: entry.created_at_ns,
        updated_at_ns: entry.updated_at_ns,
    }
}
fn from_true_cost_kernel(
    organization_id: &str,
    kernel: TrueCostLedgerEntryKernel,
) -> ApiResult<TrueCostEntry> {
    Ok(TrueCostEntry {
        organization_id: organization_id.to_owned(),
        entry_key: kernel.entry_key,
        kind: kernel.kind,
        amount: kernel.amount.0,
        location_id: kernel.location_id,
        period_start_ns: kernel.period_start_ns,
        period_end_ns: kernel.period_end_ns,
        source_record: kernel.source_record,
        source_version: kernel.source_version,
        evidence_refs: kernel.evidence_refs,
        cost_category: kernel.cost_category,
        valuation_method: kernel.valuation_method,
        description: kernel.description,
        cost_subcategory: kernel.cost_subcategory,
        affected_population: kernel.affected_population,
        uncertainty_level: kernel.uncertainty_level,
        source_system: kernel.source_system,
        source_id: kernel.source_id,
        updated_by: match kernel.updated_by {
            Some(v) => Some(principal_from_kernel(&v)?),
            None => None,
        },
        status: match kernel.status {
            KernelLedgerStatus::Draft => LedgerEntryStatus::Draft,
            KernelLedgerStatus::Verified => LedgerEntryStatus::Verified,
            KernelLedgerStatus::Published => LedgerEntryStatus::Published,
            KernelLedgerStatus::Rejected => LedgerEntryStatus::Rejected,
        },
        created_by: principal_from_kernel(&kernel.created_by)?,
        submitted_by: match kernel.submitted_by {
            Some(v) => Some(principal_from_kernel(&v)?),
            None => None,
        },
        reviewed_by: match kernel.reviewed_by {
            Some(v) => Some(principal_from_kernel(&v)?),
            None => None,
        },
        review_reason: kernel.review_reason,
        created_at_ns: kernel.created_at_ns,
        updated_at_ns: kernel.updated_at_ns,
    })
}
fn load_true_cost_entry(organization_id: &str, entry_key: &str) -> ApiResult<TrueCostEntry> {
    let key = true_cost_entry_key(organization_id, entry_key);
    let stored = record_map_get(&TRUE_COST_LEDGER, &key).ok_or(CoreError::NotFound)?;
    decode(&stored.0)
}
fn save_true_cost_entry(entry: &TrueCostEntry) -> ApiResult<()> {
    let key = true_cost_entry_key(&entry.organization_id, &entry.entry_key);
    let bytes = encode_record(entry)?;
    record_map_put(&TRUE_COST_LEDGER, key, bytes);
    Ok(())
}
#[update]
fn record_true_cost_entry(
    input: TrueCostEntryInput,
    idempotency_key: String,
) -> ApiResult<TrueCostEntry> {
    #[cfg(feature = "budget-instrumentation")]
    let phase6_instructions_before = phase6_instructions_before();
    #[cfg(feature = "budget-instrumentation")]
    let phase6_stable_pages_before = phase6_stable_pages_before();

    let caller = authenticated_human_update_caller(&idempotency_key)?;
    let organization_id = checked_inventory_id(&input.organization_id, "organization_id")?;
    let entry_key = checked_inventory_id(&input.entry_key, "entry_key")?;
    let location_id = checked_inventory_id(&input.location_id, "location_id")?;
    let evidence_refs = checked_inventory_evidence(input.evidence_refs.clone())?;
    let (source_record, source_version) =
        checked_inventory_source(input.source_record.clone(), input.source_version)?;
    let description = checked_inventory_optional(input.description.clone(), "description")?;
    const COST_SUBCATEGORIES: &[&str] = &[
        "water_pollution",
        "soil_degradation",
        "pesticide_exposure",
        "cultural_erosion",
        "biodiversity_loss",
        "habitat_fragmentation",
        "air_pollution",
        "noise_pollution",
        "waste_disposal",
        "healthcare_cost",
        "lost_labor_days",
        "social_displacement",
        "knowledge_loss",
        "resource_depletion",
        "climate_damage",
        "other",
    ];
    let cost_subcategory = checked_choice_option(
        input.cost_subcategory.clone(),
        "cost_subcategory",
        COST_SUBCATEGORIES,
    )?;
    let affected_population = checked_inventory_optional_text(
        input.affected_population.clone(),
        "affected_population",
        200,
    )?;
    let uncertainty_level = checked_choice_option(
        input.uncertainty_level.clone(),
        "uncertainty_level",
        &["low", "medium", "high"],
    )?;
    let source_system =
        checked_inventory_optional_text(input.source_system.clone(), "source_system", 100)?;
    let source_id = checked_inventory_optional_text(input.source_id.clone(), "source_id", 255)?;
    let receipt_key = receipt_key("true_cost_entry", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: TrueCostEntryReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    farm_manage_access(&organization_id, caller)?;
    check_farm_location(&organization_id, &location_id, None)?;
    if input.amount <= 0 {
        return Err(CoreError::InvalidInput(
            "amount must be positive for a ledger entry".to_owned(),
        ));
    }
    let now = api::time();
    let mut kernel = TrueCostLedgerEntryKernel::new(
        entry_key.clone(),
        input.kind,
        UsdCents(input.amount),
        location_id,
        input.period_start_ns,
        input.period_end_ns,
        source_record,
        source_version,
        evidence_refs,
        input.cost_category,
        input.valuation_method,
        description,
        caller.to_text(),
        now,
    )
    .map_err(true_cost_error)?;
    kernel.cost_subcategory = cost_subcategory;
    kernel.affected_population = affected_population;
    kernel.uncertainty_level = uncertainty_level;
    let mut result = from_true_cost_kernel(&organization_id, kernel)?;
    result.source_system = source_system;
    result.source_id = source_id;
    result.updated_by = Some(caller);
    let receipt_bytes = encode_record(&TrueCostEntryReceipt {
        input,
        result: result.clone(),
    })?;
    save_true_cost_entry(&result)?;
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "true_cost_entry_recorded",
        true_cost_subject(&organization_id, &result.entry_key),
        now,
    )?;
    #[cfg(feature = "budget-instrumentation")]
    phase6_budget(
        "true_cost_entry",
        phase6_instructions_before,
        phase6_stable_pages_before,
    );

    Ok(result)
}

#[allow(clippy::too_many_arguments)]
fn true_cost_transition(
    operation: &str,
    caller: Principal,
    organization_id: &str,
    entry_key: &str,
    reason: &str,
    idempotency_key: &str,
    action: &str,
    transition: impl FnOnce(&mut TrueCostLedgerEntryKernel, &str, u64) -> Result<(), TrueCostError>,
) -> ApiResult<TrueCostEntry> {
    #[cfg(feature = "budget-instrumentation")]
    let phase6_instructions_before = phase6_instructions_before();
    #[cfg(feature = "budget-instrumentation")]
    let phase6_stable_pages_before = phase6_stable_pages_before();

    let reason = checked_inventory_text(reason, "reason", kokonut_true_cost::MAX_TEXT_BYTES)?;
    let receipt_key = receipt_key(operation, caller, idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: TrueCostEntryTransitionReceipt = decode(&bytes.0)?;
        if receipt.organization_id != organization_id
            || receipt.entry_key != entry_key
            || receipt.reason != reason
        {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let mut entry = load_true_cost_entry(organization_id, entry_key)?;
    let source_system = entry.source_system.clone();
    let source_id = entry.source_id.clone();
    let mut kernel = to_true_cost_kernel(&entry);
    let now = api::time();
    transition(&mut kernel, &caller.to_text(), now).map_err(true_cost_error)?;
    let mut result = from_true_cost_kernel(organization_id, kernel)?;
    result.source_system = source_system;
    result.source_id = source_id;
    result.updated_by = Some(caller);
    let receipt_bytes = encode_record(&TrueCostEntryTransitionReceipt {
        organization_id: organization_id.to_owned(),
        entry_key: entry_key.to_owned(),
        reason: reason.clone(),
        result: result.clone(),
    })?;
    let _ = &mut entry;
    save_true_cost_entry(&result)?;
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        action,
        true_cost_subject(organization_id, entry_key),
        now,
    )?;
    #[cfg(feature = "budget-instrumentation")]
    phase6_budget(
        "true_cost_verify",
        phase6_instructions_before,
        phase6_stable_pages_before,
    );

    Ok(result)
}

#[update]
fn verify_true_cost_entry(
    organization_id: String,
    entry_key: String,
    reason: String,
    idempotency_key: String,
) -> ApiResult<TrueCostEntry> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    farm_review_access(&organization_id, caller)?;
    true_cost_transition(
        "true_cost_verify",
        caller,
        &organization_id,
        &entry_key,
        &reason,
        &idempotency_key,
        "true_cost_verified",
        |kernel, actor, now| kernel.verify(actor, &reason, now),
    )
}
#[update]
fn reject_true_cost_entry(
    organization_id: String,
    entry_key: String,
    reason: String,
    idempotency_key: String,
) -> ApiResult<TrueCostEntry> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    farm_review_access(&organization_id, caller)?;
    true_cost_transition(
        "true_cost_reject",
        caller,
        &organization_id,
        &entry_key,
        &reason,
        &idempotency_key,
        "true_cost_rejected",
        |kernel, actor, now| kernel.reject(actor, &reason, now),
    )
}
#[update]
fn rework_true_cost_entry(
    organization_id: String,
    entry_key: String,
    reason: String,
    idempotency_key: String,
) -> ApiResult<TrueCostEntry> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    farm_review_access(&organization_id, caller)?;
    true_cost_transition(
        "true_cost_rework",
        caller,
        &organization_id,
        &entry_key,
        &reason,
        &idempotency_key,
        "true_cost_rework_requested",
        |kernel, actor, now| kernel.rework(actor, &reason, now),
    )
}
#[update]
fn publish_true_cost_entry(
    organization_id: String,
    entry_key: String,
    reason: String,
    idempotency_key: String,
) -> ApiResult<TrueCostEntry> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    farm_review_access(&organization_id, caller)?;
    true_cost_transition(
        "true_cost_publish",
        caller,
        &organization_id,
        &entry_key,
        &reason,
        &idempotency_key,
        "true_cost_published",
        |kernel, actor, now| kernel.publish(actor, now),
    )
}

#[query]
fn list_true_cost_entries(
    organization_id: String,
    after_entry_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<TrueCostEntryPage> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let limit = resolve_page_limit(limit)?;
    let prefix = format!("truecostentry:{organization_id}:");
    let start = match after_entry_key.as_deref() {
        Some(after) => RangeBound::Excluded(true_cost_entry_key(&organization_id, after)),
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = TRUE_COST_LEDGER.with(|ledger| {
        let ledger = ledger.borrow();
        ledger
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<TrueCostEntry>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_entry_key = if has_more {
        entries.last().map(|entry| entry.entry_key.clone())
    } else {
        None
    };
    Ok(TrueCostEntryPage {
        entries,
        next_after_entry_key,
        scanned,
    })
}

fn true_cost_control_replay<T: DeserializeOwned>(
    operation: &str,
    caller: Principal,
    idempotency_key: &str,
    request_json: &str,
) -> ApiResult<Option<T>> {
    let key = receipt_key(operation, caller, idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&key) {
        let receipt: TrueCostControlReceipt = decode(&bytes.0)?;
        if receipt.request_json != request_json {
            return Err(CoreError::IdempotencyConflict);
        }
        return serde_json::from_value(receipt.result)
            .map(Some)
            .map_err(|_| CoreError::StorageError);
    }
    Ok(None)
}
#[allow(clippy::too_many_arguments)]
fn save_true_cost_control<T: Serialize + Clone>(
    prefix: &str,
    operation: &str,
    caller: Principal,
    idempotency_key: &str,
    organization_id: &str,
    key_id: &str,
    request_json: String,
    result: &T,
) -> ApiResult<T> {
    let storage_key = true_cost_control_key(prefix, organization_id, key_id);
    let bytes = encode_record(result)?;
    TRUE_COST_CONTROLS.with(|controls| {
        controls
            .borrow_mut()
            .insert(storage_key, StableBytes(bytes));
    });
    let receipt = TrueCostControlReceipt {
        request_json,
        result: serde_json::to_value(result).map_err(|_| CoreError::StorageError)?,
    };
    let receipt_key = receipt_key(operation, caller, idempotency_key);
    let receipt_bytes = encode_record(&receipt)?;
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    Ok(result.clone())
}

#[update]
fn record_cost_allocation(
    input: CostAllocationInput,
    idempotency_key: String,
) -> ApiResult<CostAllocation> {
    #[cfg(feature = "budget-instrumentation")]
    let phase6_instructions_before = phase6_instructions_before();
    #[cfg(feature = "budget-instrumentation")]
    let phase6_stable_pages_before = phase6_stable_pages_before();

    let caller = authenticated_human_update_caller(&idempotency_key)?;
    let organization_id = checked_inventory_id(&input.organization_id, "organization_id")?;
    let allocation_key = checked_inventory_id(&input.allocation_key, "allocation_key")?;
    let source_entry_key = checked_inventory_id(&input.source_entry_key, "source_entry_key")?;
    let target_entry_key = checked_inventory_id(&input.target_entry_key, "target_entry_key")?;
    let reason =
        checked_inventory_text(&input.reason, "reason", kokonut_true_cost::MAX_TEXT_BYTES)?;
    let evidence_refs = checked_inventory_evidence(input.evidence_refs.clone())?;
    let request_json = inventory_request_json(
        &serde_json::json!({"organization_id":organization_id,"allocation_key":allocation_key,"source_entry_key":source_entry_key,"target_entry_key":target_entry_key,"amount":input.amount,"reason":reason,"evidence_refs":evidence_refs}),
    )?;
    if let Some(replay) = true_cost_control_replay::<CostAllocation>(
        "true_cost_allocation",
        caller,
        &idempotency_key,
        &request_json,
    )? {
        return Ok(replay);
    }
    farm_manage_access(&organization_id, caller)?;
    if input.amount <= 0 {
        return Err(CoreError::InvalidInput(
            "allocation amount must be positive".to_owned(),
        ));
    }
    let source_entry = load_true_cost_entry(&organization_id, &source_entry_key)?;
    let target_entry = load_true_cost_entry(&organization_id, &target_entry_key)?;
    let _ = target_entry;
    let source_kernel = to_true_cost_kernel(&source_entry);
    let allocation = CostAllocation {
        allocation_key: allocation_key.clone(),
        source_entry_key: source_entry_key.clone(),
        target_entry_key,
        amount: UsdCents(input.amount),
        reason,
        evidence_refs,
        allocated_by: caller.to_text(),
    }
    .checked()
    .map_err(true_cost_error)?;
    let prefix = format!("truecostallocation:{organization_id}:");
    let existing: Vec<StableBytes> = TRUE_COST_ALLOCATIONS.with(|allocations| {
        let allocations = allocations.borrow();
        allocations
            .range(..)
            .take_while(|entry| entry.key().starts_with(&prefix))
            .map(|entry| entry.value().clone())
            .collect()
    });
    let mut existing_allocations = Vec::new();
    for bytes in existing {
        let existing_allocation: CostAllocation = decode(&bytes.0)?;
        if existing_allocation.source_entry_key == source_entry_key {
            existing_allocations.push(existing_allocation);
        }
    }
    let refs = existing_allocations.iter().collect::<Vec<_>>();
    allocation
        .validate_against(&source_kernel, refs)
        .map_err(true_cost_error)?;
    let storage_key = true_cost_allocation_key(&organization_id, &allocation_key);
    let bytes = encode_record(&allocation)?;
    TRUE_COST_ALLOCATIONS.with(|allocations| {
        allocations
            .borrow_mut()
            .insert(storage_key, StableBytes(bytes));
    });
    let receipt = TrueCostControlReceipt {
        request_json,
        result: serde_json::to_value(&allocation).map_err(|_| CoreError::StorageError)?,
    };
    let receipt_key = receipt_key("true_cost_allocation", caller, &idempotency_key);
    let receipt_bytes = encode_record(&receipt)?;
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "true_cost_allocation_recorded",
        true_cost_subject(&organization_id, &allocation_key),
        api::time(),
    )?;
    #[cfg(feature = "budget-instrumentation")]
    phase6_budget(
        "true_cost_allocation",
        phase6_instructions_before,
        phase6_stable_pages_before,
    );

    Ok(allocation)
}

#[update]
fn record_capital_flow(input: CapitalFlowInput, idempotency_key: String) -> ApiResult<CapitalFlow> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    let organization_id = checked_inventory_id(&input.organization_id, "organization_id")?;
    let flow_key = checked_inventory_id(&input.flow_key, "flow_key")?;
    let from = checked_inventory_id(&input.from, "from")?;
    let to = checked_inventory_id(&input.to, "to")?;
    let reason =
        checked_inventory_text(&input.reason, "reason", kokonut_true_cost::MAX_TEXT_BYTES)?;
    let evidence_refs = checked_inventory_evidence(input.evidence_refs.clone())?;
    let location_id = checked_inventory_optional(input.location_id.clone(), "location_id")?;
    let source_record = checked_inventory_optional(input.source_record.clone(), "source_record")?;
    let flow_type = input.flow_type.unwrap_or(CapitalFlowType::Transfer);
    let request_json = inventory_request_json(
        &serde_json::json!({"organization_id":organization_id,"flow_key":flow_key,"from":from,"to":to,"amount":input.amount,"reason":reason,"evidence_refs":evidence_refs,"location_id":location_id,"flow_type":flow_type.as_str(),"source_record":source_record}),
    )?;
    if let Some(replay) = true_cost_control_replay::<CapitalFlow>(
        "true_cost_capital_flow",
        caller,
        &idempotency_key,
        &request_json,
    )? {
        return Ok(replay);
    }
    farm_review_access(&organization_id, caller)?;
    if let Some(location_id) = location_id.as_deref() {
        check_farm_location(&organization_id, location_id, None)?;
    }
    let now = api::time();
    let actor = caller.to_text();
    let flow = CapitalFlow {
        flow_key: flow_key.clone(),
        from,
        to,
        amount: UsdCents(input.amount),
        reason,
        evidence_refs,
        location_id,
        flow_type,
        status: LedgerEntryStatus::Draft,
        source_record,
        created_by: actor.clone(),
        created_at_ns: now,
        approved_by: actor,
    }
    .checked()
    .map_err(true_cost_error)?;
    let result = save_true_cost_control(
        "flow",
        "true_cost_capital_flow",
        caller,
        &idempotency_key,
        &organization_id,
        &flow_key,
        request_json,
        &flow,
    )?;
    record_audit(
        caller,
        "true_cost_capital_flow_recorded",
        true_cost_subject(&organization_id, &flow_key),
        now,
    )?;
    Ok(result)
}

#[update]
fn record_true_cost_budget(input: BudgetInput, idempotency_key: String) -> ApiResult<Budget> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    let organization_id = checked_inventory_id(&input.organization_id, "organization_id")?;
    let budget_key = checked_inventory_id(&input.budget_key, "budget_key")?;
    let reason =
        checked_inventory_text(&input.reason, "reason", kokonut_true_cost::MAX_TEXT_BYTES)?;
    let request_json = inventory_request_json(
        &serde_json::json!({"organization_id":organization_id,"budget_key":budget_key,"period_start_ns":input.period_start_ns,"period_end_ns":input.period_end_ns,"planned":input.planned,"actual":input.actual,"reason":reason}),
    )?;
    if let Some(replay) = true_cost_control_replay::<Budget>(
        "true_cost_budget",
        caller,
        &idempotency_key,
        &request_json,
    )? {
        return Ok(replay);
    }
    farm_review_access(&organization_id, caller)?;
    let budget = Budget {
        budget_key: budget_key.clone(),
        period_start_ns: input.period_start_ns,
        period_end_ns: input.period_end_ns,
        planned: UsdCents(input.planned),
        actual: UsdCents(input.actual),
        reason,
        approved_by: caller.to_text(),
    }
    .checked()
    .map_err(true_cost_error)?;
    let result = save_true_cost_control(
        "budget",
        "true_cost_budget",
        caller,
        &idempotency_key,
        &organization_id,
        &budget_key,
        request_json,
        &budget,
    )?;
    record_audit(
        caller,
        "true_cost_budget_recorded",
        true_cost_subject(&organization_id, &budget_key),
        api::time(),
    )?;
    Ok(result)
}

#[update]
fn propose_true_cost_reserve(input: ReserveInput, idempotency_key: String) -> ApiResult<Reserve> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    let organization_id = checked_inventory_id(&input.organization_id, "organization_id")?;
    let reserve_key = checked_inventory_id(&input.reserve_key, "reserve_key")?;
    let reason =
        checked_inventory_text(&input.reason, "reason", kokonut_true_cost::MAX_TEXT_BYTES)?;
    let request_json = inventory_request_json(
        &serde_json::json!({"organization_id":organization_id,"reserve_key":reserve_key,"amount":input.amount,"reason":reason}),
    )?;
    if let Some(replay) = true_cost_control_replay::<Reserve>(
        "true_cost_reserve_propose",
        caller,
        &idempotency_key,
        &request_json,
    )? {
        return Ok(replay);
    }
    farm_manage_access(&organization_id, caller)?;
    let reserve = Reserve::new(
        reserve_key.clone(),
        UsdCents(input.amount),
        reason,
        caller.to_text(),
    )
    .map_err(true_cost_error)?;
    let result = save_true_cost_control(
        "reserve",
        "true_cost_reserve_propose",
        caller,
        &idempotency_key,
        &organization_id,
        &reserve_key,
        request_json,
        &reserve,
    )?;
    record_audit(
        caller,
        "true_cost_reserve_proposed",
        true_cost_subject(&organization_id, &reserve_key),
        api::time(),
    )?;
    Ok(result)
}
#[update]
fn approve_true_cost_reserve(
    organization_id: String,
    reserve_key: String,
    reason: String,
    idempotency_key: String,
) -> ApiResult<Reserve> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    let reserve_key = checked_inventory_id(&reserve_key, "reserve_key")?;
    let reason = checked_inventory_text(&reason, "reason", kokonut_true_cost::MAX_TEXT_BYTES)?;
    let request_json = inventory_request_json(
        &serde_json::json!({"organization_id":organization_id,"reserve_key":reserve_key,"reason":reason}),
    )?;
    if let Some(replay) = true_cost_control_replay::<Reserve>(
        "true_cost_reserve_approve",
        caller,
        &idempotency_key,
        &request_json,
    )? {
        return Ok(replay);
    }
    farm_review_access(&organization_id, caller)?;
    let storage_key = true_cost_control_key("reserve", &organization_id, &reserve_key);
    let stored = record_map_get(&TRUE_COST_CONTROLS, &storage_key).ok_or(CoreError::NotFound)?;
    let mut reserve: Reserve = decode(&stored.0)?;
    reserve
        .approve(&caller.to_text())
        .map_err(true_cost_error)?;
    let result = save_true_cost_control(
        "reserve",
        "true_cost_reserve_approve",
        caller,
        &idempotency_key,
        &organization_id,
        &reserve_key,
        request_json,
        &reserve,
    )?;
    record_audit(
        caller,
        "true_cost_reserve_approved",
        true_cost_subject(&organization_id, &reserve_key),
        api::time(),
    )?;
    Ok(result)
}
#[update]
fn reject_true_cost_reserve(
    organization_id: String,
    reserve_key: String,
    reason: String,
    idempotency_key: String,
) -> ApiResult<Reserve> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    let reserve_key = checked_inventory_id(&reserve_key, "reserve_key")?;
    let reason = checked_inventory_text(&reason, "reason", kokonut_true_cost::MAX_TEXT_BYTES)?;
    let request_json = inventory_request_json(
        &serde_json::json!({"organization_id":organization_id,"reserve_key":reserve_key,"reason":reason}),
    )?;
    if let Some(replay) = true_cost_control_replay::<Reserve>(
        "true_cost_reserve_reject",
        caller,
        &idempotency_key,
        &request_json,
    )? {
        return Ok(replay);
    }
    farm_review_access(&organization_id, caller)?;
    let storage_key = true_cost_control_key("reserve", &organization_id, &reserve_key);
    let stored = record_map_get(&TRUE_COST_CONTROLS, &storage_key).ok_or(CoreError::NotFound)?;
    let mut reserve: Reserve = decode(&stored.0)?;
    reserve.reject(&caller.to_text()).map_err(true_cost_error)?;
    let result = save_true_cost_control(
        "reserve",
        "true_cost_reserve_reject",
        caller,
        &idempotency_key,
        &organization_id,
        &reserve_key,
        request_json,
        &reserve,
    )?;
    record_audit(
        caller,
        "true_cost_reserve_rejected",
        true_cost_subject(&organization_id, &reserve_key),
        api::time(),
    )?;
    Ok(result)
}

#[update]
fn reconcile_true_cost(
    input: ReconciliationInput,
    idempotency_key: String,
) -> ApiResult<Reconciliation> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    let organization_id = checked_inventory_id(&input.organization_id, "organization_id")?;
    let reconciliation_key = checked_inventory_id(&input.reconciliation_key, "reconciliation_key")?;
    let reason =
        checked_inventory_text(&input.reason, "reason", kokonut_true_cost::MAX_TEXT_BYTES)?;
    let request_json = inventory_request_json(
        &serde_json::json!({"organization_id":organization_id,"reconciliation_key":reconciliation_key,"expected":input.expected,"actual":input.actual,"reason":reason}),
    )?;
    if let Some(replay) = true_cost_control_replay::<Reconciliation>(
        "true_cost_reconciliation",
        caller,
        &idempotency_key,
        &request_json,
    )? {
        return Ok(replay);
    }
    farm_review_access(&organization_id, caller)?;
    let reconciliation = Reconciliation {
        reconciliation_key: reconciliation_key.clone(),
        expected: UsdCents(input.expected),
        actual: UsdCents(input.actual),
        reason,
        reviewed_by: caller.to_text(),
    }
    .checked()
    .map_err(true_cost_error)?;
    let result = save_true_cost_control(
        "reconciliation",
        "true_cost_reconciliation",
        caller,
        &idempotency_key,
        &organization_id,
        &reconciliation_key,
        request_json,
        &reconciliation,
    )?;
    record_audit(
        caller,
        "true_cost_reconciled",
        true_cost_subject(&organization_id, &reconciliation_key),
        api::time(),
    )?;
    Ok(result)
}

fn true_cost_statement_kernel_entries(
    organization_id: &str,
    location_id: Option<&str>,
    period_start_ns: Option<u64>,
    period_end_ns: Option<u64>,
) -> Vec<TrueCostLedgerEntryKernel> {
    let prefix = format!("truecostentry:{organization_id}:");
    TRUE_COST_LEDGER.with(|ledger| {
        let ledger = ledger.borrow();
        ledger
            .range(..)
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(512)
            .filter_map(|entry| decode::<TrueCostEntry>(&entry.value().0).ok())
            .filter(|entry| {
                location_id.is_none_or(|location| entry.location_id.as_str() == location)
            })
            .filter(|entry| period_start_ns.is_none_or(|start| entry.period_end_ns >= start))
            .filter(|entry| period_end_ns.is_none_or(|end| entry.period_start_ns <= end))
            .map(|entry| to_true_cost_kernel(&entry))
            .collect::<Vec<_>>()
    })
}

#[query]
fn get_true_cost_statement(
    organization_id: String,
    location_id: Option<String>,
    period_start_ns: Option<u64>,
    period_end_ns: Option<u64>,
) -> ApiResult<TrueCostStatement> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    if let (Some(start), Some(end)) = (period_start_ns, period_end_ns) {
        if start > end {
            return Err(CoreError::InvalidInput(
                "period_start must not exceed period_end".to_owned(),
            ));
        }
    }
    let location_id = checked_inventory_optional(location_id, "location_id")?;
    let entries = true_cost_statement_kernel_entries(
        &organization_id,
        location_id.as_deref(),
        period_start_ns,
        period_end_ns,
    );
    TrueCostStatement::from_entries(entries.iter()).map_err(true_cost_error)
}

/// Analytics reporting source: one bounded filtered true-cost statement
/// snapshot (statement + included verified/published entry metadata) computed
/// from one entry vector. Callable only by the configured Analytics integration
/// canister on behalf of the authenticated report requester.
#[update]
fn analytics_true_cost_statement_summary(
    organization_id: String,
    location_id: String,
    period_start_ns: Option<u64>,
    period_end_ns: Option<u64>,
    principal: Principal,
) -> ApiResult<TrueCostStatementSummarySnapshot> {
    let (organization_id, location_id) = analytics_summary_source_scope(
        &organization_id,
        &location_id,
        period_start_ns,
        period_end_ns,
        principal,
    )?;
    let entries = true_cost_statement_kernel_entries(
        &organization_id,
        Some(location_id.as_str()),
        period_start_ns,
        period_end_ns,
    );
    let statement = TrueCostStatement::from_entries(entries.iter()).map_err(true_cost_error)?;
    let source_entries = entries
        .iter()
        .filter(|entry| entry.is_verified_for_inclusion())
        .map(|entry| TrueCostStatementSummaryEntry {
            entry_key: entry.entry_key.clone(),
            kind: entry.kind,
            amount_cents: entry.amount.0,
            location_id: entry.location_id.clone(),
            period_start_ns: entry.period_start_ns,
            period_end_ns: entry.period_end_ns,
            status: entry.status,
        })
        .collect::<Vec<_>>();
    Ok(TrueCostStatementSummarySnapshot {
        statement,
        entries: source_entries,
    })
}

// Phase 8 T5 living-wage benchmark: bounded owner-managed record with one
// active row per location. Legacy 5.0 fallback, first-row selection and
// wage-score formulas remain reporting-only and are not ported.
#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum LivingWageBenchmarkStatus {
    Active,
    Superseded,
}
impl LivingWageBenchmarkStatus {
    fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Superseded => "superseded",
        }
    }
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct LivingWageBenchmarkInput {
    pub organization_id: String,
    pub benchmark_key: String,
    pub location_id: String,
    pub benchmark_date: String,
    pub country: String,
    pub living_wage_hourly_usd: i64,
    pub minimum_wage_hourly_usd: Option<i64>,
    pub source: Option<String>,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct LivingWageBenchmark {
    pub organization_id: String,
    pub benchmark_key: String,
    pub location_id: String,
    pub benchmark_date: String,
    pub country: String,
    pub living_wage_hourly_usd: i64,
    pub minimum_wage_hourly_usd: Option<i64>,
    pub source: Option<String>,
    pub status: LivingWageBenchmarkStatus,
    pub created_by: Principal,
    pub created_at_ns: u64,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct LivingWageBenchmarkPage {
    pub entries: Vec<LivingWageBenchmark>,
    pub next_after_benchmark_key: Option<String>,
    pub scanned: u32,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct LivingWageBenchmarkCreateReceipt {
    input: LivingWageBenchmarkInput,
    result: LivingWageBenchmark,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct LivingWageBenchmarkTransitionReceipt {
    request_json: String,
    result: LivingWageBenchmark,
}
fn living_wage_benchmark_storage_key(organization_id: &str, benchmark_key: &str) -> String {
    format!("livingwagebenchmark:{organization_id}:{benchmark_key}")
}
fn living_wage_active_storage_key(organization_id: &str, location_id: &str) -> String {
    format!("livingwageactive:{organization_id}:{location_id}")
}
fn living_wage_subject(organization_id: &str, benchmark_key: &str) -> AuditSubject {
    true_cost_subject(organization_id, &format!("living_wage/{benchmark_key}"))
}
fn load_living_wage_benchmark(
    organization_id: &str,
    benchmark_key: &str,
) -> ApiResult<LivingWageBenchmark> {
    let key = living_wage_benchmark_storage_key(organization_id, benchmark_key);
    let stored = record_map_get(&LIVING_WAGE_BENCHMARKS, &key).ok_or(CoreError::NotFound)?;
    decode(&stored.0)
}

#[update]
fn create_living_wage_benchmark(
    input: LivingWageBenchmarkInput,
    idempotency_key: String,
) -> ApiResult<LivingWageBenchmark> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    let receipt_key = receipt_key("living_wage_benchmark_create", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: LivingWageBenchmarkCreateReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let organization_id = checked_inventory_id(&input.organization_id, "organization_id")?;
    let benchmark_key = checked_inventory_id(&input.benchmark_key, "benchmark_key")?;
    let location_id = checked_inventory_id(&input.location_id, "location_id")?;
    let benchmark_date = checked_certificate_date(&input.benchmark_date, "benchmark_date", true)?
        .ok_or_else(|| {
        CoreError::InvalidInput("benchmark_date must not be empty".to_owned())
    })?;
    let country = checked_inventory_text(&input.country, "country", 100)?;
    let source = checked_inventory_optional_text(input.source.clone(), "source", 200)?;
    if input.living_wage_hourly_usd <= 0 {
        return Err(CoreError::InvalidInput(
            "living_wage_hourly_usd must be positive".to_owned(),
        ));
    }
    if let Some(minimum) = input.minimum_wage_hourly_usd {
        if minimum <= 0 {
            return Err(CoreError::InvalidInput(
                "minimum_wage_hourly_usd must be positive".to_owned(),
            ));
        }
    }
    farm_manage_access(&organization_id, caller)?;
    check_farm_location(&organization_id, &location_id, None)?;
    let key = living_wage_benchmark_storage_key(&organization_id, &benchmark_key);
    if record_map_contains(&LIVING_WAGE_BENCHMARKS, &key) {
        return Err(CoreError::AlreadyExists);
    }
    let active_key = living_wage_active_storage_key(&organization_id, &location_id);
    if record_map_contains(&LIVING_WAGE_ACTIVE_LOCATIONS, &active_key) {
        return Err(CoreError::AlreadyExists);
    }
    let created_at_ns = api::time();
    let result = LivingWageBenchmark {
        organization_id: organization_id.clone(),
        benchmark_key,
        location_id,
        benchmark_date,
        country,
        living_wage_hourly_usd: input.living_wage_hourly_usd,
        minimum_wage_hourly_usd: input.minimum_wage_hourly_usd,
        source,
        status: LivingWageBenchmarkStatus::Active,
        created_by: caller,
        created_at_ns,
    };
    let receipt_bytes = encode_record(&LivingWageBenchmarkCreateReceipt {
        input: input.clone(),
        result: result.clone(),
    })?;
    let record_bytes = encode_record(&result)?;
    let active_bytes = encode_record(&result.benchmark_key)?;
    record_map_put(
        &LIVING_WAGE_BENCHMARKS,
        living_wage_benchmark_storage_key(&result.organization_id, &result.benchmark_key),
        record_bytes,
    );
    record_map_put(&LIVING_WAGE_ACTIVE_LOCATIONS, active_key, active_bytes);
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "living_wage_benchmark_created",
        living_wage_subject(&result.organization_id, &result.benchmark_key),
        created_at_ns,
    )?;
    Ok(result)
}

#[update]
fn supersede_living_wage_benchmark(
    organization_id: String,
    benchmark_key: String,
    reason: String,
    evidence_refs: Vec<String>,
    idempotency_key: String,
) -> ApiResult<LivingWageBenchmark> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    let organization_id = checked_inventory_id(&organization_id, "organization_id")?;
    let benchmark_key = checked_inventory_id(&benchmark_key, "benchmark_key")?;
    let reason = checked_inventory_text(&reason, "reason", kokonut_true_cost::MAX_TEXT_BYTES)?;
    let evidence_refs = checked_inventory_evidence(evidence_refs)?;
    let request_json = inventory_request_json(
        &serde_json::json!({"organization_id":organization_id,"benchmark_key":benchmark_key,"reason":reason,"evidence_refs":evidence_refs}),
    )?;
    let receipt_key = receipt_key("living_wage_benchmark_supersede", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: LivingWageBenchmarkTransitionReceipt = decode(&bytes.0)?;
        if receipt.request_json != request_json {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    farm_manage_access(&organization_id, caller)?;
    let mut benchmark = load_living_wage_benchmark(&organization_id, &benchmark_key)?;
    if benchmark.status != LivingWageBenchmarkStatus::Active {
        return Err(CoreError::InvalidInput(format!(
            "living-wage benchmark transition from {} to superseded is not allowed",
            benchmark.status.as_str()
        )));
    }
    let active_key = living_wage_active_storage_key(&organization_id, &benchmark.location_id);
    let stored_active = record_map_get(&LIVING_WAGE_ACTIVE_LOCATIONS, &active_key)
        .ok_or(CoreError::StorageError)?;
    let active_benchmark_key: String = decode(&stored_active.0)?;
    if active_benchmark_key != benchmark_key {
        return Err(CoreError::StorageError);
    }
    benchmark.status = LivingWageBenchmarkStatus::Superseded;
    let record_bytes = encode_record(&benchmark)?;
    let receipt_bytes = encode_record(&LivingWageBenchmarkTransitionReceipt {
        request_json,
        result: benchmark.clone(),
    })?;
    record_map_put(
        &LIVING_WAGE_BENCHMARKS,
        living_wage_benchmark_storage_key(&organization_id, &benchmark_key),
        record_bytes,
    );
    record_map_remove(&LIVING_WAGE_ACTIVE_LOCATIONS, &active_key);
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "living_wage_benchmark_superseded",
        living_wage_subject(&organization_id, &benchmark_key),
        api::time(),
    )?;
    Ok(benchmark)
}

#[query]
fn get_living_wage_benchmark(
    organization_id: String,
    benchmark_key: String,
) -> ApiResult<LivingWageBenchmark> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let benchmark_key = checked_inventory_id(&benchmark_key, "benchmark_key")?;
    load_living_wage_benchmark(&organization_id, &benchmark_key)
}

#[query]
fn list_living_wage_benchmarks(
    organization_id: String,
    after_benchmark_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<LivingWageBenchmarkPage> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let organization_id = checked_inventory_id(&organization_id, "organization_id")?;
    let limit = resolve_page_limit(limit)?;
    let prefix = format!("livingwagebenchmark:{organization_id}:");
    let start = match after_benchmark_key.as_deref() {
        Some(after) => {
            RangeBound::Excluded(living_wage_benchmark_storage_key(&organization_id, after))
        }
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = LIVING_WAGE_BENCHMARKS.with(|benchmarks| {
        let benchmarks = benchmarks.borrow();
        benchmarks
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<LivingWageBenchmark>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_benchmark_key = if has_more {
        entries.last().map(|entry| entry.benchmark_key.clone())
    } else {
        None
    };
    Ok(LivingWageBenchmarkPage {
        entries,
        next_after_benchmark_key,
        scanned,
    })
}

// Phase 8 T5 worker-safety observations: bounded owner-managed record.
// Legacy free-text/worker-identity fields and human-capital safety-score
// formulas remain reporting-only and are not ported.
#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum WorkerSafetyIncidentType {
    Injury,
    NearMiss,
    Illness,
    Exposure,
    Other,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum WorkerSafetySeverity {
    Minor,
    Moderate,
    Serious,
    Critical,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum WorkerSafetyObservationStatus {
    Open,
    Investigating,
    Resolved,
    Closed,
}
impl WorkerSafetyObservationStatus {
    fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Investigating => "investigating",
            Self::Resolved => "resolved",
            Self::Closed => "closed",
        }
    }

    fn rank(self) -> u8 {
        match self {
            Self::Open => 0,
            Self::Investigating => 1,
            Self::Resolved => 2,
            Self::Closed => 3,
        }
    }
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct WorkerSafetyObservationInput {
    pub organization_id: String,
    pub observation_key: String,
    pub location_id: String,
    pub observation_date: String,
    pub incident_type: WorkerSafetyIncidentType,
    pub severity: WorkerSafetySeverity,
    pub days_lost: u32,
    pub medical_cost_cents: i64,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct WorkerSafetyObservation {
    pub organization_id: String,
    pub observation_key: String,
    pub location_id: String,
    pub observation_date: String,
    pub incident_type: WorkerSafetyIncidentType,
    pub severity: WorkerSafetySeverity,
    pub days_lost: u32,
    pub medical_cost_cents: i64,
    pub status: WorkerSafetyObservationStatus,
    pub created_by: Principal,
    pub created_at_ns: u64,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct WorkerSafetyObservationPage {
    pub entries: Vec<WorkerSafetyObservation>,
    pub next_after_observation_key: Option<String>,
    pub scanned: u32,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct WorkerSafetyObservationCreateReceipt {
    input: WorkerSafetyObservationInput,
    result: WorkerSafetyObservation,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct WorkerSafetyObservationTransitionReceipt {
    request_json: String,
    result: WorkerSafetyObservation,
}

fn worker_safety_observation_storage_key(organization_id: &str, observation_key: &str) -> String {
    format!("workersafetyobservation:{organization_id}:{observation_key}")
}

fn worker_safety_subject(organization_id: &str, observation_key: &str) -> AuditSubject {
    true_cost_subject(organization_id, &format!("worker_safety/{observation_key}"))
}

fn load_worker_safety_observation(
    organization_id: &str,
    observation_key: &str,
) -> ApiResult<WorkerSafetyObservation> {
    let key = worker_safety_observation_storage_key(organization_id, observation_key);
    let stored = record_map_get(&WORKER_SAFETY_OBSERVATIONS, &key).ok_or(CoreError::NotFound)?;
    decode(&stored.0)
}

#[update]
fn create_worker_safety_observation(
    input: WorkerSafetyObservationInput,
    idempotency_key: String,
) -> ApiResult<WorkerSafetyObservation> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    let receipt_key = receipt_key("worker_safety_observation_create", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: WorkerSafetyObservationCreateReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let organization_id = checked_inventory_id(&input.organization_id, "organization_id")?;
    let observation_key = checked_inventory_id(&input.observation_key, "observation_key")?;
    let location_id = checked_inventory_id(&input.location_id, "location_id")?;
    let observation_date =
        checked_certificate_date(&input.observation_date, "observation_date", true)?.ok_or_else(
            || CoreError::InvalidInput("observation_date must not be empty".to_owned()),
        )?;
    if input.medical_cost_cents < 0 {
        return Err(CoreError::InvalidInput(
            "medical_cost_cents must be non-negative".to_owned(),
        ));
    }
    farm_manage_access(&organization_id, caller)?;
    check_farm_location(&organization_id, &location_id, None)?;
    let key = worker_safety_observation_storage_key(&organization_id, &observation_key);
    if record_map_contains(&WORKER_SAFETY_OBSERVATIONS, &key) {
        return Err(CoreError::AlreadyExists);
    }
    let created_at_ns = api::time();
    let result = WorkerSafetyObservation {
        organization_id: organization_id.clone(),
        observation_key,
        location_id,
        observation_date,
        incident_type: input.incident_type,
        severity: input.severity,
        days_lost: input.days_lost,
        medical_cost_cents: input.medical_cost_cents,
        status: WorkerSafetyObservationStatus::Open,
        created_by: caller,
        created_at_ns,
    };
    let receipt_bytes = encode_record(&WorkerSafetyObservationCreateReceipt {
        input: input.clone(),
        result: result.clone(),
    })?;
    let record_bytes = encode_record(&result)?;
    record_map_put(
        &WORKER_SAFETY_OBSERVATIONS,
        worker_safety_observation_storage_key(&result.organization_id, &result.observation_key),
        record_bytes,
    );
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "worker_safety_observation_created",
        worker_safety_subject(&result.organization_id, &result.observation_key),
        created_at_ns,
    )?;
    Ok(result)
}

#[update]
fn update_worker_safety_observation_status(
    organization_id: String,
    observation_key: String,
    new_status: WorkerSafetyObservationStatus,
    reason: String,
    evidence_refs: Vec<String>,
    idempotency_key: String,
) -> ApiResult<WorkerSafetyObservation> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    let organization_id = checked_inventory_id(&organization_id, "organization_id")?;
    let observation_key = checked_inventory_id(&observation_key, "observation_key")?;
    let reason = checked_inventory_text(&reason, "reason", kokonut_true_cost::MAX_TEXT_BYTES)?;
    let evidence_refs = checked_inventory_evidence(evidence_refs)?;
    let request_json = inventory_request_json(&serde_json::json!({
        "organization_id": organization_id,
        "observation_key": observation_key,
        "new_status": new_status.as_str(),
        "reason": reason,
        "evidence_refs": evidence_refs
    }))?;
    let receipt_key = receipt_key(
        "worker_safety_observation_status_update",
        caller,
        &idempotency_key,
    );
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: WorkerSafetyObservationTransitionReceipt = decode(&bytes.0)?;
        if receipt.request_json != request_json {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    farm_manage_access(&organization_id, caller)?;
    let mut observation = load_worker_safety_observation(&organization_id, &observation_key)?;
    if new_status.rank() <= observation.status.rank() {
        return Err(CoreError::InvalidInput(format!(
            "worker-safety observation transition from {} to {} is not allowed",
            observation.status.as_str(),
            new_status.as_str()
        )));
    }
    observation.status = new_status;
    let record_bytes = encode_record(&observation)?;
    let receipt_bytes = encode_record(&WorkerSafetyObservationTransitionReceipt {
        request_json,
        result: observation.clone(),
    })?;
    record_map_put(
        &WORKER_SAFETY_OBSERVATIONS,
        worker_safety_observation_storage_key(&organization_id, &observation_key),
        record_bytes,
    );
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "worker_safety_observation_status_updated",
        worker_safety_subject(&organization_id, &observation_key),
        api::time(),
    )?;
    Ok(observation)
}

#[query]
fn get_worker_safety_observation(
    organization_id: String,
    observation_key: String,
) -> ApiResult<WorkerSafetyObservation> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let observation_key = checked_inventory_id(&observation_key, "observation_key")?;
    load_worker_safety_observation(&organization_id, &observation_key)
}

#[query]
fn list_worker_safety_observations(
    organization_id: String,
    after_observation_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<WorkerSafetyObservationPage> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let organization_id = checked_inventory_id(&organization_id, "organization_id")?;
    let limit = resolve_page_limit(limit)?;
    let prefix = format!("workersafetyobservation:{organization_id}:");
    let start = match after_observation_key.as_deref() {
        Some(after) => RangeBound::Excluded(worker_safety_observation_storage_key(
            &organization_id,
            after,
        )),
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = WORKER_SAFETY_OBSERVATIONS.with(|observations| {
        let observations = observations.borrow();
        observations
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<WorkerSafetyObservation>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_observation_key = if has_more {
        entries.last().map(|entry| entry.observation_key.clone())
    } else {
        None
    };
    Ok(WorkerSafetyObservationPage {
        entries,
        next_after_observation_key,
        scanned,
    })
}

// Phase 8 T5 materiality assessments: bounded owner-managed record with a
// derived priority level and Draft -> Published terminal transition. Legacy
// free-text notes and GRI compliance/materiality report formulas remain
// reporting-only and are not ported.
#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum MaterialityStakeholderGroup {
    Farmers,
    Workers,
    Community,
    Funders,
    Buyers,
    Regulators,
    Other,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum MaterialityTopicCategory {
    Environmental,
    Social,
    Economic,
    Governance,
    Other,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum MaterialityPriorityLevel {
    High,
    Medium,
    Low,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum MaterialityAssessmentStatus {
    Draft,
    Published,
}
impl MaterialityAssessmentStatus {
    fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Published => "published",
        }
    }
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct MaterialityAssessmentInput {
    pub organization_id: String,
    pub assessment_key: String,
    pub location_id: String,
    pub assessment_date: String,
    pub stakeholder_group: MaterialityStakeholderGroup,
    pub material_topic: String,
    pub topic_category: MaterialityTopicCategory,
    pub importance_to_stakeholder: u8,
    pub importance_to_business: u8,
    pub current_performance: Option<u8>,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct MaterialityAssessment {
    pub organization_id: String,
    pub assessment_key: String,
    pub location_id: String,
    pub assessment_date: String,
    pub stakeholder_group: MaterialityStakeholderGroup,
    pub material_topic: String,
    pub topic_category: MaterialityTopicCategory,
    pub importance_to_stakeholder: u8,
    pub importance_to_business: u8,
    pub current_performance: Option<u8>,
    pub priority_level: MaterialityPriorityLevel,
    pub status: MaterialityAssessmentStatus,
    pub created_by: Principal,
    pub created_at_ns: u64,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct MaterialityAssessmentPage {
    pub entries: Vec<MaterialityAssessment>,
    pub next_after_assessment_key: Option<String>,
    pub scanned: u32,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct MaterialityAssessmentCreateReceipt {
    input: MaterialityAssessmentInput,
    result: MaterialityAssessment,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct MaterialityAssessmentPublishReceipt {
    request_json: String,
    result: MaterialityAssessment,
}

fn materiality_assessment_storage_key(organization_id: &str, assessment_key: &str) -> String {
    format!("materialityassessment:{organization_id}:{assessment_key}")
}

fn materiality_subject(organization_id: &str, assessment_key: &str) -> AuditSubject {
    true_cost_subject(organization_id, &format!("materiality/{assessment_key}"))
}

fn materiality_priority_level(
    importance_to_stakeholder: u8,
    importance_to_business: u8,
) -> MaterialityPriorityLevel {
    if importance_to_stakeholder >= 4 && importance_to_business >= 4 {
        MaterialityPriorityLevel::High
    } else if importance_to_stakeholder >= 3 || importance_to_business >= 3 {
        MaterialityPriorityLevel::Medium
    } else {
        MaterialityPriorityLevel::Low
    }
}

fn load_materiality_assessment(
    organization_id: &str,
    assessment_key: &str,
) -> ApiResult<MaterialityAssessment> {
    let key = materiality_assessment_storage_key(organization_id, assessment_key);
    let stored = record_map_get(&MATERIALITY_ASSESSMENTS, &key).ok_or(CoreError::NotFound)?;
    decode(&stored.0)
}

#[update]
fn create_materiality_assessment(
    input: MaterialityAssessmentInput,
    idempotency_key: String,
) -> ApiResult<MaterialityAssessment> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    let receipt_key = receipt_key("materiality_assessment_create", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: MaterialityAssessmentCreateReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let organization_id = checked_inventory_id(&input.organization_id, "organization_id")?;
    let assessment_key = checked_inventory_id(&input.assessment_key, "assessment_key")?;
    let location_id = checked_inventory_id(&input.location_id, "location_id")?;
    let assessment_date =
        checked_certificate_date(&input.assessment_date, "assessment_date", true)?.ok_or_else(
            || CoreError::InvalidInput("assessment_date must not be empty".to_owned()),
        )?;
    let material_topic = checked_inventory_text(&input.material_topic, "material_topic", 200)?;
    if !(1..=5).contains(&input.importance_to_stakeholder) {
        return Err(CoreError::InvalidInput(
            "importance_to_stakeholder must be between 1 and 5".to_owned(),
        ));
    }
    if !(1..=5).contains(&input.importance_to_business) {
        return Err(CoreError::InvalidInput(
            "importance_to_business must be between 1 and 5".to_owned(),
        ));
    }
    if let Some(performance) = input.current_performance {
        if !(1..=5).contains(&performance) {
            return Err(CoreError::InvalidInput(
                "current_performance must be between 1 and 5".to_owned(),
            ));
        }
    }
    farm_manage_access(&organization_id, caller)?;
    check_farm_location(&organization_id, &location_id, None)?;
    let key = materiality_assessment_storage_key(&organization_id, &assessment_key);
    if record_map_contains(&MATERIALITY_ASSESSMENTS, &key) {
        return Err(CoreError::AlreadyExists);
    }
    let created_at_ns = api::time();
    let priority_level = materiality_priority_level(
        input.importance_to_stakeholder,
        input.importance_to_business,
    );
    let result = MaterialityAssessment {
        organization_id: organization_id.clone(),
        assessment_key,
        location_id,
        assessment_date,
        stakeholder_group: input.stakeholder_group,
        material_topic,
        topic_category: input.topic_category,
        importance_to_stakeholder: input.importance_to_stakeholder,
        importance_to_business: input.importance_to_business,
        current_performance: input.current_performance,
        priority_level,
        status: MaterialityAssessmentStatus::Draft,
        created_by: caller,
        created_at_ns,
    };
    let receipt_bytes = encode_record(&MaterialityAssessmentCreateReceipt {
        input: input.clone(),
        result: result.clone(),
    })?;
    let record_bytes = encode_record(&result)?;
    record_map_put(
        &MATERIALITY_ASSESSMENTS,
        materiality_assessment_storage_key(&result.organization_id, &result.assessment_key),
        record_bytes,
    );
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "materiality_assessment_created",
        materiality_subject(&result.organization_id, &result.assessment_key),
        created_at_ns,
    )?;
    Ok(result)
}

#[update]
fn publish_materiality_assessment(
    organization_id: String,
    assessment_key: String,
    reason: String,
    evidence_refs: Vec<String>,
    idempotency_key: String,
) -> ApiResult<MaterialityAssessment> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    let organization_id = checked_inventory_id(&organization_id, "organization_id")?;
    let assessment_key = checked_inventory_id(&assessment_key, "assessment_key")?;
    let reason = checked_inventory_text(&reason, "reason", kokonut_true_cost::MAX_TEXT_BYTES)?;
    let evidence_refs = checked_inventory_evidence(evidence_refs)?;
    let request_json = inventory_request_json(&serde_json::json!({
        "organization_id": organization_id,
        "assessment_key": assessment_key,
        "reason": reason,
        "evidence_refs": evidence_refs
    }))?;
    let receipt_key = receipt_key("materiality_assessment_publish", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: MaterialityAssessmentPublishReceipt = decode(&bytes.0)?;
        if receipt.request_json != request_json {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    farm_manage_access(&organization_id, caller)?;
    let mut assessment = load_materiality_assessment(&organization_id, &assessment_key)?;
    if assessment.status != MaterialityAssessmentStatus::Draft {
        return Err(CoreError::InvalidInput(format!(
            "materiality assessment transition from {} to published is not allowed",
            assessment.status.as_str()
        )));
    }
    assessment.status = MaterialityAssessmentStatus::Published;
    let record_bytes = encode_record(&assessment)?;
    let receipt_bytes = encode_record(&MaterialityAssessmentPublishReceipt {
        request_json,
        result: assessment.clone(),
    })?;
    record_map_put(
        &MATERIALITY_ASSESSMENTS,
        materiality_assessment_storage_key(&organization_id, &assessment_key),
        record_bytes,
    );
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "materiality_assessment_published",
        materiality_subject(&organization_id, &assessment_key),
        api::time(),
    )?;
    Ok(assessment)
}

#[query]
fn get_materiality_assessment(
    organization_id: String,
    assessment_key: String,
) -> ApiResult<MaterialityAssessment> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let assessment_key = checked_inventory_id(&assessment_key, "assessment_key")?;
    load_materiality_assessment(&organization_id, &assessment_key)
}

#[query]
fn list_materiality_assessments(
    organization_id: String,
    after_assessment_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<MaterialityAssessmentPage> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let organization_id = checked_inventory_id(&organization_id, "organization_id")?;
    let limit = resolve_page_limit(limit)?;
    let prefix = format!("materialityassessment:{organization_id}:");
    let start = match after_assessment_key.as_deref() {
        Some(after) => {
            RangeBound::Excluded(materiality_assessment_storage_key(&organization_id, after))
        }
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = MATERIALITY_ASSESSMENTS.with(|assessments| {
        let assessments = assessments.borrow();
        assessments
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<MaterialityAssessment>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_assessment_key = if has_more {
        entries.last().map(|entry| entry.assessment_key.clone())
    } else {
        None
    };
    Ok(MaterialityAssessmentPage {
        entries,
        next_after_assessment_key,
        scanned,
    })
}

// Phase 8 T5 LCA assessments: bounded owner-managed record with strict
// adjacent Draft -> Verified -> Published status updates. Legacy per-unit and
// intensity formulas remain reporting-only and are not ported.
const MAX_LCA_SCALED_VALUE: u64 = 999_999_999_999;

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum LcaLifecycleStage {
    InputProduction,
    Cultivation,
    Harvest,
    Processing,
    Transport,
    Packaging,
    Disposal,
    Other,
}

#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum LcaAssessmentStatus {
    Draft,
    Verified,
    Published,
}
impl LcaAssessmentStatus {
    fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Verified => "verified",
            Self::Published => "published",
        }
    }

    fn next_status(self) -> Option<Self> {
        match self {
            Self::Draft => Some(Self::Verified),
            Self::Verified => Some(Self::Published),
            Self::Published => None,
        }
    }
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct LcaAssessmentInput {
    pub organization_id: String,
    pub assessment_key: String,
    pub location_id: String,
    pub crop_cycle_id: Option<String>,
    pub assessment_date: String,
    pub lifecycle_stage: LcaLifecycleStage,
    pub input_type: String,
    pub unit: String,
    pub quantity_scaled: u64,
    pub carbon_footprint_kg_co2e_scaled: Option<u64>,
    pub water_footprint_liters_scaled: Option<u64>,
    pub energy_footprint_kwh_scaled: Option<u64>,
    pub waste_generated_kg_scaled: Option<u64>,
    pub source_record_ids: Vec<String>,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct LcaAssessment {
    pub organization_id: String,
    pub assessment_key: String,
    pub location_id: String,
    pub crop_cycle_id: Option<String>,
    pub assessment_date: String,
    pub lifecycle_stage: LcaLifecycleStage,
    pub input_type: String,
    pub unit: String,
    pub quantity_scaled: u64,
    pub carbon_footprint_kg_co2e_scaled: Option<u64>,
    pub water_footprint_liters_scaled: Option<u64>,
    pub energy_footprint_kwh_scaled: Option<u64>,
    pub waste_generated_kg_scaled: Option<u64>,
    pub source_record_ids: Vec<String>,
    pub status: LcaAssessmentStatus,
    pub created_by: Principal,
    pub created_at_ns: u64,
}

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct LcaAssessmentPage {
    pub entries: Vec<LcaAssessment>,
    pub next_after_assessment_key: Option<String>,
    pub scanned: u32,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct LcaAssessmentCreateReceipt {
    input: LcaAssessmentInput,
    result: LcaAssessment,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct LcaAssessmentStatusUpdateReceipt {
    request_json: String,
    result: LcaAssessment,
}

fn lca_assessment_storage_key(organization_id: &str, assessment_key: &str) -> String {
    format!("lcaassessment:{organization_id}:{assessment_key}")
}

fn lca_subject(organization_id: &str, assessment_key: &str) -> AuditSubject {
    true_cost_subject(organization_id, &format!("lca/{assessment_key}"))
}

fn validate_lca_scaled(value: u64, field: &str) -> ApiResult<u64> {
    if value > MAX_LCA_SCALED_VALUE {
        return Err(CoreError::InvalidInput(format!(
            "{field} must be between 0 and {MAX_LCA_SCALED_VALUE}"
        )));
    }
    Ok(value)
}

fn validate_lca_optional_scaled(value: Option<u64>, field: &str) -> ApiResult<Option<u64>> {
    value
        .map(|scaled| validate_lca_scaled(scaled, field))
        .transpose()
}

fn checked_lca_source_refs(references: Vec<String>) -> ApiResult<Vec<String>> {
    if references.len() > kokonut_farm::MAX_EVIDENCE_REFS {
        return Err(CoreError::InvalidInput(
            "too many source_record_ids".to_owned(),
        ));
    }
    references
        .into_iter()
        .map(|value| checked_inventory_id(&value, "source_record_id"))
        .collect()
}

fn load_lca_assessment(organization_id: &str, assessment_key: &str) -> ApiResult<LcaAssessment> {
    let key = lca_assessment_storage_key(organization_id, assessment_key);
    let stored = record_map_get(&LCA_ASSESSMENTS, &key).ok_or(CoreError::NotFound)?;
    decode(&stored.0)
}

#[update]
fn create_lca_assessment(
    input: LcaAssessmentInput,
    idempotency_key: String,
) -> ApiResult<LcaAssessment> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    let receipt_key = receipt_key("lca_assessment_create", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: LcaAssessmentCreateReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let organization_id = checked_inventory_id(&input.organization_id, "organization_id")?;
    let assessment_key = checked_inventory_id(&input.assessment_key, "assessment_key")?;
    let location_id = checked_inventory_id(&input.location_id, "location_id")?;
    let crop_cycle_id = checked_inventory_optional(input.crop_cycle_id.clone(), "crop_cycle_id")?;
    let assessment_date =
        checked_certificate_date(&input.assessment_date, "assessment_date", true)?.ok_or_else(
            || CoreError::InvalidInput("assessment_date must not be empty".to_owned()),
        )?;
    let input_type = checked_inventory_text(&input.input_type, "input_type", 200)?;
    let unit = checked_inventory_text(&input.unit, "unit", 50)?;
    let quantity_scaled = validate_lca_scaled(input.quantity_scaled, "quantity_scaled")?;
    let carbon_footprint_kg_co2e_scaled = validate_lca_optional_scaled(
        input.carbon_footprint_kg_co2e_scaled,
        "carbon_footprint_kg_co2e_scaled",
    )?;
    let water_footprint_liters_scaled = validate_lca_optional_scaled(
        input.water_footprint_liters_scaled,
        "water_footprint_liters_scaled",
    )?;
    let energy_footprint_kwh_scaled = validate_lca_optional_scaled(
        input.energy_footprint_kwh_scaled,
        "energy_footprint_kwh_scaled",
    )?;
    let waste_generated_kg_scaled =
        validate_lca_optional_scaled(input.waste_generated_kg_scaled, "waste_generated_kg_scaled")?;
    let source_record_ids = checked_lca_source_refs(input.source_record_ids.clone())?;
    farm_manage_access(&organization_id, caller)?;
    check_farm_location(&organization_id, &location_id, None)?;
    let key = lca_assessment_storage_key(&organization_id, &assessment_key);
    if record_map_contains(&LCA_ASSESSMENTS, &key) {
        return Err(CoreError::AlreadyExists);
    }
    let created_at_ns = api::time();
    let result = LcaAssessment {
        organization_id: organization_id.clone(),
        assessment_key,
        location_id,
        crop_cycle_id,
        assessment_date,
        lifecycle_stage: input.lifecycle_stage,
        input_type,
        unit,
        quantity_scaled,
        carbon_footprint_kg_co2e_scaled,
        water_footprint_liters_scaled,
        energy_footprint_kwh_scaled,
        waste_generated_kg_scaled,
        source_record_ids,
        status: LcaAssessmentStatus::Draft,
        created_by: caller,
        created_at_ns,
    };
    let receipt_bytes = encode_record(&LcaAssessmentCreateReceipt {
        input: input.clone(),
        result: result.clone(),
    })?;
    let record_bytes = encode_record(&result)?;
    record_map_put(
        &LCA_ASSESSMENTS,
        lca_assessment_storage_key(&result.organization_id, &result.assessment_key),
        record_bytes,
    );
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "lca_assessment_created",
        lca_subject(&result.organization_id, &result.assessment_key),
        created_at_ns,
    )?;
    Ok(result)
}

#[update]
fn update_lca_assessment_status(
    organization_id: String,
    assessment_key: String,
    new_status: LcaAssessmentStatus,
    reason: String,
    evidence_refs: Vec<String>,
    idempotency_key: String,
) -> ApiResult<LcaAssessment> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    let organization_id = checked_inventory_id(&organization_id, "organization_id")?;
    let assessment_key = checked_inventory_id(&assessment_key, "assessment_key")?;
    let reason = checked_inventory_text(&reason, "reason", kokonut_true_cost::MAX_TEXT_BYTES)?;
    let evidence_refs = checked_inventory_evidence(evidence_refs)?;
    let request_json = inventory_request_json(&serde_json::json!({
        "organization_id": organization_id,
        "assessment_key": assessment_key,
        "new_status": new_status.as_str(),
        "reason": reason,
        "evidence_refs": evidence_refs
    }))?;
    let receipt_key = receipt_key("lca_assessment_status_update", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: LcaAssessmentStatusUpdateReceipt = decode(&bytes.0)?;
        if receipt.request_json != request_json {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    farm_manage_access(&organization_id, caller)?;
    let mut assessment = load_lca_assessment(&organization_id, &assessment_key)?;
    if assessment.status.next_status() != Some(new_status) {
        return Err(CoreError::InvalidInput(format!(
            "lca assessment transition from {} to {} is not allowed",
            assessment.status.as_str(),
            new_status.as_str()
        )));
    }
    assessment.status = new_status;
    let record_bytes = encode_record(&assessment)?;
    let receipt_bytes = encode_record(&LcaAssessmentStatusUpdateReceipt {
        request_json,
        result: assessment.clone(),
    })?;
    record_map_put(
        &LCA_ASSESSMENTS,
        lca_assessment_storage_key(&organization_id, &assessment_key),
        record_bytes,
    );
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "lca_assessment_status_updated",
        lca_subject(&organization_id, &assessment_key),
        api::time(),
    )?;
    Ok(assessment)
}

#[query]
fn get_lca_assessment(organization_id: String, assessment_key: String) -> ApiResult<LcaAssessment> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let assessment_key = checked_inventory_id(&assessment_key, "assessment_key")?;
    load_lca_assessment(&organization_id, &assessment_key)
}

#[query]
fn list_lca_assessments(
    organization_id: String,
    after_assessment_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<LcaAssessmentPage> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let organization_id = checked_inventory_id(&organization_id, "organization_id")?;
    let limit = resolve_page_limit(limit)?;
    let prefix = format!("lcaassessment:{organization_id}:");
    let start = match after_assessment_key.as_deref() {
        Some(after) => RangeBound::Excluded(lca_assessment_storage_key(&organization_id, after)),
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = LCA_ASSESSMENTS.with(|assessments| {
        let assessments = assessments.borrow();
        assessments
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<LcaAssessment>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_assessment_key = if has_more {
        entries.last().map(|entry| entry.assessment_key.clone())
    } else {
        None
    };
    Ok(LcaAssessmentPage {
        entries,
        next_after_assessment_key,
        scanned,
    })
}

// Phase 8 OD-09 procurement: bounded owner-managed supplier profiles and
// append-only supplier quality assessments. Supplier comparison, procurement
// efficiency and bulk-savings formulas remain reporting-only and are not ported.
#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum SupplierStatus {
    Active,
    Inactive,
    Suspended,
    Blacklisted,
}
const MAX_SUPPLIER_CATEGORIES: usize = 32;
const MAX_SUPPLIER_CATEGORY_BYTES: usize = 120;
const MAX_SUPPLIER_BASIS_POINTS: u32 = 10_000;
const DEFAULT_SUPPLIER_BASIS_POINTS: u32 = 5_000;
const DEFAULT_SUPPLIER_LEAD_TIME_DAYS: u32 = 7;

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SupplierProfileInput {
    pub organization_id: String,
    pub supplier_key: String,
    pub name: String,
    pub supplier_type: Option<String>,
    pub product_categories: Vec<String>,
    pub quality_rating: Option<u32>,
    pub reliability_score: Option<u32>,
    pub delivery_lead_time_days: Option<u32>,
    pub payment_terms: Option<String>,
    pub status: Option<SupplierStatus>,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SupplierProfile {
    pub organization_id: String,
    pub supplier_key: String,
    pub name: String,
    pub supplier_type: Option<String>,
    pub product_categories: Vec<String>,
    pub quality_rating: u32,
    pub reliability_score: u32,
    pub delivery_lead_time_days: u32,
    pub payment_terms: Option<String>,
    pub status: SupplierStatus,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SupplierProfilePage {
    pub entries: Vec<SupplierProfile>,
    pub next_after_supplier_key: Option<String>,
    pub scanned: u32,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SupplierQualityAssessmentInput {
    pub organization_id: String,
    pub assessment_key: String,
    pub supplier_key: String,
    pub assessment_date: String,
    pub delivery_timeliness_score: Option<u32>,
    pub product_quality_score: Option<u32>,
    pub pricing_fairness_score: Option<u32>,
    pub communication_score: Option<u32>,
    pub overall_score: Option<u32>,
    pub notes: Option<String>,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SupplierQualityAssessment {
    pub organization_id: String,
    pub assessment_key: String,
    pub supplier_key: String,
    pub assessment_date: String,
    pub delivery_timeliness_score: Option<u32>,
    pub product_quality_score: Option<u32>,
    pub pricing_fairness_score: Option<u32>,
    pub communication_score: Option<u32>,
    pub overall_score: Option<u32>,
    pub notes: Option<String>,
    pub actor: Principal,
    pub created_at_ns: u64,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SupplierQualityAssessmentPage {
    pub entries: Vec<SupplierQualityAssessment>,
    pub next_after_assessment_key: Option<String>,
    pub scanned: u32,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct SupplierProfileCreateReceipt {
    input: SupplierProfileInput,
    result: SupplierProfile,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct SupplierQualityAssessmentCreateReceipt {
    input: SupplierQualityAssessmentInput,
    result: SupplierQualityAssessment,
}
fn supplier_profile_storage_key(organization_id: &str, supplier_key: &str) -> String {
    format!("supplierprofile:{organization_id}:{supplier_key}")
}
fn supplier_assessment_storage_key(organization_id: &str, assessment_key: &str) -> String {
    format!("supplierassessment:{organization_id}:{assessment_key}")
}
fn supplier_assessment_by_supplier_storage_key(
    organization_id: &str,
    supplier_key: &str,
    assessment_key: &str,
) -> String {
    format!("supplierassessmentbysupplier:{organization_id}:{supplier_key}:{assessment_key}")
}
fn supplier_subject(organization_id: &str, supplier_key: &str) -> AuditSubject {
    AuditSubject::farm_activity(format!(
        "{organization_id}/procurement/supplier/{supplier_key}"
    ))
}
fn supplier_assessment_subject(organization_id: &str, assessment_key: &str) -> AuditSubject {
    AuditSubject::farm_activity(format!(
        "{organization_id}/procurement/supplier_assessment/{assessment_key}"
    ))
}
fn checked_supplier_basis_points(value: u32, field: &str) -> ApiResult<u32> {
    if value > MAX_SUPPLIER_BASIS_POINTS {
        return Err(CoreError::InvalidInput(format!(
            "{field} must be between 0 and {MAX_SUPPLIER_BASIS_POINTS} basis points"
        )));
    }
    Ok(value)
}
fn checked_optional_supplier_basis_points(
    value: Option<u32>,
    field: &str,
) -> ApiResult<Option<u32>> {
    match value {
        Some(value) => Ok(Some(checked_supplier_basis_points(value, field)?)),
        None => Ok(None),
    }
}
fn checked_supplier_categories(values: Vec<String>) -> ApiResult<Vec<String>> {
    if values.len() > MAX_SUPPLIER_CATEGORIES {
        return Err(CoreError::InvalidInput(format!(
            "product_categories supports at most {MAX_SUPPLIER_CATEGORIES} entries"
        )));
    }
    values
        .into_iter()
        .map(|value| {
            checked_inventory_text(&value, "product_categories", MAX_SUPPLIER_CATEGORY_BYTES)
        })
        .collect()
}
fn load_supplier_profile(organization_id: &str, supplier_key: &str) -> ApiResult<SupplierProfile> {
    let key = supplier_profile_storage_key(organization_id, supplier_key);
    let stored = record_map_get(&SUPPLIER_PROFILES, &key).ok_or(CoreError::NotFound)?;
    decode(&stored.0)
}

#[update]
fn create_supplier_profile(
    input: SupplierProfileInput,
    idempotency_key: String,
) -> ApiResult<SupplierProfile> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    let receipt_key = receipt_key("supplier_profile_create", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: SupplierProfileCreateReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let organization_id = checked_inventory_id(&input.organization_id, "organization_id")?;
    let supplier_key = checked_inventory_id(&input.supplier_key, "supplier_key")?;
    let name = checked_inventory_text(&input.name, "name", 255)?;
    let supplier_type =
        checked_inventory_optional_text(input.supplier_type.clone(), "supplier_type", 100)?;
    let payment_terms =
        checked_inventory_optional_text(input.payment_terms.clone(), "payment_terms", 100)?;
    let product_categories = checked_supplier_categories(input.product_categories.clone())?;
    let quality_rating = match input.quality_rating {
        Some(value) => checked_supplier_basis_points(value, "quality_rating")?,
        None => DEFAULT_SUPPLIER_BASIS_POINTS,
    };
    let reliability_score = match input.reliability_score {
        Some(value) => checked_supplier_basis_points(value, "reliability_score")?,
        None => DEFAULT_SUPPLIER_BASIS_POINTS,
    };
    let delivery_lead_time_days = input
        .delivery_lead_time_days
        .unwrap_or(DEFAULT_SUPPLIER_LEAD_TIME_DAYS);
    let status = input.status.unwrap_or(SupplierStatus::Active);
    farm_manage_access(&organization_id, caller)?;
    let key = supplier_profile_storage_key(&organization_id, &supplier_key);
    if record_map_contains(&SUPPLIER_PROFILES, &key) {
        return Err(CoreError::AlreadyExists);
    }
    let result = SupplierProfile {
        organization_id: organization_id.clone(),
        supplier_key,
        name,
        supplier_type,
        product_categories,
        quality_rating,
        reliability_score,
        delivery_lead_time_days,
        payment_terms,
        status,
    };
    let receipt_bytes = encode_record(&SupplierProfileCreateReceipt {
        input: input.clone(),
        result: result.clone(),
    })?;
    let record_bytes = encode_record(&result)?;
    record_map_put(&SUPPLIER_PROFILES, key, record_bytes);
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "supplier_profile_created",
        supplier_subject(&organization_id, &result.supplier_key),
        api::time(),
    )?;
    Ok(result)
}

#[query]
fn get_supplier_profile(
    organization_id: String,
    supplier_key: String,
) -> ApiResult<SupplierProfile> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let supplier_key = checked_inventory_id(&supplier_key, "supplier_key")?;
    load_supplier_profile(&organization_id, &supplier_key)
}

#[query]
fn list_supplier_profiles(
    organization_id: String,
    after_supplier_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<SupplierProfilePage> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let organization_id = checked_inventory_id(&organization_id, "organization_id")?;
    let limit = resolve_page_limit(limit)?;
    let prefix = format!("supplierprofile:{organization_id}:");
    let start = match after_supplier_key.as_deref() {
        Some(after) => RangeBound::Excluded(supplier_profile_storage_key(&organization_id, after)),
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = SUPPLIER_PROFILES.with(|profiles| {
        let profiles = profiles.borrow();
        profiles
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<SupplierProfile>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_supplier_key = if has_more {
        entries.last().map(|entry| entry.supplier_key.clone())
    } else {
        None
    };
    Ok(SupplierProfilePage {
        entries,
        next_after_supplier_key,
        scanned,
    })
}

#[update]
fn create_supplier_quality_assessment(
    input: SupplierQualityAssessmentInput,
    idempotency_key: String,
) -> ApiResult<SupplierQualityAssessment> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    let receipt_key = receipt_key(
        "supplier_quality_assessment_create",
        caller,
        &idempotency_key,
    );
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: SupplierQualityAssessmentCreateReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let organization_id = checked_inventory_id(&input.organization_id, "organization_id")?;
    let assessment_key = checked_inventory_id(&input.assessment_key, "assessment_key")?;
    let supplier_key = checked_inventory_id(&input.supplier_key, "supplier_key")?;
    let assessment_date =
        checked_certificate_date(&input.assessment_date, "assessment_date", true)?.ok_or_else(
            || CoreError::InvalidInput("assessment_date must not be empty".to_owned()),
        )?;
    let delivery_timeliness_score = checked_optional_supplier_basis_points(
        input.delivery_timeliness_score,
        "delivery_timeliness_score",
    )?;
    let product_quality_score = checked_optional_supplier_basis_points(
        input.product_quality_score,
        "product_quality_score",
    )?;
    let pricing_fairness_score = checked_optional_supplier_basis_points(
        input.pricing_fairness_score,
        "pricing_fairness_score",
    )?;
    let communication_score =
        checked_optional_supplier_basis_points(input.communication_score, "communication_score")?;
    let overall_score =
        checked_optional_supplier_basis_points(input.overall_score, "overall_score")?;
    let notes = checked_inventory_optional_text(
        input.notes.clone(),
        "notes",
        kokonut_farm::MAX_TEXT_BYTES,
    )?;
    farm_manage_access(&organization_id, caller)?;
    if !record_map_contains(
        &SUPPLIER_PROFILES,
        &supplier_profile_storage_key(&organization_id, &supplier_key),
    ) {
        return Err(CoreError::NotFound);
    }
    let assessment_storage_key = supplier_assessment_storage_key(&organization_id, &assessment_key);
    if record_map_contains(&SUPPLIER_QUALITY_ASSESSMENTS, &assessment_storage_key) {
        return Err(CoreError::AlreadyExists);
    }
    let created_at_ns = api::time();
    let result = SupplierQualityAssessment {
        organization_id: organization_id.clone(),
        assessment_key,
        supplier_key,
        assessment_date,
        delivery_timeliness_score,
        product_quality_score,
        pricing_fairness_score,
        communication_score,
        overall_score,
        notes,
        actor: caller,
        created_at_ns,
    };
    let receipt_bytes = encode_record(&SupplierQualityAssessmentCreateReceipt {
        input: input.clone(),
        result: result.clone(),
    })?;
    let record_bytes = encode_record(&result)?;
    record_map_put(
        &SUPPLIER_QUALITY_ASSESSMENTS,
        assessment_storage_key,
        record_bytes.clone(),
    );
    record_map_put(
        &SUPPLIER_ASSESSMENT_BY_SUPPLIER,
        supplier_assessment_by_supplier_storage_key(
            &organization_id,
            &result.supplier_key,
            &result.assessment_key,
        ),
        record_bytes,
    );
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "supplier_quality_assessment_created",
        supplier_assessment_subject(&organization_id, &result.assessment_key),
        created_at_ns,
    )?;
    Ok(result)
}

#[query]
fn get_supplier_quality_assessment(
    organization_id: String,
    assessment_key: String,
) -> ApiResult<SupplierQualityAssessment> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let assessment_key = checked_inventory_id(&assessment_key, "assessment_key")?;
    let key = supplier_assessment_storage_key(&organization_id, &assessment_key);
    let stored = record_map_get(&SUPPLIER_QUALITY_ASSESSMENTS, &key).ok_or(CoreError::NotFound)?;
    decode(&stored.0)
}

#[query]
fn list_supplier_quality_assessments(
    organization_id: String,
    supplier_key: Option<String>,
    after_assessment_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<SupplierQualityAssessmentPage> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let organization_id = checked_inventory_id(&organization_id, "organization_id")?;
    let supplier_key = checked_inventory_optional(supplier_key, "supplier_key")?;
    let limit = resolve_page_limit(limit)?;
    let (prefix, start, by_supplier) = match supplier_key.as_deref() {
        Some(supplier_key) => {
            let prefix = format!("supplierassessmentbysupplier:{organization_id}:{supplier_key}:");
            let start = match after_assessment_key.as_deref() {
                Some(after) => RangeBound::Excluded(supplier_assessment_by_supplier_storage_key(
                    &organization_id,
                    supplier_key,
                    after,
                )),
                None => RangeBound::Included(prefix.clone()),
            };
            (prefix, start, true)
        }
        None => {
            let prefix = format!("supplierassessment:{organization_id}:");
            let start = match after_assessment_key.as_deref() {
                Some(after) => {
                    RangeBound::Excluded(supplier_assessment_storage_key(&organization_id, after))
                }
                None => RangeBound::Included(prefix.clone()),
            };
            (prefix, start, false)
        }
    };
    let batch: Vec<StableBytes> = if by_supplier {
        SUPPLIER_ASSESSMENT_BY_SUPPLIER.with(|assessments| {
            let assessments = assessments.borrow();
            assessments
                .range((start, RangeBound::Unbounded))
                .take_while(|entry| entry.key().starts_with(&prefix))
                .take(limit + 1)
                .map(|entry| entry.value().clone())
                .collect()
        })
    } else {
        SUPPLIER_QUALITY_ASSESSMENTS.with(|assessments| {
            let assessments = assessments.borrow();
            assessments
                .range((start, RangeBound::Unbounded))
                .take_while(|entry| entry.key().starts_with(&prefix))
                .take(limit + 1)
                .map(|entry| entry.value().clone())
                .collect()
        })
    };
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<SupplierQualityAssessment>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_assessment_key = if has_more {
        entries.last().map(|entry| entry.assessment_key.clone())
    } else {
        None
    };
    Ok(SupplierQualityAssessmentPage {
        entries,
        next_after_assessment_key,
        scanned,
    })
}

// Phase 8 OD-09 solution lifecycle: canonical solution identity plus
// append-only discovered lifecycle events. Transition graph, links, gates,
// evaluations and downstream operations remain deferred/reporting-only.
#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum SolutionType {
    Practice,
    Policy,
    Technology,
    Service,
    Governance,
    BusinessModel,
    EcologicalIntervention,
    DataProduct,
    Other,
}
#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum SolutionReversibility {
    High,
    Medium,
    Low,
    Unknown,
}
#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum SolutionRiskClass {
    Low,
    Medium,
    High,
    Critical,
}
#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum SolutionStage {
    Discovered,
}
#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum SolutionStatus {
    Active,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SolutionInput {
    pub organization_id: String,
    pub solution_key: String,
    pub canonical_key: String,
    pub name: String,
    pub solution_type: SolutionType,
    pub problem_statement: String,
    pub theory_of_change: Option<String>,
    pub baseline_alternative: Option<String>,
    pub reversibility: Option<SolutionReversibility>,
    pub risk_class: Option<SolutionRiskClass>,
    pub supersedes_solution_key: Option<String>,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Solution {
    pub organization_id: String,
    pub solution_key: String,
    pub canonical_key: String,
    pub name: String,
    pub solution_type: SolutionType,
    pub problem_statement: String,
    pub theory_of_change: Option<String>,
    pub baseline_alternative: Option<String>,
    pub current_stage: SolutionStage,
    pub reversibility: SolutionReversibility,
    pub risk_class: SolutionRiskClass,
    pub status: SolutionStatus,
    pub supersedes_solution_key: Option<String>,
    pub created_by: Principal,
    pub owner: Principal,
    pub created_at_ns: u64,
    pub updated_at_ns: u64,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SolutionPage {
    pub entries: Vec<Solution>,
    pub next_after_solution_key: Option<String>,
    pub scanned: u32,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SolutionLifecycleEventInput {
    pub organization_id: String,
    pub event_key: String,
    pub solution_key: String,
    pub to_stage: SolutionStage,
    pub rationale: String,
    pub evidence_refs: Vec<String>,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SolutionLifecycleEvent {
    pub organization_id: String,
    pub event_key: String,
    pub solution_key: String,
    pub to_stage: SolutionStage,
    pub rationale: String,
    pub evidence_refs: Vec<String>,
    pub actor: Principal,
    pub created_at_ns: u64,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SolutionLifecycleEventPage {
    pub entries: Vec<SolutionLifecycleEvent>,
    pub next_after_event_key: Option<String>,
    pub scanned: u32,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct SolutionCreateReceipt {
    input: SolutionInput,
    result: Solution,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct SolutionLifecycleEventCreateReceipt {
    input: SolutionLifecycleEventInput,
    result: SolutionLifecycleEvent,
}
fn solution_storage_key(organization_id: &str, solution_key: &str) -> String {
    format!("solution:{organization_id}:{solution_key}")
}
fn solution_canonical_storage_key(organization_id: &str, canonical_key: &str) -> String {
    format!("solutioncanonical:{organization_id}:{canonical_key}")
}
fn solution_event_storage_key(organization_id: &str, event_key: &str) -> String {
    format!("solutionevent:{organization_id}:{event_key}")
}
fn solution_event_by_solution_storage_key(
    organization_id: &str,
    solution_key: &str,
    event_key: &str,
) -> String {
    format!("solutioneventbysolution:{organization_id}:{solution_key}:{event_key}")
}
fn solution_subject(organization_id: &str, solution_key: &str) -> AuditSubject {
    AuditSubject::farm_activity(format!("{organization_id}/solution/{solution_key}"))
}
fn solution_event_subject(organization_id: &str, event_key: &str) -> AuditSubject {
    AuditSubject::farm_activity(format!("{organization_id}/solution_event/{event_key}"))
}
fn load_solution(organization_id: &str, solution_key: &str) -> ApiResult<Solution> {
    let key = solution_storage_key(organization_id, solution_key);
    let stored = record_map_get(&SOLUTIONS, &key).ok_or(CoreError::NotFound)?;
    decode(&stored.0)
}

#[update]
fn create_solution(input: SolutionInput, idempotency_key: String) -> ApiResult<Solution> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    let receipt_key = receipt_key("solution_create", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: SolutionCreateReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let organization_id = checked_inventory_id(&input.organization_id, "organization_id")?;
    let solution_key = checked_inventory_id(&input.solution_key, "solution_key")?;
    let canonical_key = checked_inventory_text(&input.canonical_key, "canonical_key", 160)?;
    let name = checked_inventory_text(&input.name, "name", 255)?;
    let problem_statement = checked_inventory_text(
        &input.problem_statement,
        "problem_statement",
        kokonut_farm::MAX_TEXT_BYTES,
    )?;
    let theory_of_change = checked_inventory_optional_text(
        input.theory_of_change.clone(),
        "theory_of_change",
        kokonut_farm::MAX_TEXT_BYTES,
    )?;
    let baseline_alternative = checked_inventory_optional_text(
        input.baseline_alternative.clone(),
        "baseline_alternative",
        kokonut_farm::MAX_TEXT_BYTES,
    )?;
    let reversibility = input.reversibility.unwrap_or(SolutionReversibility::Medium);
    let risk_class = input.risk_class.unwrap_or(SolutionRiskClass::Medium);
    let supersedes_solution_key = checked_inventory_optional(
        input.supersedes_solution_key.clone(),
        "supersedes_solution_key",
    )?;
    farm_manage_access(&organization_id, caller)?;
    let solution_key_storage = solution_storage_key(&organization_id, &solution_key);
    if record_map_contains(&SOLUTIONS, &solution_key_storage) {
        return Err(CoreError::AlreadyExists);
    }
    let canonical_storage = solution_canonical_storage_key(&organization_id, &canonical_key);
    if record_map_contains(&SOLUTION_CANONICAL_KEYS, &canonical_storage) {
        return Err(CoreError::AlreadyExists);
    }
    if let Some(supersedes_key) = supersedes_solution_key.as_deref() {
        if !record_map_contains(
            &SOLUTIONS,
            &solution_storage_key(&organization_id, supersedes_key),
        ) {
            return Err(CoreError::NotFound);
        }
    }
    let now = api::time();
    let result = Solution {
        organization_id: organization_id.clone(),
        solution_key,
        canonical_key,
        name,
        solution_type: input.solution_type,
        problem_statement,
        theory_of_change,
        baseline_alternative,
        current_stage: SolutionStage::Discovered,
        reversibility,
        risk_class,
        status: SolutionStatus::Active,
        supersedes_solution_key,
        created_by: caller,
        owner: caller,
        created_at_ns: now,
        updated_at_ns: now,
    };
    let receipt_bytes = encode_record(&SolutionCreateReceipt {
        input: input.clone(),
        result: result.clone(),
    })?;
    let record_bytes = encode_record(&result)?;
    let canonical_bytes = encode_record(&result.solution_key)?;
    record_map_put(
        &SOLUTIONS,
        solution_storage_key(&organization_id, &result.solution_key),
        record_bytes,
    );
    record_map_put(&SOLUTION_CANONICAL_KEYS, canonical_storage, canonical_bytes);
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "solution_created",
        solution_subject(&organization_id, &result.solution_key),
        now,
    )?;
    Ok(result)
}

#[query]
fn get_solution(organization_id: String, solution_key: String) -> ApiResult<Solution> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let solution_key = checked_inventory_id(&solution_key, "solution_key")?;
    load_solution(&organization_id, &solution_key)
}

#[query]
fn list_solutions(
    organization_id: String,
    after_solution_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<SolutionPage> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let organization_id = checked_inventory_id(&organization_id, "organization_id")?;
    let limit = resolve_page_limit(limit)?;
    let prefix = format!("solution:{organization_id}:");
    let start = match after_solution_key.as_deref() {
        Some(after) => RangeBound::Excluded(solution_storage_key(&organization_id, after)),
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = SOLUTIONS.with(|solutions| {
        let solutions = solutions.borrow();
        solutions
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<Solution>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_solution_key = if has_more {
        entries.last().map(|entry| entry.solution_key.clone())
    } else {
        None
    };
    Ok(SolutionPage {
        entries,
        next_after_solution_key,
        scanned,
    })
}

#[update]
fn record_solution_lifecycle_event(
    input: SolutionLifecycleEventInput,
    idempotency_key: String,
) -> ApiResult<SolutionLifecycleEvent> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    let receipt_key = receipt_key("solution_lifecycle_event_create", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: SolutionLifecycleEventCreateReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let organization_id = checked_inventory_id(&input.organization_id, "organization_id")?;
    let event_key = checked_inventory_id(&input.event_key, "event_key")?;
    let solution_key = checked_inventory_id(&input.solution_key, "solution_key")?;
    let rationale =
        checked_inventory_text(&input.rationale, "rationale", kokonut_farm::MAX_TEXT_BYTES)?;
    let evidence_refs = checked_inventory_evidence(input.evidence_refs.clone())?;
    farm_manage_access(&organization_id, caller)?;
    if !record_map_contains(
        &SOLUTIONS,
        &solution_storage_key(&organization_id, &solution_key),
    ) {
        return Err(CoreError::NotFound);
    }
    let event_storage = solution_event_storage_key(&organization_id, &event_key);
    if record_map_contains(&SOLUTION_LIFECYCLE_EVENTS, &event_storage) {
        return Err(CoreError::AlreadyExists);
    }
    let created_at_ns = api::time();
    let result = SolutionLifecycleEvent {
        organization_id: organization_id.clone(),
        event_key,
        solution_key,
        to_stage: input.to_stage,
        rationale,
        evidence_refs,
        actor: caller,
        created_at_ns,
    };
    let receipt_bytes = encode_record(&SolutionLifecycleEventCreateReceipt {
        input: input.clone(),
        result: result.clone(),
    })?;
    let record_bytes = encode_record(&result)?;
    record_map_put(
        &SOLUTION_LIFECYCLE_EVENTS,
        event_storage,
        record_bytes.clone(),
    );
    record_map_put(
        &SOLUTION_EVENTS_BY_SOLUTION,
        solution_event_by_solution_storage_key(
            &organization_id,
            &result.solution_key,
            &result.event_key,
        ),
        record_bytes,
    );
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "solution_lifecycle_event_recorded",
        solution_event_subject(&organization_id, &result.event_key),
        created_at_ns,
    )?;
    Ok(result)
}

#[query]
fn list_solution_lifecycle_events(
    organization_id: String,
    solution_key: Option<String>,
    after_event_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<SolutionLifecycleEventPage> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let organization_id = checked_inventory_id(&organization_id, "organization_id")?;
    let solution_key = checked_inventory_optional(solution_key, "solution_key")?;
    let limit = resolve_page_limit(limit)?;
    let (prefix, start, by_solution) = match solution_key.as_deref() {
        Some(solution_key) => {
            let prefix = format!("solutioneventbysolution:{organization_id}:{solution_key}:");
            let start = match after_event_key.as_deref() {
                Some(after) => RangeBound::Excluded(solution_event_by_solution_storage_key(
                    &organization_id,
                    solution_key,
                    after,
                )),
                None => RangeBound::Included(prefix.clone()),
            };
            (prefix, start, true)
        }
        None => {
            let prefix = format!("solutionevent:{organization_id}:");
            let start = match after_event_key.as_deref() {
                Some(after) => {
                    RangeBound::Excluded(solution_event_storage_key(&organization_id, after))
                }
                None => RangeBound::Included(prefix.clone()),
            };
            (prefix, start, false)
        }
    };
    let batch: Vec<StableBytes> = if by_solution {
        SOLUTION_EVENTS_BY_SOLUTION.with(|events| {
            let events = events.borrow();
            events
                .range((start, RangeBound::Unbounded))
                .take_while(|entry| entry.key().starts_with(&prefix))
                .take(limit + 1)
                .map(|entry| entry.value().clone())
                .collect()
        })
    } else {
        SOLUTION_LIFECYCLE_EVENTS.with(|events| {
            let events = events.borrow();
            events
                .range((start, RangeBound::Unbounded))
                .take_while(|entry| entry.key().starts_with(&prefix))
                .take(limit + 1)
                .map(|entry| entry.value().clone())
                .collect()
        })
    };
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<SolutionLifecycleEvent>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_event_key = if has_more {
        entries.last().map(|entry| entry.event_key.clone())
    } else {
        None
    };
    Ok(SolutionLifecycleEventPage {
        entries,
        next_after_event_key,
        scanned,
    })
}

// Phase 8 OD-03 bio-factory source records (phase 1: recipe, batch,
// input provenance). Minimal immutable records; lifecycle/metric formulas are
// separate confirmed scope slices.
#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum BioOriginRegion {
    Caribbean,
    CentralAmerica,
    SouthAmerica,
    LatinAmericaGeneral,
    Mexico,
    Other,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BioRecipeInput {
    pub organization_id: String,
    pub recipe_key: String,
    pub location_id: Option<String>,
    pub evidence_refs: Vec<String>,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BioRecipe {
    pub organization_id: String,
    pub recipe_key: String,
    pub location_id: Option<String>,
    pub evidence_refs: Vec<String>,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BioRecipePage {
    pub entries: Vec<BioRecipe>,
    pub next_after_recipe_key: Option<String>,
    pub scanned: u32,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BioFactoryBatchInput {
    pub organization_id: String,
    pub batch_key: String,
    pub location_id: Option<String>,
    pub input_kg_hundredths: u64,
    pub output_kg_hundredths: u64,
    pub recipe_key: Option<String>,
    pub evidence_refs: Vec<String>,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BioFactoryBatch {
    pub organization_id: String,
    pub batch_key: String,
    pub location_id: Option<String>,
    pub input_kg_hundredths: u64,
    pub output_kg_hundredths: u64,
    pub recipe_key: Option<String>,
    pub evidence_refs: Vec<String>,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BioFactoryBatchPage {
    pub entries: Vec<BioFactoryBatch>,
    pub next_after_batch_key: Option<String>,
    pub scanned: u32,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BioInputProvenanceInput {
    pub organization_id: String,
    pub input_key: String,
    pub location_id: Option<String>,
    pub supplier_verified: bool,
    pub origin_country: Option<String>,
    pub origin_region: Option<BioOriginRegion>,
    pub evidence_refs: Vec<String>,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BioInputProvenance {
    pub organization_id: String,
    pub input_key: String,
    pub location_id: Option<String>,
    pub supplier_verified: bool,
    pub origin_country: Option<String>,
    pub origin_region: Option<BioOriginRegion>,
    pub evidence_refs: Vec<String>,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BioInputProvenancePage {
    pub entries: Vec<BioInputProvenance>,
    pub next_after_input_key: Option<String>,
    pub scanned: u32,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct BioRecipeCreateReceipt {
    input: BioRecipeInput,
    result: BioRecipe,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct BioFactoryBatchCreateReceipt {
    input: BioFactoryBatchInput,
    result: BioFactoryBatch,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct BioInputProvenanceCreateReceipt {
    input: BioInputProvenanceInput,
    result: BioInputProvenance,
}
fn bio_recipe_storage_key(organization_id: &str, recipe_key: &str) -> String {
    format!("biorecipe:{organization_id}:{recipe_key}")
}
fn bio_batch_storage_key(organization_id: &str, batch_key: &str) -> String {
    format!("biofactorybatch:{organization_id}:{batch_key}")
}
fn bio_input_storage_key(organization_id: &str, input_key: &str) -> String {
    format!("bioinputprovenance:{organization_id}:{input_key}")
}
fn bio_subject(organization_id: &str, kind: &str, key: &str) -> AuditSubject {
    AuditSubject::farm_activity(format!("{organization_id}/bio_factory/{kind}/{key}"))
}
fn check_bio_location(organization_id: &str, location_id: Option<&str>) -> ApiResult<()> {
    if let Some(location_id) = location_id {
        check_farm_location(organization_id, location_id, None)?;
    }
    Ok(())
}
fn bio_page<T: DeserializeOwned>(
    batch: Vec<StableBytes>,
    limit: usize,
    next_key: impl Fn(&T) -> String,
) -> ApiResult<(Vec<T>, Option<String>, u32)> {
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<T>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after = if has_more {
        entries.last().map(next_key)
    } else {
        None
    };
    Ok((entries, next_after, scanned))
}

#[update]
fn create_bio_recipe(input: BioRecipeInput, idempotency_key: String) -> ApiResult<BioRecipe> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    let receipt_key = receipt_key("bio_recipe_create", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: BioRecipeCreateReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let organization_id = checked_inventory_id(&input.organization_id, "organization_id")?;
    let recipe_key = checked_inventory_id(&input.recipe_key, "recipe_key")?;
    let location_id = checked_inventory_optional(input.location_id.clone(), "location_id")?;
    let evidence_refs = checked_inventory_evidence(input.evidence_refs.clone())?;
    farm_manage_access(&organization_id, caller)?;
    check_bio_location(&organization_id, location_id.as_deref())?;
    let key = bio_recipe_storage_key(&organization_id, &recipe_key);
    if record_map_contains(&BIO_RECIPES, &key) {
        return Err(CoreError::AlreadyExists);
    }
    let result = BioRecipe {
        organization_id: organization_id.clone(),
        recipe_key,
        location_id,
        evidence_refs,
    };
    let receipt_bytes = encode_record(&BioRecipeCreateReceipt {
        input: input.clone(),
        result: result.clone(),
    })?;
    let record_bytes = encode_record(&result)?;
    record_map_put(&BIO_RECIPES, key, record_bytes);
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "bio_recipe_created",
        bio_subject(&organization_id, "recipe", &result.recipe_key),
        api::time(),
    )?;
    Ok(result)
}

#[query]
fn get_bio_recipe(organization_id: String, recipe_key: String) -> ApiResult<BioRecipe> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let recipe_key = checked_inventory_id(&recipe_key, "recipe_key")?;
    let key = bio_recipe_storage_key(&organization_id, &recipe_key);
    let stored = record_map_get(&BIO_RECIPES, &key).ok_or(CoreError::NotFound)?;
    decode(&stored.0)
}

#[query]
fn list_bio_recipes(
    organization_id: String,
    after_recipe_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<BioRecipePage> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let organization_id = checked_inventory_id(&organization_id, "organization_id")?;
    let limit = resolve_page_limit(limit)?;
    let prefix = format!("biorecipe:{organization_id}:");
    let start = match after_recipe_key.as_deref() {
        Some(after) => RangeBound::Excluded(bio_recipe_storage_key(&organization_id, after)),
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = BIO_RECIPES.with(|recipes| {
        let recipes = recipes.borrow();
        recipes
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let (entries, next_after_recipe_key, scanned) =
        bio_page::<BioRecipe>(batch, limit, |entry| entry.recipe_key.clone())?;
    Ok(BioRecipePage {
        entries,
        next_after_recipe_key,
        scanned,
    })
}

#[update]
fn create_bio_factory_batch(
    input: BioFactoryBatchInput,
    idempotency_key: String,
) -> ApiResult<BioFactoryBatch> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    let receipt_key = receipt_key("bio_factory_batch_create", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: BioFactoryBatchCreateReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let organization_id = checked_inventory_id(&input.organization_id, "organization_id")?;
    let batch_key = checked_inventory_id(&input.batch_key, "batch_key")?;
    let location_id = checked_inventory_optional(input.location_id.clone(), "location_id")?;
    let recipe_key = checked_inventory_optional(input.recipe_key.clone(), "recipe_key")?;
    let evidence_refs = checked_inventory_evidence(input.evidence_refs.clone())?;
    farm_manage_access(&organization_id, caller)?;
    check_bio_location(&organization_id, location_id.as_deref())?;
    if let Some(recipe_key) = recipe_key.as_deref() {
        if !record_map_contains(
            &BIO_RECIPES,
            &bio_recipe_storage_key(&organization_id, recipe_key),
        ) {
            return Err(CoreError::NotFound);
        }
    }
    let key = bio_batch_storage_key(&organization_id, &batch_key);
    if record_map_contains(&BIO_FACTORY_BATCHES, &key) {
        return Err(CoreError::AlreadyExists);
    }
    let result = BioFactoryBatch {
        organization_id: organization_id.clone(),
        batch_key,
        location_id,
        input_kg_hundredths: input.input_kg_hundredths,
        output_kg_hundredths: input.output_kg_hundredths,
        recipe_key,
        evidence_refs,
    };
    let receipt_bytes = encode_record(&BioFactoryBatchCreateReceipt {
        input: input.clone(),
        result: result.clone(),
    })?;
    let record_bytes = encode_record(&result)?;
    record_map_put(&BIO_FACTORY_BATCHES, key, record_bytes);
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "bio_factory_batch_created",
        bio_subject(&organization_id, "batch", &result.batch_key),
        api::time(),
    )?;
    Ok(result)
}

#[query]
fn get_bio_factory_batch(organization_id: String, batch_key: String) -> ApiResult<BioFactoryBatch> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let batch_key = checked_inventory_id(&batch_key, "batch_key")?;
    let key = bio_batch_storage_key(&organization_id, &batch_key);
    let stored = record_map_get(&BIO_FACTORY_BATCHES, &key).ok_or(CoreError::NotFound)?;
    decode(&stored.0)
}

#[query]
fn list_bio_factory_batches(
    organization_id: String,
    after_batch_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<BioFactoryBatchPage> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let organization_id = checked_inventory_id(&organization_id, "organization_id")?;
    let limit = resolve_page_limit(limit)?;
    let prefix = format!("biofactorybatch:{organization_id}:");
    let start = match after_batch_key.as_deref() {
        Some(after) => RangeBound::Excluded(bio_batch_storage_key(&organization_id, after)),
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = BIO_FACTORY_BATCHES.with(|batches| {
        let batches = batches.borrow();
        batches
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let (entries, next_after_batch_key, scanned) =
        bio_page::<BioFactoryBatch>(batch, limit, |entry| entry.batch_key.clone())?;
    Ok(BioFactoryBatchPage {
        entries,
        next_after_batch_key,
        scanned,
    })
}

#[update]
fn create_bio_input_provenance(
    input: BioInputProvenanceInput,
    idempotency_key: String,
) -> ApiResult<BioInputProvenance> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    let receipt_key = receipt_key("bio_input_provenance_create", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: BioInputProvenanceCreateReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let organization_id = checked_inventory_id(&input.organization_id, "organization_id")?;
    let input_key = checked_inventory_id(&input.input_key, "input_key")?;
    let location_id = checked_inventory_optional(input.location_id.clone(), "location_id")?;
    let origin_country =
        checked_inventory_optional_text(input.origin_country.clone(), "origin_country", 100)?;
    let evidence_refs = checked_inventory_evidence(input.evidence_refs.clone())?;
    farm_manage_access(&organization_id, caller)?;
    check_bio_location(&organization_id, location_id.as_deref())?;
    let key = bio_input_storage_key(&organization_id, &input_key);
    if record_map_contains(&BIO_INPUT_PROVENANCE, &key) {
        return Err(CoreError::AlreadyExists);
    }
    let result = BioInputProvenance {
        organization_id: organization_id.clone(),
        input_key,
        location_id,
        supplier_verified: input.supplier_verified,
        origin_country,
        origin_region: input.origin_region,
        evidence_refs,
    };
    let receipt_bytes = encode_record(&BioInputProvenanceCreateReceipt {
        input: input.clone(),
        result: result.clone(),
    })?;
    let record_bytes = encode_record(&result)?;
    record_map_put(&BIO_INPUT_PROVENANCE, key, record_bytes);
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "bio_input_provenance_created",
        bio_subject(&organization_id, "input", &result.input_key),
        api::time(),
    )?;
    Ok(result)
}

#[query]
fn get_bio_input_provenance(
    organization_id: String,
    input_key: String,
) -> ApiResult<BioInputProvenance> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let input_key = checked_inventory_id(&input_key, "input_key")?;
    let key = bio_input_storage_key(&organization_id, &input_key);
    let stored = record_map_get(&BIO_INPUT_PROVENANCE, &key).ok_or(CoreError::NotFound)?;
    decode(&stored.0)
}

#[query]
fn list_bio_input_provenance(
    organization_id: String,
    after_input_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<BioInputProvenancePage> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let organization_id = checked_inventory_id(&organization_id, "organization_id")?;
    let limit = resolve_page_limit(limit)?;
    let prefix = format!("bioinputprovenance:{organization_id}:");
    let start = match after_input_key.as_deref() {
        Some(after) => RangeBound::Excluded(bio_input_storage_key(&organization_id, after)),
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = BIO_INPUT_PROVENANCE.with(|inputs| {
        let inputs = inputs.borrow();
        inputs
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let (entries, next_after_input_key, scanned) =
        bio_page::<BioInputProvenance>(batch, limit, |entry| entry.input_key.clone())?;
    Ok(BioInputProvenancePage {
        entries,
        next_after_input_key,
        scanned,
    })
}

// Phase 8 OD-03 bio-factory source records (phase 2: distribution, quality
// test). Minimal immutable records; metric formulas remain a separate slice.
#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum BioRecipientType {
    FarmInternal,
    SmallholderNetwork,
    Cooperative,
    PublicAgency,
    Research,
    Commercial,
    CommunitySeedbank,
    Other,
}
#[derive(CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum BioQualityTestResult {
    Pass,
    Fail,
    Marginal,
    Pending,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BioFactoryDistributionInput {
    pub organization_id: String,
    pub distribution_key: String,
    pub location_id: Option<String>,
    pub recipient_ref: Option<String>,
    pub recipient_type: BioRecipientType,
    pub evidence_refs: Vec<String>,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BioFactoryDistribution {
    pub organization_id: String,
    pub distribution_key: String,
    pub location_id: Option<String>,
    pub recipient_ref: Option<String>,
    pub recipient_type: BioRecipientType,
    pub evidence_refs: Vec<String>,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BioFactoryDistributionPage {
    pub entries: Vec<BioFactoryDistribution>,
    pub next_after_distribution_key: Option<String>,
    pub scanned: u32,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BioFactoryQualityTestInput {
    pub organization_id: String,
    pub test_key: String,
    pub location_id: Option<String>,
    pub pass_fail: BioQualityTestResult,
    pub evidence_refs: Vec<String>,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BioFactoryQualityTest {
    pub organization_id: String,
    pub test_key: String,
    pub location_id: Option<String>,
    pub pass_fail: BioQualityTestResult,
    pub evidence_refs: Vec<String>,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BioFactoryQualityTestPage {
    pub entries: Vec<BioFactoryQualityTest>,
    pub next_after_test_key: Option<String>,
    pub scanned: u32,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct BioFactoryDistributionCreateReceipt {
    input: BioFactoryDistributionInput,
    result: BioFactoryDistribution,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct BioFactoryQualityTestCreateReceipt {
    input: BioFactoryQualityTestInput,
    result: BioFactoryQualityTest,
}
fn bio_distribution_storage_key(organization_id: &str, distribution_key: &str) -> String {
    format!("biofactorydistribution:{organization_id}:{distribution_key}")
}
fn bio_quality_test_storage_key(organization_id: &str, test_key: &str) -> String {
    format!("biofactoryqualitytest:{organization_id}:{test_key}")
}

#[update]
fn create_bio_factory_distribution(
    input: BioFactoryDistributionInput,
    idempotency_key: String,
) -> ApiResult<BioFactoryDistribution> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    let receipt_key = receipt_key("bio_factory_distribution_create", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: BioFactoryDistributionCreateReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let organization_id = checked_inventory_id(&input.organization_id, "organization_id")?;
    let distribution_key = checked_inventory_id(&input.distribution_key, "distribution_key")?;
    let location_id = checked_inventory_optional(input.location_id.clone(), "location_id")?;
    let recipient_ref = checked_inventory_optional(input.recipient_ref.clone(), "recipient_ref")?;
    let evidence_refs = checked_inventory_evidence(input.evidence_refs.clone())?;
    farm_manage_access(&organization_id, caller)?;
    check_bio_location(&organization_id, location_id.as_deref())?;
    let key = bio_distribution_storage_key(&organization_id, &distribution_key);
    if record_map_contains(&BIO_FACTORY_DISTRIBUTIONS, &key) {
        return Err(CoreError::AlreadyExists);
    }
    let result = BioFactoryDistribution {
        organization_id: organization_id.clone(),
        distribution_key,
        location_id,
        recipient_ref,
        recipient_type: input.recipient_type,
        evidence_refs,
    };
    let receipt_bytes = encode_record(&BioFactoryDistributionCreateReceipt {
        input: input.clone(),
        result: result.clone(),
    })?;
    let record_bytes = encode_record(&result)?;
    record_map_put(&BIO_FACTORY_DISTRIBUTIONS, key, record_bytes);
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "bio_factory_distribution_created",
        bio_subject(&organization_id, "distribution", &result.distribution_key),
        api::time(),
    )?;
    Ok(result)
}

#[query]
fn get_bio_factory_distribution(
    organization_id: String,
    distribution_key: String,
) -> ApiResult<BioFactoryDistribution> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let distribution_key = checked_inventory_id(&distribution_key, "distribution_key")?;
    let key = bio_distribution_storage_key(&organization_id, &distribution_key);
    let stored = record_map_get(&BIO_FACTORY_DISTRIBUTIONS, &key).ok_or(CoreError::NotFound)?;
    decode(&stored.0)
}

#[query]
fn list_bio_factory_distributions(
    organization_id: String,
    after_distribution_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<BioFactoryDistributionPage> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let organization_id = checked_inventory_id(&organization_id, "organization_id")?;
    let limit = resolve_page_limit(limit)?;
    let prefix = format!("biofactorydistribution:{organization_id}:");
    let start = match after_distribution_key.as_deref() {
        Some(after) => RangeBound::Excluded(bio_distribution_storage_key(&organization_id, after)),
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = BIO_FACTORY_DISTRIBUTIONS.with(|distributions| {
        let distributions = distributions.borrow();
        distributions
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let (entries, next_after_distribution_key, scanned) =
        bio_page::<BioFactoryDistribution>(batch, limit, |entry| entry.distribution_key.clone())?;
    Ok(BioFactoryDistributionPage {
        entries,
        next_after_distribution_key,
        scanned,
    })
}

#[update]
fn create_bio_factory_quality_test(
    input: BioFactoryQualityTestInput,
    idempotency_key: String,
) -> ApiResult<BioFactoryQualityTest> {
    let caller = authenticated_human_update_caller(&idempotency_key)?;
    let receipt_key = receipt_key("bio_factory_quality_test_create", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: BioFactoryQualityTestCreateReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let organization_id = checked_inventory_id(&input.organization_id, "organization_id")?;
    let test_key = checked_inventory_id(&input.test_key, "test_key")?;
    let location_id = checked_inventory_optional(input.location_id.clone(), "location_id")?;
    let evidence_refs = checked_inventory_evidence(input.evidence_refs.clone())?;
    farm_manage_access(&organization_id, caller)?;
    check_bio_location(&organization_id, location_id.as_deref())?;
    let key = bio_quality_test_storage_key(&organization_id, &test_key);
    if record_map_contains(&BIO_FACTORY_QUALITY_TESTS, &key) {
        return Err(CoreError::AlreadyExists);
    }
    let result = BioFactoryQualityTest {
        organization_id: organization_id.clone(),
        test_key,
        location_id,
        pass_fail: input.pass_fail,
        evidence_refs,
    };
    let receipt_bytes = encode_record(&BioFactoryQualityTestCreateReceipt {
        input: input.clone(),
        result: result.clone(),
    })?;
    let record_bytes = encode_record(&result)?;
    record_map_put(&BIO_FACTORY_QUALITY_TESTS, key, record_bytes);
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "bio_factory_quality_test_created",
        bio_subject(&organization_id, "quality_test", &result.test_key),
        api::time(),
    )?;
    Ok(result)
}

#[query]
fn get_bio_factory_quality_test(
    organization_id: String,
    test_key: String,
) -> ApiResult<BioFactoryQualityTest> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let test_key = checked_inventory_id(&test_key, "test_key")?;
    let key = bio_quality_test_storage_key(&organization_id, &test_key);
    let stored = record_map_get(&BIO_FACTORY_QUALITY_TESTS, &key).ok_or(CoreError::NotFound)?;
    decode(&stored.0)
}

#[query]
fn list_bio_factory_quality_tests(
    organization_id: String,
    after_test_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<BioFactoryQualityTestPage> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let organization_id = checked_inventory_id(&organization_id, "organization_id")?;
    let limit = resolve_page_limit(limit)?;
    let prefix = format!("biofactoryqualitytest:{organization_id}:");
    let start = match after_test_key.as_deref() {
        Some(after) => RangeBound::Excluded(bio_quality_test_storage_key(&organization_id, after)),
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = BIO_FACTORY_QUALITY_TESTS.with(|tests| {
        let tests = tests.borrow();
        tests
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let (entries, next_after_test_key, scanned) =
        bio_page::<BioFactoryQualityTest>(batch, limit, |entry| entry.test_key.clone())?;
    Ok(BioFactoryQualityTestPage {
        entries,
        next_after_test_key,
        scanned,
    })
}

// Phase 7 geospatial canister: deterministic fixed-point polygon storage.
pub use kokonut_geo::{GeoBounds, GeoPoint, GeoPolygon};

#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct GeoPolygonInput {
    pub organization_id: String,
    pub polygon_key: String,
    pub polygon: GeoPolygon,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct GeoPolygonRecord {
    pub organization_id: String,
    pub polygon_key: String,
    pub polygon: GeoPolygon,
    pub area_scaled: String,
    pub created_by: Principal,
    pub created_at_ns: u64,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct GeoPolygonPage {
    pub entries: Vec<GeoPolygonRecord>,
    pub next_after_polygon_key: Option<String>,
    pub scanned: u32,
}
#[derive(CandidType, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct GeoContainment {
    pub polygon_key: String,
    pub x: i64,
    pub y: i64,
    pub contains: bool,
    pub covers: bool,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct GeoPolygonReceipt {
    input: GeoPolygonInput,
    result: GeoPolygonRecord,
}

fn geo_polygon_key(organization_id: &str, polygon_key: &str) -> String {
    format!("geopolygon:{organization_id}:{polygon_key}")
}
fn geo_error(error: kokonut_geo::GeoError) -> CoreError {
    CoreError::InvalidInput(error.message())
}
fn geo_area_string(polygon: &GeoPolygon) -> String {
    polygon.area_scaled().to_string()
}

#[update]
fn create_geo_polygon(
    input: GeoPolygonInput,
    idempotency_key: String,
) -> ApiResult<GeoPolygonRecord> {
    #[cfg(feature = "budget-instrumentation")]
    let phase7_instructions_before = phase7_instructions_before();
    #[cfg(feature = "budget-instrumentation")]
    let phase7_stable_pages_before = phase7_stable_pages_before();

    let caller = authenticated_human_update_caller(&idempotency_key)?;
    let organization_id = checked_inventory_id(&input.organization_id, "organization_id")?;
    let polygon_key = checked_inventory_id(&input.polygon_key, "polygon_key")?;
    farm_manage_access(&organization_id, caller)?;
    let receipt_key = receipt_key("geo_polygon_create", caller, &idempotency_key);
    if let Some(bytes) = idempotency_receipt_bytes(&receipt_key) {
        let receipt: GeoPolygonReceipt = decode(&bytes.0)?;
        if receipt.input != input {
            return Err(CoreError::IdempotencyConflict);
        }
        return Ok(receipt.result);
    }
    let polygon = GeoPolygon::new(input.polygon.outer.clone(), input.polygon.holes.clone())
        .map_err(geo_error)?;
    let key = geo_polygon_key(&organization_id, &polygon_key);
    if record_map_contains(&GEO_POLYGONS, &key) {
        return Err(CoreError::AlreadyExists);
    }
    let created_at_ns = api::time();
    let result = GeoPolygonRecord {
        organization_id: organization_id.clone(),
        polygon_key: polygon_key.clone(),
        polygon,
        area_scaled: geo_area_string(&input.polygon),
        created_by: caller,
        created_at_ns,
    };
    let receipt_bytes = encode_record(&GeoPolygonReceipt {
        input,
        result: result.clone(),
    })?;
    let bytes = encode_record(&result)?;
    record_map_put(&GEO_POLYGONS, key, bytes);
    insert_idempotency_receipt(receipt_key, receipt_bytes);
    record_audit(
        caller,
        "geo_polygon_created",
        AuditSubject::farm_activity(format!("{organization_id}/geo/{polygon_key}")),
        created_at_ns,
    )?;
    #[cfg(feature = "budget-instrumentation")]
    phase7_budget(
        "geo_polygon_create",
        phase7_instructions_before,
        phase7_stable_pages_before,
    );

    Ok(result)
}

#[query]
fn get_geo_polygon(organization_id: String, polygon_key: String) -> ApiResult<GeoPolygonRecord> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let key = geo_polygon_key(&organization_id, &polygon_key);
    let stored = record_map_get(&GEO_POLYGONS, &key).ok_or(CoreError::NotFound)?;
    decode(&stored.0)
}

#[query]
fn list_geo_polygons(
    organization_id: String,
    after_polygon_key: Option<String>,
    limit: Option<u16>,
) -> ApiResult<GeoPolygonPage> {
    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let limit = resolve_page_limit(limit)?;
    let prefix = format!("geopolygon:{organization_id}:");
    let start = match after_polygon_key.as_deref() {
        Some(after) => RangeBound::Excluded(geo_polygon_key(&organization_id, after)),
        None => RangeBound::Included(prefix.clone()),
    };
    let batch: Vec<StableBytes> = GEO_POLYGONS.with(|polygons| {
        let polygons = polygons.borrow();
        polygons
            .range((start, RangeBound::Unbounded))
            .take_while(|entry| entry.key().starts_with(&prefix))
            .take(limit + 1)
            .map(|entry| entry.value().clone())
            .collect()
    });
    let scanned = batch.len() as u32;
    let has_more = batch.len() > limit;
    let entries = batch
        .into_iter()
        .take(limit)
        .map(|bytes| decode::<GeoPolygonRecord>(&bytes.0))
        .collect::<ApiResult<Vec<_>>>()?;
    let next_after_polygon_key = if has_more {
        entries.last().map(|entry| entry.polygon_key.clone())
    } else {
        None
    };
    Ok(GeoPolygonPage {
        entries,
        next_after_polygon_key,
        scanned,
    })
}

#[query]
fn geo_polygon_contains(
    organization_id: String,
    polygon_key: String,
    x: i64,
    y: i64,
) -> ApiResult<GeoContainment> {
    #[cfg(feature = "budget-instrumentation")]
    let phase7_instructions_before = phase7_instructions_before();
    #[cfg(feature = "budget-instrumentation")]
    let phase7_stable_pages_before = phase7_stable_pages_before();

    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let record = get_geo_polygon(organization_id, polygon_key)?;
    let point = GeoPoint { x, y };
    let containment = GeoContainment {
        polygon_key: record.polygon_key,
        x,
        y,
        contains: record.polygon.contains(point),
        covers: record.polygon.covers(point),
    };
    #[cfg(feature = "budget-instrumentation")]
    phase7_budget(
        "geo_polygon_contains",
        phase7_instructions_before,
        phase7_stable_pages_before,
    );
    Ok(containment)
}
#[query]
fn geo_polygon_covers(
    organization_id: String,
    polygon_key: String,
    x: i64,
    y: i64,
) -> ApiResult<GeoContainment> {
    #[cfg(feature = "budget-instrumentation")]
    let phase7_instructions_before = phase7_instructions_before();
    #[cfg(feature = "budget-instrumentation")]
    let phase7_stable_pages_before = phase7_stable_pages_before();

    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let record = get_geo_polygon(organization_id, polygon_key)?;
    let point = GeoPoint { x, y };
    let containment = GeoContainment {
        polygon_key: record.polygon_key,
        x,
        y,
        contains: record.polygon.contains(point),
        covers: record.polygon.covers(point),
    };
    #[cfg(feature = "budget-instrumentation")]
    phase7_budget(
        "geo_polygon_covers",
        phase7_instructions_before,
        phase7_stable_pages_before,
    );
    Ok(containment)
}
#[query]
fn get_geo_polygon_area(organization_id: String, polygon_key: String) -> ApiResult<String> {
    #[cfg(feature = "budget-instrumentation")]
    let phase7_instructions_before = phase7_instructions_before();
    #[cfg(feature = "budget-instrumentation")]
    let phase7_stable_pages_before = phase7_stable_pages_before();

    let caller = authenticated_caller()?;
    reject_registered_agent(caller)?;
    farm_read_access(&organization_id, caller)?;
    let record = get_geo_polygon(organization_id, polygon_key)?;
    let area = record.area_scaled;
    #[cfg(feature = "budget-instrumentation")]
    phase7_budget(
        "geo_polygon_area",
        phase7_instructions_before,
        phase7_stable_pages_before,
    );
    Ok(area)
}

/// Controller-only configuration of the Forms canister allowed to request
/// organization/location authorization from this identity canister.
#[update]
fn configure_forms_canister(forms_canister: Principal) -> ApiResult<Principal> {
    let caller = authenticated_caller()?;
    if !ic_cdk::api::is_controller(&caller) {
        return Err(CoreError::NotFound);
    }
    reject_registered_agent(caller)?;
    if forms_canister == Principal::anonymous() {
        return Err(CoreError::InvalidInput(
            "forms canister must not be anonymous".to_owned(),
        ));
    }
    FORMS_CANISTER.with(|cell| cell.borrow_mut().set(forms_canister));
    record_audit(
        caller,
        "forms_canister_configured",
        AuditSubject {
            kind: kokonut_identity::AuditSubjectKind::Other,
            id: format!("ops/forms-canister/{forms_canister}"),
        },
        api::time(),
    )?;
    Ok(forms_canister)
}

/// Internal inter-canister authorization for the configured Forms canister.
///
/// This is an update because inter-canister queries are not supported. The
/// Forms canister must treat the returned role as a point-in-time
/// authorization and re-check after any asynchronous boundary. The caller of
/// this method must be the configured Forms canister, not the end user.
#[update]
fn forms_authorize(
    organization_id: String,
    location_id: String,
    principal: Principal,
) -> ApiResult<MembershipRole> {
    let caller = api::msg_caller();
    let forms_canister = FORMS_CANISTER.with(|cell| *cell.borrow().get());
    if caller != forms_canister || forms_canister == Principal::anonymous() {
        return Err(CoreError::NotFound);
    }
    let organization_id = checked_inventory_id(&organization_id, "organization_id")?;
    let location_id = checked_inventory_id(&location_id, "location_id")?;
    reject_registered_agent(principal)?;
    authorized_membership_role(&organization_id, &location_id, principal)
}

/// Controller-only configuration of the canister allowed to request
/// organization/location authorization for one integration domain.
///
/// This is the generic Phase 7 Completion form of the Forms delegation. The
/// caller is an integration canister, not the end user, and the returned role
/// is point-in-time only.
#[update]
fn configure_integration_canister(
    domain: IntegrationDomain,
    canister: Principal,
) -> ApiResult<Principal> {
    let caller = authenticated_caller()?;
    if !ic_cdk::api::is_controller(&caller) {
        return Err(CoreError::NotFound);
    }
    reject_registered_agent(caller)?;
    if canister == Principal::anonymous() {
        return Err(CoreError::InvalidInput(
            "integration canister must not be anonymous".to_owned(),
        ));
    }
    INTEGRATION_CANISTERS.with(|canisters| {
        canisters.borrow_mut().insert(domain.code(), canister);
    });
    record_audit(
        caller,
        "integration_canister_configured",
        AuditSubject {
            kind: kokonut_identity::AuditSubjectKind::Other,
            id: format!("ops/integration-canister/{}/{canister}", domain.as_str()),
        },
        api::time(),
    )?;
    Ok(canister)
}

/// Point-in-time organization/location authorization for a configured
/// integration canister. The caller must be the canister configured for the
/// supplied domain; a canister configured for another domain is refused.
fn integration_canister_caller(domain: IntegrationDomain) -> ApiResult<()> {
    let caller = api::msg_caller();
    let configured = INTEGRATION_CANISTERS
        .with(|canisters| canisters.borrow().get(&domain.code()))
        .ok_or(CoreError::NotFound)?;
    if caller != configured || configured == Principal::anonymous() {
        return Err(CoreError::NotFound);
    }
    Ok(())
}

#[update]
fn integration_authorize(
    domain: IntegrationDomain,
    organization_id: String,
    location_id: String,
    principal: Principal,
) -> ApiResult<MembershipRole> {
    integration_canister_caller(domain)?;
    // Integration canisters must not turn a registered agent into a human
    // governance/registry actor through delegated authorization.
    if record_map_contains(&AGENT_REGISTRATIONS, &agent_key(principal)) {
        return Err(CoreError::NotFound);
    }
    let organization_id = checked_inventory_id(&organization_id, "organization_id")?;
    let location_id = checked_inventory_id(&location_id, "location_id")?;
    authorized_membership_role(&organization_id, &location_id, principal)
}

/// Point-in-time organization authorization for a configured integration
/// canister that does not require a location (organization-scoped records).
#[update]
fn integration_authorize_organization(
    domain: IntegrationDomain,
    organization_id: String,
    principal: Principal,
) -> ApiResult<MembershipRole> {
    integration_canister_caller(domain)?;
    reject_registered_agent(principal)?;
    let organization_id = checked_inventory_id(&organization_id, "organization_id")?;
    authorized_organization_role(&organization_id, principal)
}

fn authorized_organization_role(
    organization_id: &str,
    principal: Principal,
) -> ApiResult<MembershipRole> {
    let organization = load_organization(organization_id)?;
    if organization.owner == principal {
        return Ok(MembershipRole::Owner);
    }
    let membership = load_membership(organization_id, principal)?.ok_or(CoreError::NotFound)?;
    if membership.organization_id == organization_id && membership.principal == principal {
        Ok(membership.role)
    } else {
        Err(CoreError::NotFound)
    }
}

fn authorized_membership_role(
    organization_id: &str,
    location_id: &str,
    principal: Principal,
) -> ApiResult<MembershipRole> {
    let organization = load_organization(organization_id)?;
    if !LOCATIONS.with(|locations| {
        locations
            .borrow()
            .contains_key(&location_key(organization_id, location_id))
    }) {
        return Err(CoreError::NotFound);
    }
    if organization.owner == principal {
        return Ok(MembershipRole::Owner);
    }
    let membership = load_membership(organization_id, principal)?.ok_or(CoreError::NotFound)?;
    if membership.organization_id == organization_id && membership.principal == principal {
        Ok(membership.role)
    } else {
        Err(CoreError::NotFound)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cursor_encoding_survives_the_none_and_zero_sequence_cases() {
        // The stored value is `sequence + 1`, so 0 is unambiguous: "no sweep
        // has run" rather than "sequence 0 was migrated".
        assert_eq!(
            MigrationProgress::default().through_sequence,
            None,
            "a default progress marker must mean nothing migrated"
        );
    }

    #[test]
    fn audit_keys_sort_in_sequence_order() {
        let keys: Vec<String> = [0u64, 1, 9, 10, 99, 100, 1_000]
            .iter()
            .map(|sequence| audit_key(*sequence))
            .collect();
        let mut sorted = keys.clone();
        sorted.sort();

        assert_eq!(
            keys, sorted,
            "byte order must equal sequence order for the bounded range scan"
        );
    }

    fn legacy_audit_bytes(action: &str, subject_id: &str) -> Vec<u8> {
        let legacy = kokonut_identity::legacy::AuditEventV1 {
            sequence: 0,
            actor: Principal::self_authenticating(b"actor"),
            action: action.to_owned(),
            subject_id: subject_id.to_owned(),
            occurred_at_ns: 1_700_000_000_000_000_000,
        };
        kokonut_storage::encode_with_version(&legacy, 1).expect("encode a v1 record")
    }

    fn stored_audit(sequence: u64) -> Vec<u8> {
        AUDIT_EVENTS.with(|events| {
            events
                .borrow()
                .get(&audit_key(sequence))
                .expect("the record must exist")
                .0
        })
    }

    #[test]
    fn the_sweep_converts_a_stored_version_1_audit_record() {
        let v1 = legacy_audit_bytes("organization_created", "org-0000000000000009");
        assert_eq!(
            kokonut_storage::envelope_version(&v1),
            Ok(1),
            "the fixture must really be a version 1 record"
        );
        record_map_put(&AUDIT_EVENTS, audit_key(0), v1);
        // A strict read refuses the old record: migration is not lazy.
        assert!(
            matches!(
                decode::<kokonut_identity::AuditEvent>(&stored_audit(0)),
                Err(CoreError::UnsupportedRecordVersion(1))
            ),
            "reads must not silently reinterpret an old layout"
        );

        sweep_audit_records().expect("the sweep runs");

        let migrated = stored_audit(0);
        assert_eq!(
            kokonut_storage::envelope_version(&migrated),
            Ok(kokonut_storage::CURRENT_RECORD_VERSION),
            "the sweep rewrites the record at the current version"
        );
        let event: kokonut_identity::AuditEvent =
            decode(&migrated).expect("the migrated record is readable");
        assert_eq!(event.sequence, 0);
        assert_eq!(
            event.subject.kind,
            kokonut_identity::AuditSubjectKind::Organization
        );
        assert_eq!(event.subject.id, "org-0000000000000009");
        assert_eq!(
            read_cursor(),
            Some(0),
            "the cursor records the last real record"
        );
    }

    #[test]
    fn a_completed_sweep_leaves_current_records_untouched_and_is_resumable() {
        AUDIT_EVENTS.with(|events| {
            let mut events = events.borrow_mut();
            events.insert(
                audit_key(0),
                StableBytes(legacy_audit_bytes("profile_created", "abc")),
            );
            events.insert(
                audit_key(1),
                StableBytes(legacy_audit_bytes(
                    "organization_created",
                    "org-0000000000000001",
                )),
            );
        });

        sweep_audit_records().expect("first sweep");
        assert_eq!(read_cursor(), Some(1));
        let after_first = stored_audit(1);

        // Re-running a completed sweep must not rewrite anything.
        sweep_audit_records().expect("second sweep");
        assert_eq!(read_cursor(), Some(1));
        assert_eq!(
            stored_audit(1),
            after_first,
            "an already-current record is not re-encoded"
        );
    }

    fn seed_current_audit(action: &str, subject: kokonut_identity::AuditSubject) {
        let sequence = AUDIT_COUNTER.with(|counter| {
            let current = *counter.borrow().get();
            counter.borrow_mut().set(current + 1);
            current
        });
        let event = kokonut_identity::AuditEvent {
            sequence,
            actor: Principal::self_authenticating(b"actor"),
            action: action.to_owned(),
            subject,
            occurred_at_ns: 1_000 + sequence,
        };
        let bytes = encode_record(&event).expect("encode a current record");
        AUDIT_EVENTS.with(|events| {
            events
                .borrow_mut()
                .insert(audit_key(sequence), StableBytes(bytes));
        });
    }

    #[test]
    fn an_audit_page_advances_the_cursor_by_records_examined_not_returned() {
        use kokonut_identity::AuditSubject;
        // Five records, only two of which concern the organization scope.
        seed_current_audit(
            "profile_created",
            AuditSubject::profile(Principal::self_authenticating(b"one")),
        );
        seed_current_audit("organization_created", AuditSubject::organization("org-a"));
        seed_current_audit(
            "profile_created",
            AuditSubject::profile(Principal::self_authenticating(b"two")),
        );
        seed_current_audit("organization_created", AuditSubject::organization("org-b"));
        seed_current_audit("organization_created", AuditSubject::organization("org-a"));

        let page = scan_audit(None, 10, |event| {
            event_concerns_organization(event, "org-a")
        })
        .expect("scan");

        assert_eq!(page.entries.len(), 2);
        assert_eq!(
            page.scanned, 5,
            "the walk examines scopes it filters out, and reports how much it read"
        );
        assert_eq!(
            page.next_after_sequence, None,
            "reaching the end of the log clears the cursor"
        );
        assert_eq!(page.entries[0].subject_id, "org-a");
        assert_eq!(page.entries[1].sequence, 4);
    }

    #[test]
    fn a_full_page_returns_a_cursor_that_does_not_skip_records() {
        use kokonut_identity::AuditSubject;
        for _ in 0..5 {
            seed_current_audit("organization_created", AuditSubject::organization("org-a"));
        }

        let mut seen: Vec<u64> = Vec::new();
        let mut cursor = None;
        loop {
            let page = scan_audit(cursor, 2, |event| {
                event_concerns_organization(event, "org-a")
            })
            .expect("scan");
            seen.extend(page.entries.iter().map(|entry| entry.sequence));
            match page.next_after_sequence {
                Some(next) => cursor = Some(next),
                None => break,
            }
        }

        assert_eq!(
            seen,
            vec![0, 1, 2, 3, 4],
            "paging must visit every record exactly once, in order"
        );
    }

    #[test]
    fn the_scan_budget_bounds_a_read_that_matches_nothing() {
        use kokonut_identity::AuditSubject;
        let total = AUDIT_SCAN_BUDGET + 10;
        for _ in 0..total {
            seed_current_audit("organization_created", AuditSubject::organization("org-b"));
        }

        let page = scan_audit(None, 10, |event| {
            event_concerns_organization(event, "org-a")
        })
        .expect("scan");

        assert!(page.entries.is_empty());
        assert_eq!(page.scanned, AUDIT_SCAN_BUDGET as u32);
        assert_eq!(
            page.next_after_sequence,
            Some(AUDIT_SCAN_BUDGET as u64 - 1),
            "an exhausted budget must still hand back a resumable cursor"
        );
    }

    #[test]
    fn the_page_limit_is_validated() {
        assert_eq!(
            resolve_page_limit(None),
            Ok(usize::from(AUDIT_PAGE_DEFAULT))
        );
        assert_eq!(resolve_page_limit(Some(1)), Ok(1));
        assert_eq!(resolve_page_limit(Some(AUDIT_PAGE_MAX)), Ok(100));
        assert!(matches!(
            resolve_page_limit(Some(0)),
            Err(CoreError::InvalidInput(_))
        ));
        assert!(matches!(
            resolve_page_limit(Some(AUDIT_PAGE_MAX + 1)),
            Err(CoreError::InvalidInput(_))
        ));
    }

    #[test]
    fn an_unmigrated_record_fails_the_read_instead_of_being_skipped() {
        record_map_put(
            &AUDIT_EVENTS,
            audit_key(0),
            legacy_audit_bytes("profile_created", "abc"),
        );
        let result = scan_audit(None, 10, |_event| true);

        assert!(
            matches!(result, Err(CoreError::UnsupportedRecordVersion(1))),
            "a partially migrated log must report itself, not silently omit history"
        );
    }

    #[test]
    fn audit_keys_parse_back_to_their_sequence() {
        for sequence in [0u64, 7, 42, 1_234_567] {
            assert_eq!(audit_key(sequence).parse::<u64>().unwrap(), sequence);
        }
    }

    #[test]
    fn an_observation_with_tampered_evidence_is_rejected_on_read() {
        let mut observation = Observation {
            id: "obs-0000000000000000".to_owned(),
            organization_id: "org-1".to_owned(),
            location_id: "loc-1".to_owned(),
            farm_id: "farm-1".to_owned(),
            source: "field notebook".to_owned(),
            captured_at_ns: 42,
            created_by: Principal::self_authenticating(b"creator"),
            created_at_ns: 43,
            submitted_by: None,
            submitted_at_ns: None,
            reviewed_by: None,
            reviewed_at_ns: None,
            review_reason: None,
            status: ObservationStatus::Draft,
            evidence_digest: String::new(),
            public_consent: true,
            public_summary: Some("Approved summary".to_owned()),
        };
        observation.evidence_digest = observation_digest(
            &observation.organization_id,
            &observation.location_id,
            &observation.farm_id,
            &observation.source,
            observation.captured_at_ns,
            observation.public_consent,
            observation.public_summary.as_deref(),
        );
        let valid = encode_record(&observation).expect("encode the valid observation");
        assert_eq!(
            decode_observation(&valid).expect("valid record"),
            observation
        );

        observation.public_summary = Some("Altered summary".to_owned());
        let tampered = encode_record(&observation).expect("encode the tampered observation");
        assert!(matches!(
            decode_observation(&tampered),
            Err(CoreError::InvalidInput(message)) if message == "evidence digest mismatch"
        ));
    }

    #[test]
    fn an_encrypted_payload_with_altered_ciphertext_is_rejected() {
        let payload = EncryptedObservationPayload {
            payload_id: "payload-0001".to_owned(),
            algorithm: ENCRYPTED_OBSERVATION_ALGORITHM.to_owned(),
            ciphertext: vec![7; 64],
            plaintext_digest: "ab".repeat(32),
            ciphertext_digest: sha256_hex(&[7; 64]),
        };
        let key = observation_key("org-1", "obs-1");
        let valid = encode_record(&payload).expect("encode payload");
        OBSERVATION_PAYLOADS.with(|payloads| {
            payloads
                .borrow_mut()
                .insert(key.clone(), StableBytes(valid));
        });
        assert_eq!(
            load_encrypted_payload("org-1", "obs-1").expect("valid payload"),
            payload
        );

        let mut tampered = payload;
        tampered.ciphertext[0] ^= 0xff;
        let tampered = encode_record(&tampered).expect("encode tampered payload");
        record_map_put(&OBSERVATION_PAYLOADS, key, tampered);
        assert!(matches!(
            load_encrypted_payload("org-1", "obs-1"),
            Err(CoreError::InvalidInput(message)) if message == "encrypted payload digest mismatch"
        ));
    }

    #[test]
    fn registered_agents_are_rejected_from_farm_operations() {
        let agent = Principal::self_authenticating(b"farm-agent");
        let human = Principal::self_authenticating(b"farm-human");
        let key = agent_key(agent);
        AGENT_REGISTRATIONS.with(|agents| {
            agents
                .borrow_mut()
                .insert(key.clone(), StableBytes(Vec::new()));
        });
        assert_eq!(reject_registered_agent(agent), Err(CoreError::NotFound));
        assert_eq!(reject_registered_agent(human), Ok(()));
        record_map_remove(&AGENT_REGISTRATIONS, &key);
    }
    #[test]
    fn batch_status_transition_matrix_is_closed_and_terminal() {
        use BatchStatus::*;
        let allowed = [
            (Active, InTransit),
            (Active, Consumed),
            (Active, Rejected),
            (Active, Expired),
            (InTransit, Delivered),
            (InTransit, Rejected),
            (InTransit, Expired),
            (Delivered, Consumed),
            (Delivered, Rejected),
            (Delivered, Expired),
        ];
        for from in [Active, InTransit, Delivered, Consumed, Rejected, Expired] {
            for to in [Active, InTransit, Delivered, Consumed, Rejected, Expired] {
                assert_eq!(from.can_transition_to(to), allowed.contains(&(from, to)));
            }
        }
        assert_eq!(BatchStatus::default(), Active);
    }

    #[test]
    fn r6b_status_transition_matrices_are_closed_and_terminal() {
        let custody_allowed = [
            (CustodyStatus::Pending, CustodyStatus::InTransit),
            (CustodyStatus::Pending, CustodyStatus::Cancelled),
            (CustodyStatus::InTransit, CustodyStatus::Received),
            (CustodyStatus::InTransit, CustodyStatus::Rejected),
            (CustodyStatus::InTransit, CustodyStatus::Cancelled),
        ];
        for from in [
            CustodyStatus::Pending,
            CustodyStatus::InTransit,
            CustodyStatus::Received,
            CustodyStatus::Rejected,
            CustodyStatus::Cancelled,
        ] {
            for to in [
                CustodyStatus::Pending,
                CustodyStatus::InTransit,
                CustodyStatus::Received,
                CustodyStatus::Rejected,
                CustodyStatus::Cancelled,
            ] {
                assert_eq!(
                    from.can_transition_to(to),
                    custody_allowed.contains(&(from, to))
                );
            }
        }
        assert_eq!(CustodyStatus::default(), CustodyStatus::Pending);
        let quality_allowed = [
            (QualityStatus::Recorded, QualityStatus::Reviewed),
            (QualityStatus::Recorded, QualityStatus::Escalated),
            (QualityStatus::Recorded, QualityStatus::Closed),
            (QualityStatus::Reviewed, QualityStatus::Escalated),
            (QualityStatus::Reviewed, QualityStatus::Closed),
            (QualityStatus::Escalated, QualityStatus::Closed),
        ];
        for from in [
            QualityStatus::Recorded,
            QualityStatus::Reviewed,
            QualityStatus::Escalated,
            QualityStatus::Closed,
        ] {
            for to in [
                QualityStatus::Recorded,
                QualityStatus::Reviewed,
                QualityStatus::Escalated,
                QualityStatus::Closed,
            ] {
                assert_eq!(
                    from.can_transition_to(to),
                    quality_allowed.contains(&(from, to))
                );
            }
        }
        assert_eq!(QualityStatus::default(), QualityStatus::Recorded);
        let certificate_allowed = [
            (CertificateStatus::Pending, CertificateStatus::Verified),
            (CertificateStatus::Pending, CertificateStatus::Expired),
            (CertificateStatus::Pending, CertificateStatus::Revoked),
            (CertificateStatus::Pending, CertificateStatus::Suspended),
            (CertificateStatus::Verified, CertificateStatus::Expired),
            (CertificateStatus::Verified, CertificateStatus::Revoked),
            (CertificateStatus::Verified, CertificateStatus::Suspended),
            (CertificateStatus::Suspended, CertificateStatus::Verified),
            (CertificateStatus::Suspended, CertificateStatus::Expired),
            (CertificateStatus::Suspended, CertificateStatus::Revoked),
        ];
        for from in [
            CertificateStatus::Pending,
            CertificateStatus::Verified,
            CertificateStatus::Expired,
            CertificateStatus::Revoked,
            CertificateStatus::Suspended,
        ] {
            for to in [
                CertificateStatus::Pending,
                CertificateStatus::Verified,
                CertificateStatus::Expired,
                CertificateStatus::Revoked,
                CertificateStatus::Suspended,
            ] {
                assert_eq!(
                    from.can_transition_to(to),
                    certificate_allowed.contains(&(from, to))
                );
            }
        }
        assert_eq!(CertificateStatus::default(), CertificateStatus::Pending);
        let provenance_allowed = [
            (ProvenanceStatus::Recorded, ProvenanceStatus::Verified),
            (ProvenanceStatus::Recorded, ProvenanceStatus::Disputed),
            (ProvenanceStatus::Verified, ProvenanceStatus::Disputed),
            (ProvenanceStatus::Disputed, ProvenanceStatus::Verified),
        ];
        for from in [
            ProvenanceStatus::Recorded,
            ProvenanceStatus::Verified,
            ProvenanceStatus::Disputed,
        ] {
            for to in [
                ProvenanceStatus::Recorded,
                ProvenanceStatus::Verified,
                ProvenanceStatus::Disputed,
            ] {
                assert_eq!(
                    from.can_transition_to(to),
                    provenance_allowed.contains(&(from, to))
                );
            }
        }
        assert_eq!(ProvenanceStatus::default(), ProvenanceStatus::Recorded);
    }

    #[test]
    fn organic_calendar_date_validation_checks_real_dates() {
        assert!(valid_organic_calendar_date("2028-02-29"));
        assert!(valid_organic_calendar_date("2026-12-31"));
        assert!(!valid_organic_calendar_date("2027-02-29"));
        assert!(!valid_organic_calendar_date("2027-99-99"));
        assert!(!valid_organic_calendar_date("2027-00-10"));
        assert!(!valid_organic_calendar_date("2027-04-31"));
        assert!(!valid_organic_calendar_date("2027-1-01"));
        assert!(!valid_organic_calendar_date("0000-01-01"));
    }
}
