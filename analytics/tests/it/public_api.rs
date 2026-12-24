//! The public routes over real HTTP, against a real SQLite file. The contract is frozen, so
//! the key sets are compared exactly: a new field must fail here first.

use std::{
	collections::BTreeSet,
	path::{Path, PathBuf},
};

use analytics::{
	public_api,
	store::{BuildingRepository as _, SqliteStore, seed},
};
use serde_json::{Value, json};
use sqlx::SqlitePool;

const CACHE: &str = "public, max-age=300, stale-while-revalidate=86400";
const SLUGS: [&str; 7] = ["tms", "q1", "melody", "triton", "calla", "ecolife", "vina2"];

struct TempDb {
	dir: PathBuf,
}

impl TempDb {
	fn new() -> Self {
		Self {
			dir: std::env::temp_dir().join(format!("analytics-public-{}", uuid::Uuid::new_v4())),
		}
	}

	fn path(&self) -> PathBuf {
		self.dir.join("app.db")
	}

	async fn open(&self) -> SqliteStore {
		SqliteStore::open(&self.path()).await.expect("open store")
	}

	async fn seeded(&self) -> SqliteStore {
		let store = self.open().await;
		seed(&store).await.expect("seed");
		store
	}

	/// Raw access, for rows that the store has no way to write.
	async fn pool(&self) -> SqlitePool {
		std::fs::create_dir_all(&self.dir).expect("create db dir");
		let opts = sqlx::sqlite::SqliteConnectOptions::new().filename(self.path()).create_if_missing(true);
		// One connection: `ATTACH` is per connection.
		sqlx::sqlite::SqlitePoolOptions::new().max_connections(1).connect_with(opts).await.expect("open raw pool")
	}
}

impl Drop for TempDb {
	fn drop(&mut self) {
		// Best effort: a leftover temp dir must not mask the test's own failure.
		let _ = std::fs::remove_dir_all(&self.dir);
	}
}

struct Reply {
	status: u16,
	cache: String,
	body: Value,
}

/// Runs `check` against a live server. The server lives in the same future, so it stops with
/// the check, and its own failure fails the test.
async fn serving(store: SqliteStore, check: impl AsyncFnOnce(&str)) {
	use dioxus::server::axum;
	let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("bind");
	let base = format!("http://{}/api/analytics/public", listener.local_addr().expect("local addr"));
	tokio::select! {
		served = async { axum::serve(listener, public_api::router::<()>(store)).await } => panic!("the server stopped: {served:?}"),
		() = check(&base) => {}
	}
}

async fn get(base: &str, path: &str) -> Reply {
	let resp = reqwest::get(format!("{base}{path}")).await.expect("request");
	Reply {
		status: resp.status().as_u16(),
		cache: resp.headers()["cache-control"].to_str().expect("ascii header").to_owned(),
		body: resp.json().await.expect("json body"),
	}
}

fn keys(v: &Value) -> BTreeSet<&str> {
	v.as_object().expect("object").keys().map(String::as_str).collect()
}

fn slugs(body: &Value) -> Vec<&str> {
	body["buildings"].as_array().expect("array").iter().map(|b| b["slug"].as_str().expect("slug")).collect()
}

fn images(body: &Value) -> impl Iterator<Item = (&str, &Value)> {
	body["buildings"]
		.as_array()
		.expect("array")
		.iter()
		.flat_map(|b| b["images"].as_array().expect("images").iter().map(|i| (b["slug"].as_str().expect("slug"), i)))
}

