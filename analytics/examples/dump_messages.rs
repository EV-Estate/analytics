//! Writes `messages/en/common.json` out of the dashboard's `t!` sites.
//!
//! The Rust half of `evinvest-i18n-extract`. It parses nothing: `t!` registers
//! each `(key, English)` pair with the linker, so every site that *compiles*
//! into this binary is in the catalogue whether or not it ever renders — which
//! is why nothing here is rendered.
//!
//! `tests/it/catalogue.rs` is the paired check: it fails if the committed file no
//! longer matches, which is the only thing that makes this generated file
//! trustworthy as `resolve_catalogue`'s English source.
//!
//! ```sh
//! cargo run -p analytics --example dump_messages
//! ```

use analytics as _;

fn main() {
	let catalogue = ev_lib::i18n::catalogue().unwrap_or_else(|conflicts| {
		for conflict in &conflicts {
			eprintln!("  {conflict}");
		}
		panic!("{} key(s) registered twice with different English", conflicts.len());
	});
	let path = concat!(env!("CARGO_MANIFEST_DIR"), "/messages/en/common.json");
	std::fs::write(path, analytics_core::i18n::serialise(&catalogue)).unwrap_or_else(|e| panic!("{path}: {e}"));
	println!("en: {} keys", catalogue.len());
}
