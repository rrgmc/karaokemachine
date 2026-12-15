//! Puts the library's mark and version information inside the Windows executable.
//!
//! The same job, the same way, as `tools/cmd/assets/km-admin/build.rs` and the machine's own; see
//! the machine's for why this is the only way Explorer and the taskbar get an icon before the
//! process starts. **The icon in the bar and the window's two icons are read back from this
//! resource**, by `km_tray::DEFAULT_ICON_ORDINAL` and `sm_webshell::with_icons`, so a build without
//! it still runs but wears Windows' default mark.
//!
//! **The machine's amber with a stack of discs**, never the machine's own `.ico`: the library and a
//! machine can run side by side on one desktop, and two identical icons are not tellable apart.
//! `FileDescription` is the program's full name, which Windows Firewall shows to somebody deciding
//! whether to let it onto the network — and a library is a program that asks.

fn main() {
    #[cfg(windows)]
    attach_resources();
}

#[cfg(windows)]
fn attach_resources() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    println!("cargo:rerun-if-changed=../../../icon/km-library.ico");

    let mut resource = winresource::WindowsResource::new();
    resource.set_icon("../../../icon/km-library.ico");
    resource.set("ProductName", "KaraokeMachine");
    resource.set("FileDescription", "KaraokeMachine Library");
    if let Err(error) = resource.compile() {
        println!("cargo:warning=could not attach the application icon: {error}");
        println!(
            "cargo:warning=km-library will build and run with Windows' default icon and no \
             version information. This needs rc.exe from the Windows SDK."
        );
    }
}