#[tokio::test]
async fn lists_the_seven_buildings_in_order_with_exactly_the_contract_keys() {
	let db = TempDb::new();
	serving(db.seeded().await, async |base| {
		let reply = get(base, "/buildings").await;

		assert_eq!(reply.status, 200);
		assert_eq!(reply.cache, CACHE);
		assert_eq!(keys(&reply.body), BTreeSet::from(["buildings"]));
		assert_eq!(slugs(&reply.body), SLUGS);
		for b in reply.body["buildings"].as_array().expect("array") {
			assert_eq!(
				keys(b),
				BTreeSet::from([
					"slug", "name", "developer", "address", "floors", "building_type", "construction", "description", "as_of", "images"
				])
			);
			let slug = b["slug"].as_str().expect("slug");
			assert_eq!(get(base, &format!("/buildings/{slug}")).await.body, *b, "the single route must return the listed building");
		}
		for (slug, image) in images(&reply.body) {
			assert_eq!(
				keys(image),
				BTreeSet::from(["id", "src", "kind", "medium", "alt", "caption", "credit", "width", "height", "cover"]),
				"{slug}"
			);
		}
	})
	.await;
}

#[tokio::test]
async fn returns_one_building() {
	let db = TempDb::new();
	serving(db.seeded().await, async |base| {
		let reply = get(base, "/buildings/tms").await;

		assert_eq!(reply.status, 200);
		assert_eq!(reply.cache, CACHE);
		assert_eq!(
			reply.body,
			json!({
				"slug": "tms",
				"name": "TMS Luxury Hotel & Residence",
				"developer": "TMS Group",
				"address": "28 Nguyễn Huệ, Quy Nhơn",
				"floors": 42,
				"building_type": "Hotel and tourist apartments",
				"construction": "completed",
				"description": [
					"A 42-floor beachfront tower at 28 Nguyễn Huệ, about 240 m from the city beach.",
					"Floors 4 to 28 hold apartments. The five-star rooms on floors 29 to 41 are run as the Grand Hyams Hotel, and there is a sky bar at the top.",
					"Construction started in 2017, and the building has operated since 2022. Ownership certificates are still being issued."
				],
				"as_of": "2026-06-23",
				"images": [{
					"id": "aerial",
					"src": "/mfe/analytics/seed/tms/building.jpg",
					"kind": "photo",
					"medium": "photo",
					"alt": "Night aerial photo of Quy Nhơn. The TMS tower is lit red and stands behind the city beach, with a lagoon and hills beyond.",
					"caption": "The city at night, with the lit tower behind the beach.",
					"credit": "Image: developer’s materials",
					"width": 1024,
					"height": 720,
					"cover": true
				}]
			})
		);

		// The nullable facts stay in the body as null, and construction follows the property.
		let q1 = get(base, "/buildings/q1").await.body;
		assert_eq!(q1["floors"], Value::Null);
		assert_eq!(q1["construction"], "under_construction");
		assert_eq!(get(base, "/buildings/triton").await.body["building_type"], Value::Null);
	})
	.await;
}

#[tokio::test]
async fn unknown_building_is_a_404_with_a_stable_code() {
	let db = TempDb::new();
	serving(db.seeded().await, async |base| {
		let reply = get(base, "/buildings/nope").await;

		assert_eq!(reply.status, 404);
		assert_eq!(reply.cache, CACHE);
		assert_eq!(reply.body, json!({ "code": "building_not_found" }));
	})
	.await;
}

/// The key sets above stop a new field; this stops internal data inside an allowed one.
#[tokio::test]
async fn nothing_internal_is_in_any_value() {
	let db = TempDb::new();
	let store = db.seeded().await;
	let properties = store.list(None).await.expect("list");
	serving(store, async |base| {
		let body = get(base, "/buildings").await.body.to_string();

		assert_eq!(properties.len(), 7);
		for p in &properties {
			let id = p.id.raw().to_string();
			let secrets = [
				Some(id.as_str()),
				Some(p.place.as_str()),
				Some(p.research_url.as_str()),
				p.terms.as_deref(),
				p.additional_reasoning.as_deref(),
			];
			for secret in secrets.into_iter().flatten() {
				assert!(!body.contains(secret), "{} leaks {secret:?}", p.name);
			}
		}
		for money in ["$", "%", "VND", "tỷ", "triệu", "tr/m²", "http://", "https://"] {
			assert!(!body.contains(money), "the body contains {money:?}");
		}
		let words: BTreeSet<String> = body.split(|c: char| !c.is_alphanumeric()).map(str::to_lowercase).collect();
		for word in [
			"lot", "lots", "price", "prices", "yield", "yields", "appreciation", "deal", "deals", "equity", "debt", "loan", "loans", "lender", "terms", "reasoning", "state", "purchased",
			"purchasing", "interesting", "research",
		] {
			assert!(!words.contains(word), "the body contains the word {word:?}");
		}
	})
	.await;
}

