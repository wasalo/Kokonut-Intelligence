//! Phase 7 geospatial canister acceptance. Disposable.
use candid::{decode_one, encode_args, CandidType, Principal};
use kokonut_core::registry::{Location, LocationInput};
use kokonut_core::{
    CoreError, GeoContainment, GeoPoint, GeoPolygon, GeoPolygonInput, GeoPolygonPage,
    GeoPolygonRecord, Organization, Profile,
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
    format!("geo-test-{tag}")
}
fn create_org(pic: &PocketIc, canister: Principal, caller: Principal) -> Organization {
    update::<ApiResult<Profile>>(
        pic,
        canister,
        caller,
        "create_my_profile",
        encode_args(()).unwrap(),
    )
    .unwrap();
    update::<ApiResult<Organization>>(
        pic,
        canister,
        caller,
        "create_organization",
        encode_args(("Kokonut Adelphi".to_owned(), key("org"))).unwrap(),
    )
    .unwrap()
}
fn location(
    pic: &PocketIc,
    canister: Principal,
    caller: Principal,
    organization_id: &str,
) -> Location {
    let input = LocationInput {
        organization_id: organization_id.to_owned(),
        name: "Kokonut Adelphi".into(),
        slug: format!("kokonut-adelphi-{organization_id}"),
        country: "Kenya".into(),
        region: "Western".into(),
        sub_region: None,
        timezone: "Africa/Nairobi".into(),
        latitude: 0.0,
        longitude: 0.0,
    };
    update::<ApiResult<Location>>(
        pic,
        canister,
        caller,
        "create_my_location",
        encode_args((input, key("location"))).unwrap(),
    )
    .unwrap()
}
fn point(x: i64, y: i64) -> GeoPoint {
    GeoPoint {
        x: x * 10_000_000,
        y: y * 10_000_000,
    }
}
fn square() -> GeoPolygon {
    GeoPolygon {
        outer: vec![
            point(0, 0),
            point(0, 4),
            point(4, 4),
            point(4, 0),
            point(0, 0),
        ],
        holes: vec![],
    }
}
#[test]
fn geo_polygon_storage_contains_covers_area_replay_paging_isolation_upgrade() {
    let pic = new_pic();
    let canister = pic.create_canister();
    pic.install_canister(canister, wasm(), encode_args(()).unwrap(), None);
    let owner = user(b"geo-owner");
    let foreign = user(b"geo-foreign");
    let org = create_org(&pic, canister, owner);
    let organization_id = org.id.clone();
    let location = location(&pic, canister, owner, &organization_id);
    let _ = update::<ApiResult<Profile>>(
        &pic,
        canister,
        foreign,
        "create_my_profile",
        encode_args(()).unwrap(),
    )
    .unwrap();
    let _other = update::<ApiResult<Organization>>(
        &pic,
        canister,
        foreign,
        "create_organization",
        encode_args(("Foreign".to_owned(), key("org-b"))).unwrap(),
    )
    .unwrap();
    let _ = location;
    let input = GeoPolygonInput {
        organization_id: organization_id.clone(),
        polygon_key: "polygon-1".into(),
        polygon: square(),
    };
    let created = update::<ApiResult<GeoPolygonRecord>>(
        &pic,
        canister,
        owner,
        "create_geo_polygon",
        encode_args((input.clone(), key("create"))).unwrap(),
    )
    .unwrap();
    assert_eq!(created.polygon_key, "polygon-1");
    assert_eq!(created.area_scaled, "1600000000000000");
    let replay = update::<ApiResult<GeoPolygonRecord>>(
        &pic,
        canister,
        owner,
        "create_geo_polygon",
        encode_args((input.clone(), key("create"))).unwrap(),
    )
    .unwrap();
    assert_eq!(replay, created);
    let mut changed = input.clone();
    changed.polygon.outer[0] = point(1, 1);
    assert_eq!(
        update::<ApiResult<GeoPolygonRecord>>(
            &pic,
            canister,
            owner,
            "create_geo_polygon",
            encode_args((changed, key("create"))).unwrap()
        )
        .unwrap_err(),
        CoreError::IdempotencyConflict
    );
    let invalid = GeoPolygonInput {
        organization_id: organization_id.clone(),
        polygon_key: "bad".into(),
        polygon: GeoPolygon {
            outer: vec![
                point(0, 0),
                point(4, 4),
                point(4, 0),
                point(0, 4),
                point(0, 0),
            ],
            holes: vec![],
        },
    };
    assert!(update::<ApiResult<GeoPolygonRecord>>(
        &pic,
        canister,
        owner,
        "create_geo_polygon",
        encode_args((invalid, key("bad"))).unwrap()
    )
    .is_err());
    let contains = query::<ApiResult<GeoContainment>>(
        &pic,
        canister,
        owner,
        "geo_polygon_contains",
        encode_args((
            organization_id.clone(),
            "polygon-1".to_owned(),
            20_000_000i64,
            20_000_000i64,
        ))
        .unwrap(),
    )
    .unwrap();
    assert!(contains.contains);
    assert!(contains.covers);
    let edge = query::<ApiResult<GeoContainment>>(
        &pic,
        canister,
        owner,
        "geo_polygon_covers",
        encode_args((
            organization_id.clone(),
            "polygon-1".to_owned(),
            0i64,
            20_000_000i64,
        ))
        .unwrap(),
    )
    .unwrap();
    assert!(!edge.contains);
    assert!(edge.covers);
    let area = query::<ApiResult<String>>(
        &pic,
        canister,
        owner,
        "get_geo_polygon_area",
        encode_args((organization_id.clone(), "polygon-1".to_owned())).unwrap(),
    )
    .unwrap();
    assert_eq!(area, "1600000000000000");
    let _ = update::<ApiResult<GeoPolygonRecord>>(
        &pic,
        canister,
        owner,
        "create_geo_polygon",
        encode_args((
            GeoPolygonInput {
                organization_id: organization_id.clone(),
                polygon_key: "polygon-2".into(),
                polygon: square(),
            },
            key("polygon-2"),
        ))
        .unwrap(),
    )
    .unwrap();
    let mut polygons = Vec::new();
    let mut after = None;
    loop {
        let page = query::<ApiResult<GeoPolygonPage>>(
            &pic,
            canister,
            owner,
            "list_geo_polygons",
            encode_args((organization_id.clone(), after, Some(1u16))).unwrap(),
        )
        .unwrap();
        assert!(page.entries.len() <= 1);
        polygons.extend(page.entries.into_iter().map(|entry| entry.polygon_key));
        match page.next_after_polygon_key {
            Some(next) => after = Some(next),
            None => break,
        }
    }
    let mut unique = polygons.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), polygons.len());
    assert!(polygons.contains(&"polygon-1".to_owned()));
    assert!(polygons.contains(&"polygon-2".to_owned()));
    assert!(query::<ApiResult<GeoPolygonPage>>(
        &pic,
        canister,
        foreign,
        "list_geo_polygons",
        encode_args((organization_id.clone(), None::<String>, None::<u16>)).unwrap()
    )
    .is_err());
    let current_controller = pic.get_controllers(canister)[0];
    let controller = user(b"geo-controller");
    pic.set_controllers(canister, Some(current_controller), vec![controller])
        .unwrap();
    pic.upgrade_canister(canister, wasm(), encode_args(()).unwrap(), Some(controller))
        .unwrap();
    let persisted = query::<ApiResult<GeoPolygonRecord>>(
        &pic,
        canister,
        owner,
        "get_geo_polygon",
        encode_args((organization_id.clone(), "polygon-1".to_owned())).unwrap(),
    )
    .unwrap();
    assert_eq!(persisted, created);
    let replay_after = update::<ApiResult<GeoPolygonRecord>>(
        &pic,
        canister,
        owner,
        "create_geo_polygon",
        encode_args((input, key("create"))).unwrap(),
    )
    .unwrap();
    assert_eq!(replay_after, created);
}
