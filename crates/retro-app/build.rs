// Windows: embed the app icon into retrohub.exe. (Build scripts run on the
// host, and Windows binaries are built on Windows, so `cfg(windows)` here
// means "building for Windows".)
fn main() {
    #[cfg(windows)]
    {
        let dir = std::path::Path::new("../../assets/windows");
        println!("cargo:rerun-if-changed=../../assets/windows/retrohub.rc");
        println!("cargo:rerun-if-changed=../../assets/windows/RetroHub.ico");
        embed_resource::compile(dir.join("retrohub.rc"), embed_resource::ParamsIncludeDirs([dir]))
            .manifest_optional()
            .expect("could not compile the Windows resources");
    }
}