#[tokio::test]
async fn images_are_real_cleared_files_with_their_true_size() {
	let db = TempDb::new();
	serving(db.seeded().await, async |base| {
		let body = get(base, "/buildings").await.body;

		// The two `building.png` files are adverts: one shows prices, the other a phone number.
		for excluded in ["triton/floorplan.jpg", "triton/location.jpg", "ecolife/building.png", "vina2_panorama/building.png"] {
			assert!(images(&body).all(|(_, i)| !i["src"].as_str().expect("src").ends_with(excluded)), "{excluded} is listed");
		}

		let seed_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/seed");
		for (slug, image) in images(&body) {
			let src = image["src"].as_str().expect("src");
			let file = src.strip_prefix("/mfe/analytics/seed/").unwrap_or_else(|| panic!("{src} is outside the served folder"));
			let bytes = std::fs::read(seed_dir.join(file)).unwrap_or_else(|e| panic!("{slug}: {src}: {e}"));
			assert_eq!((image["width"].clone(), image["height"].clone()), pixel_size(&bytes), "{src}");
		}

		let covers: Vec<&str> = images(&body).filter(|(_, i)| i["cover"] == true).map(|(slug, _)| slug).collect();
		assert_eq!(covers, ["tms", "q1", "melody", "calla", "ecolife", "vina2"], "one cover each, and none for triton");

		let medium = |slug: &str, id: &str| images(&body).find(|(s, i)| *s == slug && i["id"] == id).map(|(_, i)| i["medium"].clone());
		assert_eq!(medium("vina2", "street"), Some(json!("render")), "a render must not pass for a photo");
		assert_eq!(medium("triton", "interior"), Some(json!("ai")));
	})
	.await;
}

/// Width and height from a PNG or JPEG header.
fn pixel_size(bytes: &[u8]) -> (Value, Value) {
	if bytes.starts_with(b"\x89PNG") {
		let int = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().expect("4 bytes"));
		return (json!(int(16)), json!(int(20)));
	}
	assert!(bytes.starts_with(&[0xff, 0xd8]), "neither PNG nor JPEG");
	let int = |at: usize| u16::from_be_bytes([bytes[at], bytes[at + 1]]);
	// SOF0..SOF15 hold the size; C4, C8 and CC share the range but are other segments.
	let is_size = |marker: u8| matches!(marker, 0xc0..=0xcf) && !matches!(marker, 0xc4 | 0xc8 | 0xcc);
	let mut at = 2;
	while !is_size(bytes[at + 1]) {
		assert_eq!(bytes[at], 0xff, "JPEG segment marker");
		at += 2 + usize::from(int(at + 2));
	}
	(json!(int(at + 7)), json!(int(at + 5)))
}

#[tokio::test]
async fn unknown_service_has_no_allocations() {
	let db = TempDb::new();
	serving(db.seeded().await, async |base| {
		let reply = get(base, "/allocations/no-such-fund").await;

		assert_eq!(reply.status, 200);
		assert_eq!(reply.cache, CACHE);
		assert_eq!(reply.body, json!({ "service": "no-such-fund", "allocations": [] }));
	})
	.await;
}

#[tokio::test]
async fn the_migration_invents_no_weights() {
	let db = TempDb::new();
	db.seeded().await;
	let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM allocation_buildings").fetch_one(&db.pool().await).await.expect("count");
	assert_eq!(rows, 0);
}

