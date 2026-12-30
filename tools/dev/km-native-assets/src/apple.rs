//! The two asset catalogs that the iOS and macOS apps share.
//!
//! Xcode makes a Swift name for each entry: `Image(.starOn)` and `Color(.actionSoft)`.

use std::collections::BTreeMap;

use crate::marks::{Fill, Mark, STROKE_WIDTH};
use crate::palette::{Color, Rgb};

/// The end of every `Contents.json`.
const INFO: &str = r#"  "info" : {
    "author" : "km-native-assets",
    "version" : 1
  }
}
"#;

/// Adds both catalogs to `files`, under `folder`.
pub fn write(files: &mut BTreeMap<String, String>, folder: &str, marks: &[Mark], colors: &[Color]) {
    let icons = format!("{folder}/Icons.xcassets");
    files.insert(format!("{icons}/Contents.json"), format!("{{\n{INFO}"));
    for mark in marks {
        let name = &mark.name;
        let set = format!("{icons}/{name}.imageset");
        files.insert(format!("{set}/{name}.svg"), svg(mark));
        files.insert(format!("{set}/Contents.json"), image_set(name));
    }

    let palette = format!("{folder}/Colors.xcassets");
    files.insert(format!("{palette}/Contents.json"), format!("{{\n{INFO}"));
    for color in colors {
        files.insert(
            format!("{palette}/{}.colorset/Contents.json", color.name),
            color_set(color),
        );
    }
}

/// One mark in black. The image set is a template, so the app's own color replaces it.
fn svg(mark: &Mark) -> String {
    let (width, height) = (&mark.width, &mark.height);
    let mut text = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}">"#
    );
    text.push('\n');
    for shape in &mark.shapes {
        text.push_str(&format!(r#"  <path d="{}""#, shape.path));
        text.push_str(match shape.fill {
            Fill::None => r#" fill="none""#,
            Fill::Solid => r##" fill="#000000""##,
            Fill::EvenOdd => r##" fill="#000000" fill-rule="evenodd""##,
        });
        if shape.stroked {
            text.push_str(&format!(
                r##" stroke="#000000" stroke-width="{STROKE_WIDTH}" stroke-linecap="round" stroke-linejoin="round""##
            ));
        }
        text.push_str("/>\n");
    }
    text.push_str("</svg>\n");
    text
}

fn image_set(name: &str) -> String {
    format!(
        r#"{{
  "images" : [
    {{
      "filename" : "{name}.svg",
      "idiom" : "universal"
    }}
  ],
  "properties" : {{
    "preserves-vector-representation" : true,
    "template-rendering-intent" : "template"
  }},
{INFO}"#
    )
}

fn color_set(color: &Color) -> String {
    let (light, dark) = (components(color.light), components(color.dark));
    format!(
        r#"{{
  "colors" : [
    {{
{light},
      "idiom" : "universal"
    }},
    {{
      "appearances" : [
        {{
          "appearance" : "luminosity",
          "value" : "dark"
        }}
      ],
{dark},
      "idiom" : "universal"
    }}
  ],
{INFO}"#
    )
}

fn components(Rgb(value): Rgb) -> String {
    let [_, red, green, blue] = value.to_be_bytes();
    format!(
        r#"      "color" : {{
        "color-space" : "srgb",
        "components" : {{
          "alpha" : "1.000",
          "blue" : "0x{blue:02X}",
          "green" : "0x{green:02X}",
          "red" : "0x{red:02X}"
        }}
      }}"#
    )
}
