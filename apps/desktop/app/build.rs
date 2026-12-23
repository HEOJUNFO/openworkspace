//! The program's icon on Windows, which reads it, and what the program declares, from the program itself.
fn main() {
    println!("cargo::rerun-if-changed=icons/open-workspace.ico");
    println!("cargo::rerun-if-changed=../package/windows.manifest");
    #[cfg(windows)]
    winresource::WindowsResource::new()
        .set_icon("icons/open-workspace.ico")
        .set_manifest_file("../package/windows.manifest")
        .set("ProductName", "Open Workspace")
        .set("FileDescription", "Open Workspace")
        .compile()
        .expect("the program's resources");
}
