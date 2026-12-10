//! Telling the operating system what a `.kmpkg` file is (`--register` and `--unregister`).
//!
//! What is written where is `sm-register`'s; this is what KaraokeMachine claims.

use anyhow::Result;
use sm_register::{FileType, Icon, Program};

/// The machine's icon at each size a desktop might ask for, compiled in.
const ICON_PNGS: &[(u32, &[u8])] = &[
    (16, include_bytes!("../../../../icon/icon-16.png")),
    (32, include_bytes!("../../../../icon/icon-32.png")),
    (48, include_bytes!("../../../../icon/icon-48.png")),
    (64, include_bytes!("../../../../icon/icon-64.png")),
    (128, include_bytes!("../../../../icon/icon-128.png")),
    (256, include_bytes!("../../../../icon/icon-256.png")),
    (512, include_bytes!("../../../../icon/icon-512.png")),
];

/// The badged stream-action icon, at each size a menu might ask for.
const STREAM_ICON_PNGS: &[(u32, &[u8])] = &[
    (
        16,
        include_bytes!("../../../../icon/karaokemachine-stream-16.png"),
    ),
    (
        32,
        include_bytes!("../../../../icon/karaokemachine-stream-32.png"),
    ),
    (
        48,
        include_bytes!("../../../../icon/karaokemachine-stream-48.png"),
    ),
    (
        64,
        include_bytes!("../../../../icon/karaokemachine-stream-64.png"),
    ),
    (
        128,
        include_bytes!("../../../../icon/karaokemachine-stream-128.png"),
    ),
    (
        256,
        include_bytes!("../../../../icon/karaokemachine-stream-256.png"),
    ),
];

/// The machine, as the platform's file associations name it.
const PROGRAM: Program = Program {
    id: "karaokemachine",
    bundle: "Karaoke Machine",
    desktop_entry: include_str!("../linux/karaokemachine.desktop"),
    mime_info: Some((
        "karaokemachine-package.xml",
        include_str!("../linux/karaokemachine-package.xml"),
    )),
    icons: &[
        Icon {
            name: "karaokemachine",
            pngs: ICON_PNGS,
        },
        Icon {
            name: "karaokemachine-stream",
            pngs: STREAM_ICON_PNGS,
        },
    ],
};

/// The one type the machine claims.
const PACKAGE: FileType = FileType {
    extensions: &["kmpkg"],
    prog_id: "KaraokeMachine.Package",
    description: "Karaoke song package",
};

/// Associates `.kmpkg` with this executable.
pub fn register() -> Result<()> {
    let exe = sm_register::register(&PROGRAM, &[PACKAGE])?;
    km_console::say(format!("  registered  .kmpkg opens with {}", exe.display()));
    km_console::say("  Double-click a package to install it.");
    Ok(())
}

/// Takes the association back off.
pub fn unregister() -> Result<()> {
    sm_register::unregister(&PROGRAM, &[PACKAGE])?;
    km_console::say("  unregistered  .kmpkg is no longer associated with this machine");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The desktop entry and the MIME definition name one type, and the XML comments are valid.
    #[test]
    fn the_entry_and_the_definition_agree() {
        let (_, xml) = PROGRAM.mime_info.unwrap();
        assert!(xml.contains(r#"type="application/x-km-package""#));
        assert!(xml.contains(r#"<glob pattern="*.kmpkg"/>"#));

        let mut rest = xml;
        while let Some(open) = rest.find("<!--") {
            let body = &rest[open + 4..];
            let Some(close) = body.find("-->") else {
                panic!("a comment is opened and never closed");
            };
            assert!(
                !body[..close].contains("--"),
                "a comment body may not hold `--`, and this one does: {}",
                &body[..close]
            );
            rest = &body[close + 3..];
        }

        let entry = PROGRAM.desktop_entry;
        assert!(entry.contains("MimeType=application/x-km-package;"));
        assert!(entry.contains("Exec=karaokemachine %f"));
        assert!(entry.contains("Exec=karaokemachine --stream"));
        assert!(entry.contains("StartupWMClass=karaokemachine"));
        assert!(entry.contains("Keywords=karaoke;midi;lyrics;singing;"));
    }
}
