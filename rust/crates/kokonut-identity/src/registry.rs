//! Location and farm registry records.
//!
//! Point-only, deliberately. ADR-ICP-010 is *"Deferred pending crate and
//! differential evaluation"*, so a record carries a representative point and no
//! geometry predicate. Boundary polygons need a wasm-compatible geometry stack
//! measured against reviewed PostGIS fixtures; adding a boundary field before that
//! measurement would make "current geospatial fixtures pass" false rather than
//! vacuously true.
//!
//! Validation lives here rather than in the canister because it is the part that
//! decides what a location *is*. It is deterministic and keeps no state: the same
//! input yields the same verdict on every replica, which is the only reason two
//! replicas can agree about a stored record.

use candid::CandidType;
use serde::{Deserialize, Serialize};

pub const MAX_NAME_BYTES: usize = 120;
pub const MAX_SLUG_BYTES: usize = 64;
pub const MAX_COUNTRY_BYTES: usize = 64;
pub const MAX_REGION_BYTES: usize = 96;
pub const MAX_TIMEZONE_BYTES: usize = 64;

/// A location belongs to exactly one organization.
#[derive(CandidType, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Location {
    pub id: String,
    pub organization_id: String,
    pub name: String,
    pub slug: String,
    pub country: String,
    pub region: String,
    pub sub_region: Option<String>,
    pub timezone: String,
    /// Representative point, WGS84 degrees. Not a boundary.
    pub latitude: f64,
    pub longitude: f64,
    pub created_at_ns: u64,
}

