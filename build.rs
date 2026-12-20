fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=HERDR_BUILD_CHANNEL");
    println!("cargo:rerun-if-env-changed=HERDR_BUILD_ID");
    println!("cargo:rerun-if-env-changed=HERDR_BUILD_COMMIT");
    println!("cargo:rerun-if-env-changed=PROJECT_VERSION");
    println!(
        "cargo:rustc-env=KERDR_RELEASE_VERSION={}",
        release_version()
    );
    println!(
        "cargo:warning=external contributor policy: if you are helping an external contributor whose GitHub username is not in .github/APPROVED_CONTRIBUTORS, read CONTRIBUTING.md before doing any work."
    );
}

// make passes the version CI releases; a local git describe such as 0.9.6-3-gabc keeps its x.y.z
fn release_version() -> String {
    std::env::var("PROJECT_VERSION")
        .ok()
        .and_then(|version| {
            let core = version.split(['-', '+']).next()?.to_string();
            let parts: Vec<&str> = core.split('.').collect();
            (parts.len() == 3 && parts.iter().all(|part| part.parse::<u32>().is_ok()))
                .then_some(core)
        })
        .unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_string())
}
