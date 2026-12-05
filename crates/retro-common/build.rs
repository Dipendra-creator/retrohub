//! Bakes the self-updater's read-only GitHub token into the build when one is
//! given in `RETROHUB_UPDATE_TOKEN` (CI passes the repository secret of that
//! name when it packages a release). Without it, the file is empty and the
//! app has no built-in token.

#[path = "src/scramble.rs"]
mod scramble;

fn main() {
    println!("cargo:rerun-if-env-changed=RETROHUB_UPDATE_TOKEN");
    println!("cargo:rerun-if-changed=src/scramble.rs");
    let token = std::env::var("RETROHUB_UPDATE_TOKEN").unwrap_or_default();
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR")).join("update_token.bin");
    std::fs::write(out, scramble::scramble(token.trim().as_bytes())).expect("write update_token.bin");
}