/// A farm is a parcel within a location.
///
/// `organization_id` is stored alongside `location_id` so a farm can be authorized
/// by its organization without walking back through the location — a lookup on the
/// read path is a place for a scope check to be forgotten.
#[derive(CandidType, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Farm {
    pub id: String,
    pub organization_id: String,
    pub location_id: String,
    pub name: String,
    pub slug: String,
    pub created_at_ns: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ValidationError {
    Empty(&'static str),
    TooLong(&'static str),
    InvalidSlug,
    NotFinite(&'static str),
    OutOfRange(&'static str),
}

impl ValidationError {
    /// A message a caller can act on. A rejection that does not name the field
    /// forces the caller to guess, which turns validation into a round-trip.
    pub fn message(&self) -> String {
        match self {
            ValidationError::Empty(field) => format!("{field} must not be empty"),
            ValidationError::TooLong(field) => format!("{field} is too long"),
            ValidationError::InvalidSlug => {
                "slug must be 1-64 lowercase ASCII letters, digits or '-', and must not start or end with '-'"
                    .to_owned()
            }
            ValidationError::NotFinite(field) => format!("{field} must be a finite number"),
            ValidationError::OutOfRange(field) => format!("{field} is out of range"),
        }
    }
}

fn bounded(value: &str, field: &'static str, max: usize) -> Result<String, ValidationError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(ValidationError::Empty(field));
    }
    if trimmed.len() > max {
        return Err(ValidationError::TooLong(field));
    }
    Ok(trimmed.to_owned())
}

/// A slug is an address, so it is restricted to what can be typed and compared
/// without ambiguity: no uppercase to collide with lowercase, no whitespace, and no
/// leading or trailing '-' to make two different slugs read the same.
pub fn validate_slug(value: &str) -> Result<String, ValidationError> {
    let trimmed = value.trim();
    if trimmed.is_empty() || trimmed.len() > MAX_SLUG_BYTES {
        return Err(ValidationError::InvalidSlug);
    }
    if !trimmed
        .bytes()
        .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
    {
        return Err(ValidationError::InvalidSlug);
    }
    if trimmed.starts_with('-') || trimmed.ends_with('-') {
        return Err(ValidationError::InvalidSlug);
    }
    Ok(trimmed.to_owned())
}

/// Latitude in WGS84 degrees.
///
/// NaN and the infinities are rejected *before* the range check, and not folded
/// into it: every comparison against NaN is false, so a guard written as
/// `value < -90.0 || value > 90.0` lets a NaN through.
pub fn validate_latitude(value: f64) -> Result<f64, ValidationError> {
    if !value.is_finite() {
        return Err(ValidationError::NotFinite("latitude"));
    }
    if !(-90.0..=90.0).contains(&value) {
        return Err(ValidationError::OutOfRange("latitude"));
    }
    Ok(value)
}

/// Longitude in WGS84 degrees, same reasoning as [`validate_latitude`].
pub fn validate_longitude(value: f64) -> Result<f64, ValidationError> {
    if !value.is_finite() {
        return Err(ValidationError::NotFinite("longitude"));
    }
    if !(-180.0..=180.0).contains(&value) {
        return Err(ValidationError::OutOfRange("longitude"));
    }
    Ok(value)
}

/// A location create request, as one named record rather than nine positional strings.
///
/// Named fields are the point: `country` and `region` are both free text at the Candid
/// boundary, so a positional call lets them be swapped with no type error and no test
/// failure — the record makes that a compile error for Rust callers and a named-field
/// mismatch for everyone else.
#[derive(CandidType, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LocationInput {
    pub organization_id: String,
    pub name: String,
    pub slug: String,
    pub country: String,
    pub region: String,
    pub sub_region: Option<String>,
    pub timezone: String,
    pub latitude: f64,
    pub longitude: f64,
}

/// A farm create request. Grouped for the same reason as [`LocationInput`].
#[derive(CandidType, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FarmInput {
    pub organization_id: String,
    pub location_id: String,
    pub name: String,
    pub slug: String,
}

/// The validated form of a location create request. Reaching persistence requires
/// one of these, so an unvalidated record cannot be stored by accident.
#[derive(Clone, Debug, PartialEq)]
pub struct NewLocation {
    pub name: String,
    pub slug: String,
    pub country: String,
    pub region: String,
    pub sub_region: Option<String>,
    pub timezone: String,
    pub latitude: f64,
    pub longitude: f64,
}

impl NewLocation {
    #[allow(clippy::too_many_arguments)]
    pub fn validate(
        name: &str,
        slug: &str,
        country: &str,
        region: &str,
        sub_region: Option<&str>,
        timezone: &str,
        latitude: f64,
        longitude: f64,
    ) -> Result<Self, ValidationError> {
        Ok(Self {
            name: bounded(name, "name", MAX_NAME_BYTES)?,
            slug: validate_slug(slug)?,
            country: bounded(country, "country", MAX_COUNTRY_BYTES)?,
            region: bounded(region, "region", MAX_REGION_BYTES)?,
            sub_region: match sub_region {
                None => None,
                Some(value) if value.trim().is_empty() => None,
                Some(value) => Some(bounded(value, "sub_region", MAX_REGION_BYTES)?),
            },
            timezone: bounded(timezone, "timezone", MAX_TIMEZONE_BYTES)?,
            latitude: validate_latitude(latitude)?,
            longitude: validate_longitude(longitude)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NewFarm {
    pub name: String,
    pub slug: String,
}

impl NewFarm {
    pub fn validate(name: &str, slug: &str) -> Result<Self, ValidationError> {
        Ok(Self {
            name: bounded(name, "name", MAX_NAME_BYTES)?,
            slug: validate_slug(slug)?,
        })
    }
}

/// A replay must reproduce the request, not overwrite it.
///
/// The receipt stores the slug because that is what the caller meant by the request:
/// replaying with the same key and a different slug is a conflict, while replaying with
/// the same key and the same slug returns the original record unchanged.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LocationCreatedReceipt {
    pub request_slug: String,
    pub location_id: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FarmCreatedReceipt {
    pub request_slug: String,
    pub farm_id: String,
}

/// Storage key for a location, scoped by organization.
///
/// The organization is part of the key rather than only of the value: a key that
/// omits the tenant lets one organization's id resolve in another's scope, and the
/// scope check then has to be remembered on every read instead of being structural.
pub fn location_key(organization_id: &str, location_id: &str) -> String {
    format!("{organization_id}/{location_id}")
}

pub fn farm_key(organization_id: &str, farm_id: &str) -> String {
    format!("{organization_id}/{farm_id}")
}

/// Uniqueness is per organization and enforced by the key space, not by a scan.
pub fn location_slug_key(organization_id: &str, slug: &str) -> String {
    format!("{organization_id}/{slug}")
}

/// Farms are keyed under their location, so two locations in one organization may
/// each hold a farm with the same slug.
pub fn farm_slug_key(organization_id: &str, location_id: &str, slug: &str) -> String {
    format!("{organization_id}/{location_id}/{slug}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_location() -> Location {
        Location {
            id: "loc-0".to_owned(),
            organization_id: "org-0".to_owned(),
            name: "Adelphi".to_owned(),
            slug: "adelphi".to_owned(),
            country: "Rwanda".to_owned(),
            region: "Western".to_owned(),
            sub_region: None,
            timezone: "Africa/Kigali".to_owned(),
            latitude: -1.9,
            longitude: 29.3,
            created_at_ns: 1_700_000_000_000_000_000,
        }
    }

    #[test]
    fn a_slug_accepts_only_unambiguous_lowercase() {
        for good in ["adelphi", "kokonut-adelphi", "farm-01", "a"] {
            assert_eq!(validate_slug(good), Ok(good.to_owned()), "{good:?}");
        }
        for bad in [
            "",
            " ",
            "Adelphi",
            "-adelphi",
            "adelphi-",
            "adel phi",
            "adelphi_1",
            "adélphi",
            "adelphi/1",
        ] {
            assert_eq!(
                validate_slug(bad),
                Err(ValidationError::InvalidSlug),
                "{bad:?}"
            );
        }
    }

    #[test]
    fn surrounding_whitespace_is_normalized_rather_than_rejected() {
        // Deliberate: two slugs differing only by surrounding whitespace would be two
        // records a human reads identically, which is the ambiguity a slug exists to
        // avoid. The input is trimmed and then judged, not rejected for the whitespace
        // alone. I first asserted the opposite here without thinking it through, so the
        // normalisation is pinned explicitly rather than left incidental.
        for padded in [" adelphi", "adelphi ", "\tadelphi\n"] {
            assert_eq!(
                validate_slug(padded),
                Ok("adelphi".to_owned()),
                "{padded:?}"
            );
        }
        // Whitespace *inside* a slug is still a rejection.
        assert_eq!(validate_slug("adel phi"), Err(ValidationError::InvalidSlug));
    }

    #[test]
    fn a_slug_is_rejected_past_the_byte_budget() {
        let at_limit = "a".repeat(MAX_SLUG_BYTES);
        assert!(validate_slug(&at_limit).is_ok());
        let over = "a".repeat(MAX_SLUG_BYTES + 1);
        assert_eq!(validate_slug(&over), Err(ValidationError::InvalidSlug));
    }

    #[test]
    fn nan_and_infinities_are_rejected_before_the_range_check() {
        // The range check alone does not catch these: every comparison against NaN is
        // false, so a guard written as `value < -90.0 || value > 90.0` passes a NaN.
        for not_finite in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(
                validate_latitude(not_finite),
                Err(ValidationError::NotFinite("latitude"))
            );
            assert_eq!(
                validate_longitude(not_finite),
                Err(ValidationError::NotFinite("longitude"))
            );
        }
    }

    #[test]
    fn the_coordinate_bounds_are_inclusive_at_the_edges() {
        for edge in [-90.0, 90.0, 0.0] {
            assert_eq!(validate_latitude(edge), Ok(edge));
        }
        for edge in [-180.0, 180.0, 0.0] {
            assert_eq!(validate_longitude(edge), Ok(edge));
        }
        assert_eq!(
            validate_latitude(90.000_001),
            Err(ValidationError::OutOfRange("latitude"))
        );
        assert_eq!(
            validate_longitude(-180.000_001),
            Err(ValidationError::OutOfRange("longitude"))
        );
    }

    #[test]
    fn a_location_rejects_each_invalid_field_independently() {
        assert_eq!(
            NewLocation::validate(
                "",
                "adelphi",
                "Rwanda",
                "Western",
                None,
                "Africa/Kigali",
                -1.9,
                29.3
            ),
            Err(ValidationError::Empty("name"))
        );
        assert_eq!(
            NewLocation::validate(
                "Adelphi",
                "Adelphi",
                "Rwanda",
                "Western",
                None,
                "Africa/Kigali",
                -1.9,
                29.3
            ),
            Err(ValidationError::InvalidSlug)
        );
        assert_eq!(
            NewLocation::validate(
                "Adelphi",
                "adelphi",
                "Rwanda",
                "Western",
                None,
                "Africa/Kigali",
                -91.0,
                29.3
            ),
            Err(ValidationError::OutOfRange("latitude"))
        );
        assert_eq!(
            NewLocation::validate(
                "Adelphi",
                "adelphi",
                "Rwanda",
                "Western",
                None,
                "Africa/Kigali",
                -1.9,
                181.0
            ),
            Err(ValidationError::OutOfRange("longitude"))
        );
    }

    #[test]
    fn a_blank_sub_region_is_stored_as_absent_rather_than_empty() {
        // "" and None must not become two different stored values for the same fact.
        let none = NewLocation::validate(
            "Adelphi",
            "adelphi",
            "Rwanda",
            "Western",
            None,
            "Africa/Kigali",
            -1.9,
            29.3,
        )
        .expect("valid");
        let blank = NewLocation::validate(
            "Adelphi",
            "adelphi",
            "Rwanda",
            "Western",
            Some("   "),
            "Africa/Kigali",
            -1.9,
            29.3,
        )
        .expect("valid");
        assert_eq!(none.sub_region, None);
        assert_eq!(blank.sub_region, None);
    }

    #[test]
    fn whitespace_is_trimmed_before_the_length_budget_is_measured() {
        let name = format!("  {}  ", "a".repeat(MAX_NAME_BYTES));
        let location = NewLocation::validate(
            &name,
            "adelphi",
            "Rwanda",
            "Western",
            None,
            "Africa/Kigali",
            -1.9,
            29.3,
        )
        .expect("trailing whitespace must not count against the budget");
        assert_eq!(location.name.len(), MAX_NAME_BYTES);
    }

    #[test]
    fn keys_are_scoped_by_organization() {
        // The same location id in two organizations must not collide, which is the
        // property that makes the tenant boundary structural rather than remembered.
        assert_ne!(
            location_key("org-0", "loc-1"),
            location_key("org-1", "loc-1")
        );
        assert_ne!(farm_key("org-0", "farm-1"), farm_key("org-1", "farm-1"));
        assert_ne!(
            location_slug_key("org-0", "adelphi"),
            location_slug_key("org-1", "adelphi")
        );
        assert_ne!(
            farm_slug_key("org-0", "loc-0", "plot"),
            farm_slug_key("org-0", "loc-1", "plot")
        );
    }

    #[test]
    fn a_record_carries_a_point_and_no_boundary() {
        // ADR-ICP-010 is Deferred. If a boundary or polygon field is added here, the
        // geospatial criterion becomes false rather than vacuously true: the field
        // would persist geometry no predicate has been measured against.
        // `Debug` renders field names, which is enough to catch an added field
        // without taking a serialization dependency just to read the type back.
        let rendered = format!("{:?}", valid_location());
        for absent in ["boundary", "polygon", "geometry", "coordinates", "ring"] {
            assert!(
                !rendered.contains(absent),
                "Location now carries {absent:?}. ADR-ICP-010 must be accepted with measured \
                 PostGIS parity before any geometry is persisted."
            );
        }
    }
}
