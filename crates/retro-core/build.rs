// Compiles the tiny C shim that turns libretro's variadic `printf`-style log
// callback into a plain Rust call (stable Rust cannot define C-variadic fns).
fn main() {
    println!("cargo:rerun-if-changed=src/shim.c");
    cc::Build::new().file("src/shim.c").warnings(true).compile("retrohub_shim");
}