#[tokio::test]
async fn weights_are_four_place_fractions_that_never_exceed_the_fund() {
	let db = TempDb::new();
	serving(db.seeded().await, async |base| {
		let raw = db.pool().await;
		let allocate = async |slug: &str, bps: u32| {
			sqlx::query("INSERT INTO allocation_buildings (service, building_slug, weight_bps, as_of) VALUES ('fund', ?, ?, '2026-12-24')")
				.bind(slug)
				.bind(bps)
				.execute(&raw)
				.await
		};

		allocate("vina2", 5).await.expect("insert");
		allocate("tms", 2500).await.expect("insert");
		let reply = get(base, "/allocations/fund").await;
		assert_eq!(
			reply.body,
			json!({ "service": "fund", "allocations": [
				{ "building_slug": "tms", "weight": "0.2500", "as_of": "2026-12-24" },
				{ "building_slug": "vina2", "weight": "0.0005", "as_of": "2026-12-24" }
			] })
		);

		assert!(allocate("q1", 10_001).await.is_err(), "one weight above the whole fund must not be stored");
		allocate("q1", 7496).await.expect("insert");
		let over = get(base, "/allocations/fund").await;
		assert_eq!(over.status, 500);
		assert_eq!(over.cache, "no-store");
		assert_eq!(over.body, json!({ "code": "internal_error" }));
	})
	.await;
}

#[tokio::test]
async fn a_fresh_database_lists_nothing_until_its_properties_exist() {
	let db = TempDb::new();
	let store = db.open().await;
	serving(store.clone(), async |base| {
		assert_eq!(get(base, "/buildings").await.body, json!({ "buildings": [] }));
		assert_eq!(get(base, "/buildings/tms").await.status, 404);

		seed(&store).await.expect("seed");
		assert_eq!(slugs(&get(base, "/buildings").await.body), SLUGS);

		let raw = db.pool().await;
		for sql in [
			"DELETE FROM property_files WHERE property_id = 'c19bded1-1a13-49ad-a0f0-549b2aec2d0e'",
			"DELETE FROM properties WHERE id = 'c19bded1-1a13-49ad-a0f0-549b2aec2d0e'",
		] {
			sqlx::query(sql).execute(&raw).await.expect("delete");
		}
		assert_eq!(slugs(&get(base, "/buildings").await.body), SLUGS[1..], "a building without its property is skipped");
		assert_eq!(get(base, "/buildings/tms").await.status, 404);
	})
	.await;
}

/// Prod's case: the data is older than the migration, and nothing ever seeds it again.
#[tokio::test]
async fn a_database_seeded_before_the_migration_gets_the_public_rows() {
	let donor = TempDb::new();
	donor.seeded().await;

	let db = TempDb::new();
	let raw = db.pool().await;
	sqlx::migrate!().run_to(2, &raw).await.expect("migrate to the schema before 0003");
	sqlx::query("ATTACH DATABASE ? AS donor")
		.bind(donor.path().display().to_string())
		.execute(&raw)
		.await
		.expect("attach");
	for sql in [
		"INSERT INTO developers SELECT * FROM donor.developers",
		"INSERT INTO properties SELECT * FROM donor.properties",
		"INSERT INTO property_files SELECT * FROM donor.property_files",
	] {
		sqlx::query(sql).execute(&raw).await.expect("copy the seed");
	}
	let docs = "SELECT id || doc FROM properties ORDER BY id";
	let before: Vec<String> = sqlx::query_scalar(docs).fetch_all(&raw).await.expect("docs");
	raw.close().await;

	let store = db.open().await;
	serving(store, async |base| {
		assert_eq!(slugs(&get(base, "/buildings").await.body), SLUGS);
		let after: Vec<String> = sqlx::query_scalar(docs).fetch_all(&db.pool().await).await.expect("docs");
		assert_eq!(before, after, "the migration must not touch the properties");
	})
	.await;
}
