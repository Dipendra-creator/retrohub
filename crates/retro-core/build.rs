// Compiles the C shim: the printf-style log callback (stable Rust cannot
// define C-variadic functions) and the crash guard around calls into cores.
fn main() {
    println!("cargo:rerun-if-changed=src/shim.c");
    let target_windows = std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|os| os == "windows");
    if target_windows && !cfg!(windows) {
        // The Windows shim uses MSVC structured exception handling, which
        // needs the MSVC toolchain. Cross-`cargo check` from macOS/Linux still
        // type-checks the Rust code; building for Windows happens on Windows.
        println!("cargo:warning=skipping shim.c: build Windows binaries on Windows (MSVC)");
        return;
    }
    cc::Build::new().file("src/shim.c").warnings(true).compile("retrohub_shim");
}
