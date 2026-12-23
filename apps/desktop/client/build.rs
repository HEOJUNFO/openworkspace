//! A release names its version, which is the workspace's, in `OWS_VERSION`. Any other build has the crate's.
fn main() {
    println!("cargo::rerun-if-env-changed=OWS_VERSION");
    let version = std::env::var("OWS_VERSION")
        .ok()
        .filter(|version| !version.is_empty());
    let version = version.unwrap_or_else(|| std::env::var("CARGO_PKG_VERSION").unwrap());
    println!("cargo::rustc-env=OWS_VERSION={version}");
}
