//! Phase 7 `budget-instrumentation` probe. `#[ignore]`; disposable PocketIC.
use candid::{decode_one, encode_args, CandidType, Principal};
use kokonut_core::registry::{Location, LocationInput};
use kokonut_core::{
    CoreError, GeoContainment, GeoPoint, GeoPolygon, GeoPolygonInput, GeoPolygonRecord,
    Organization, Profile,
};
use pocket_ic::{PocketIc, PocketIcBuilder};
use serde::de::DeserializeOwned;
use std::path::PathBuf;
type ApiResult<T> = Result<T, CoreError>;
fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .unwrap()
        .to_path_buf()
}
fn wasm() -> Vec<u8> {
    let path = match std::env::var("KOKONUT_CORE_WASM") {
        Ok(path) => PathBuf::from(path),
        Err(_) => root().join("target/wasm32-unknown-unknown/release/kokonut_core.wasm"),
    };
    std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}
fn new_pic() -> PocketIc {
    let mut builder = PocketIcBuilder::new().with_application_subnet();
    let server = root().join("target/pocket-ic-bin/pocket-ic");
    if let Ok(path) = std::env::var("POCKET_IC_BIN") {
        builder = builder.with_server_binary(PathBuf::from(path));
    } else if server.exists() {
        builder = builder.with_server_binary(server);
    }
    builder.build()
}
fn user(tag: &[u8]) -> Principal {
    Principal::self_authenticating(tag)
}
fn update<T: CandidType + DeserializeOwned>(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    method: &str,
    args: Vec<u8>,
) -> T {
    let response = pic
        .update_call(canister, caller, method, args)
        .unwrap_or_else(|e| panic!("{method} rejected: {e:?}"));
    decode_one(&response).unwrap_or_else(|e| panic!("{method} decode: {e}"))
}
fn query<T: CandidType + DeserializeOwned>(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    method: &str,
    args: Vec<u8>,
) -> T {
    let response = pic
        .query_call(canister, caller, method, args)
        .unwrap_or_else(|e| panic!("{method} rejected: {e:?}"));
    decode_one(&response).unwrap_or_else(|e| panic!("{method} decode: {e}"))
}
fn key(tag: &str) -> String {
    format!("phase7-budget-{tag}")
}
fn setup(pic: &PocketIc, canister: Principal) -> (Principal, Organization, Location, Principal) {
    let owner = user(b"phase7-budget-owner");
    update::<ApiResult<Profile>>(
        pic,
        canister,
        owner,
        "create_my_profile",
        encode_args(()).unwrap(),
    )
    .unwrap();
    let org = update::<ApiResult<Organization>>(
        pic,
        canister,
        owner,
        "create_organization",
        encode_args(("Kokonut Adelphi".to_owned(), key("org"))).unwrap(),
    )
    .unwrap();
    let location = update::<ApiResult<Location>>(
        pic,
        canister,
        owner,
        "create_my_location",
        encode_args((
            LocationInput {
                organization_id: org.id.clone(),
                name: "Kokonut Adelphi".into(),
                slug: format!("kokonut-adelphi-{}", org.id),
                country: "Kenya".into(),
                region: "Western".into(),
                sub_region: None,
                timezone: "Africa/Nairobi".into(),
                latitude: 0.0,
                longitude: 0.0,
            },
            key("location"),
        ))
        .unwrap(),
    )
    .unwrap();
    let controller = user(b"phase7-budget-controller");
    (owner, org, location, controller)
}
fn set_controller(pic: &PocketIc, canister: Principal, controller: Principal) -> Principal {
    let current = pic.get_controllers(canister)[0];
    pic.set_controllers(canister, Some(current), vec![controller])
        .unwrap();
    controller
}
fn point(x: i64, y: i64) -> GeoPoint {
    GeoPoint {
        x: x * 10_000_000,
        y: y * 10_000_000,
    }
}
fn measure<T>(
    pic: &PocketIc,
    canister: Principal,
    label: &str,
    operation: impl FnOnce() -> T,
) -> T {
    let before = pic.cycle_balance(canister);
    let value = operation();
    let after = pic.cycle_balance(canister);
    println!(
        "phase7_budget label={label}_cycles cycles_spent={}",
        before.saturating_sub(after)
    );
    value
}
#[test]
#[ignore]
fn phase7_budget_probe() {
    let pic = new_pic();
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm(), encode_args(()).unwrap(), None);
    let (owner, organization, _location, controller) = setup(&pic, canister);
    let controller = set_controller(&pic, canister, controller);
    let input = GeoPolygonInput {
        organization_id: organization.id.clone(),
        polygon_key: "polygon-1".into(),
        polygon: GeoPolygon {
            outer: vec![
                point(0, 0),
                point(0, 6),
                point(6, 6),
                point(6, 0),
                point(0, 0),
            ],
            holes: vec![vec![
                point(2, 2),
                point(2, 4),
                point(4, 4),
                point(4, 2),
                point(2, 2),
            ]],
        },
    };
    let created = measure(&pic, canister, "geo_polygon_create", || {
        update::<ApiResult<GeoPolygonRecord>>(
            &pic,
            canister,
            owner,
            "create_geo_polygon",
            encode_args((input.clone(), key("create"))).unwrap(),
        )
        .unwrap()
    });
    let _ = created;
    let contains = measure(&pic, canister, "geo_polygon_contains", || {
        query::<ApiResult<GeoContainment>>(
            &pic,
            canister,
            owner,
            "geo_polygon_contains",
            encode_args((
                organization.id.clone(),
                "polygon-1".to_owned(),
                10_000_000i64,
                10_000_000i64,
            ))
            .unwrap(),
        )
        .unwrap()
    });
    let _ = contains;
    let covers = measure(&pic, canister, "geo_polygon_covers", || {
        query::<ApiResult<GeoContainment>>(
            &pic,
            canister,
            owner,
            "geo_polygon_covers",
            encode_args((
                organization.id.clone(),
                "polygon-1".to_owned(),
                0i64,
                20_000_000i64,
            ))
            .unwrap(),
        )
        .unwrap()
    });
    let _ = covers;
    let area = measure(&pic, canister, "geo_polygon_area", || {
        query::<ApiResult<String>>(
            &pic,
            canister,
            owner,
            "get_geo_polygon_area",
            encode_args((organization.id.clone(), "polygon-1".to_owned())).unwrap(),
        )
        .unwrap()
    });
    let _ = area;
    let logs = pic.fetch_canister_logs(canister, controller).expect("logs");
    for record in logs {
        let content = String::from_utf8_lossy(&record.content);
        if content.contains("phase7_budget") {
            println!("{content}");
        }
    }
}
