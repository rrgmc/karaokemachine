//! Telling the operating system what a `.kmbuild` file is (`--register` and `--unregister`).
//!
//! What is written where is `sm-register`'s; this is what the Package Builder claims.

use anyhow::Result;
use sm_register::{FileType, Icon, Program};

/// The shared-mime-info definition of `.kmbuild`.
const MIME_DEFINITION: &str = "\
<?xml version=\"1.0\" encoding=\"UTF-8\"?>
<mime-info xmlns=\"http://www.freedesktop.org/standards/shared-mime-info\">
  <mime-type type=\"application/x-km-package-builder\">
    <comment>KM Package Builder file</comment>
    <glob pattern=\"*.kmbuild\"/>
  </mime-type>
</mime-info>
";

/// The desktop entry template; `sm-register` rewrites `Exec=km-package-builder` to the executable.
const DESKTOP_ENTRY: &str = "\
[Desktop Entry]
Type=Application
Name=KM Package Builder
Comment=Browse karaoke files and create song packages
Exec=km-package-builder %f
Icon=km-package-builder
Terminal=false
Categories=AudioVideo;Audio;Utility;
MimeType=application/x-km-package-builder;
";

/// This tool's icon at each size a desktop might ask for, compiled in.
const ICON_PNGS: &[(u32, &[u8])] = &[
    (
        16,
        include_bytes!("../../../../icon/km-package-builder-16.png"),
    ),
    (
        32,
        include_bytes!("../../../../icon/km-package-builder-32.png"),
    ),
    (
        48,
        include_bytes!("../../../../icon/km-package-builder-48.png"),
    ),
    (
        64,
        include_bytes!("../../../../icon/km-package-builder-64.png"),
    ),
    (
        128,
        include_bytes!("../../../../icon/km-package-builder-128.png"),
    ),
    (
        256,
        include_bytes!("../../../../icon/km-package-builder-256.png"),
    ),
];

/// The Builder, as the platform's file associations name it.
const PROGRAM: Program = Program {
    id: "km-package-builder",
    bundle: crate::APP_NAME_SHORT,
    desktop_entry: DESKTOP_ENTRY,
    mime_info: Some(("km-package-builder.xml", MIME_DEFINITION)),
    icons: &[Icon {
        name: "km-package-builder",
        pngs: ICON_PNGS,
    }],
};

/// The one type the Builder claims.
const CURATED: FileType = FileType {
    extensions: &["kmbuild"],
    prog_id: "KaraokeMachine.PackageBuilder",
    description: "KM Package Builder file",
};

/// Associates `.kmbuild` with this executable.
pub fn register() -> Result<()> {
    let exe = sm_register::register(&PROGRAM, &[CURATED])?;
    km_console::say(format!(
        "  registered  .kmbuild opens with {}",
        exe.display()
    ));
    km_console::say("  Double-click a .kmbuild file to open it.");
    Ok(())
}

/// Takes the association back off.
pub fn unregister() -> Result<()> {
    sm_register::unregister(&PROGRAM, &[CURATED])?;
    km_console::say("  unregistered  .kmbuild is no longer associated with this tool");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIME_TYPE: &str = "application/x-km-package-builder";

    #[test]
    fn the_entry_and_the_definition_agree() {
        let (_, xml) = PROGRAM.mime_info.unwrap();
        assert!(xml.contains(&format!("type=\"{MIME_TYPE}\"")));
        assert!(xml.contains(r#"<glob pattern="*.kmbuild"/>"#));
        assert!(
            PROGRAM
                .desktop_entry
                .contains(&format!("MimeType={MIME_TYPE};"))
        );
        assert!(PROGRAM.desktop_entry.contains("Exec=km-package-builder %f"));
        assert!(
            PROGRAM
                .desktop_entry
                .contains(&format!("Name={}", crate::APP_NAME_SHORT))
        );
    }
}
