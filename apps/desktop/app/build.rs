//! The program's icon and name on Windows, which reads them from the program itself. What the program declares to the
//! system, such as how it scales, comes with GPUI.
fn main() {
    println!("cargo::rerun-if-changed=icons/open-workspace.ico");
    #[cfg(windows)]
    winresource::WindowsResource::new()
        .set_icon("icons/open-workspace.ico")
        .set("ProductName", "Open Workspace")
        .set("FileDescription", "Open Workspace")
        .compile()
        .expect("the program's resources");
}
