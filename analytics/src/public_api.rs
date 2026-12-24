//! The public read-only routes. The landing and the cabinet build against this JSON, so its
//! shape is a frozen contract: the wire types here are the only place that defines it.

use dioxus::server::{
	axum::{
		Json, Router,
		extract::{Path, State},
		response::{IntoResponse, Response},
		routing::get,
	},
	http::{HeaderValue, StatusCode, header},
};
use serde::Serialize;

use crate::{
	domain::{Allocation, ConstructionStatus, PublicBuilding, PublicImage},
	error::DomainError,
	store::SqliteStore,
};

/// Built here and not in `main`, so that a test can serve the routes without the MFE bundles.
pub fn router<S>(store: SqliteStore) -> Router<S> {
	Router::new()
		.route("/api/analytics/public/buildings", get(buildings))
		.route("/api/analytics/public/buildings/{slug}", get(building))
		.route("/api/analytics/public/allocations/{service}", get(allocations))
		.with_state(store)
}

async fn buildings(State(store): State<SqliteStore>) -> Response {
	match store.public_buildings(None).await {
		Ok(found) => cached(
			StatusCode::OK,
			BuildingsBody {
				buildings: found.into_iter().map(BuildingBody::from).collect(),
			},
		),
		Err(e) => failed(&e),
	}
}

async fn building(State(store): State<SqliteStore>, Path(slug): Path<String>) -> Response {
	match store.public_buildings(Some(&slug)).await {
		Ok(found) => match found.into_iter().next() {
			Some(b) => cached(StatusCode::OK, BuildingBody::from(b)),
			None => cached(StatusCode::NOT_FOUND, ErrorBody { code: "building_not_found" }),
		},
		Err(e) => failed(&e),
	}
}

async fn allocations(State(store): State<SqliteStore>, Path(service): Path<String>) -> Response {
	match store.allocations(&service).await {
		Ok(found) => cached(
			StatusCode::OK,
			AllocationsBody {
				service,
				allocations: found.into_iter().map(AllocationBody::from).collect(),
			},
		),
		Err(e) => failed(&e),
	}
}

fn cached(status: StatusCode, body: impl Serialize) -> Response {
	const CACHE: HeaderValue = HeaderValue::from_static("public, max-age=300, stale-while-revalidate=86400");
	(status, [(header::CACHE_CONTROL, CACHE)], Json(body)).into_response()
}

/// The cause stays in the log. `no-store`, or a cache would keep serving a short outage.
fn failed(e: &DomainError) -> Response {
	dioxus::logger::tracing::error!(%e, "public api: read failed");
	(
		StatusCode::INTERNAL_SERVER_ERROR,
		[(header::CACHE_CONTROL, HeaderValue::from_static("no-store"))],
		Json(ErrorBody { code: "internal_error" }),
	)
		.into_response()
}

#[derive(Serialize)]
struct ErrorBody {
	code: &'static str,
}

#[derive(Serialize)]
struct BuildingsBody {
	buildings: Vec<BuildingBody>,
}

#[derive(Serialize)]
struct BuildingBody {
	slug: String,
	name: String,
	developer: Option<String>,
	address: String,
	floors: Option<u32>,
	building_type: Option<String>,
	construction: &'static str,
	description: Vec<String>,
	as_of: jiff::civil::Date,
	images: Vec<ImageBody>,
}

impl From<PublicBuilding> for BuildingBody {
	fn from(b: PublicBuilding) -> Self {
		Self {
			slug: b.slug,
			name: b.name,
			developer: b.developer,
			address: b.address,
			floors: b.floors,
			building_type: b.building_type,
			construction: match b.construction {
				ConstructionStatus::Completed => "completed",
				ConstructionStatus::UnderConstruction => "under_construction",
			},
			description: b.description,
			as_of: b.as_of,
			images: b.images.into_iter().map(ImageBody::from).collect(),
		}
	}
}

#[derive(Serialize)]
struct ImageBody {
	id: String,
	src: String,
	kind: &'static str,
	medium: &'static str,
	alt: String,
	caption: String,
	credit: String,
	width: u32,
	height: u32,
	cover: bool,
}

impl From<PublicImage> for ImageBody {
	fn from(i: PublicImage) -> Self {
		Self {
			id: i.id,
			src: i.src,
			kind: i.kind.into(),
			medium: i.medium.into(),
			alt: i.alt,
			caption: i.caption,
			credit: i.credit,
			width: i.width,
			height: i.height,
			cover: i.cover,
		}
	}
}

#[derive(Serialize)]
struct AllocationsBody {
	service: String,
	allocations: Vec<AllocationBody>,
}

#[derive(Serialize)]
struct AllocationBody {
	building_slug: String,
	weight: String,
	as_of: jiff::civil::Date,
}

impl From<Allocation> for AllocationBody {
	fn from(a: Allocation) -> Self {
		Self {
			building_slug: a.building_slug,
			weight: a.weight.to_string(),
			as_of: a.as_of,
		}
	}
}
