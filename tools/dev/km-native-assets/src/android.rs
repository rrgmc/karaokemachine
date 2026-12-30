//! The Android app's vector drawables, and its two sets of colors as Kotlin.

use std::collections::BTreeMap;

use crate::marks::{Fill, Mark, STROKE_WIDTH};
use crate::palette::{Color, Rgb};

/// What every drawable's name starts with, which is how this tool knows its own files in a folder
/// that it shares.
pub const PREFIX: &str = "icon_";

/// Adds the drawables under `drawable`, and the Kotlin file at `kotlin`.
pub fn write(
    files: &mut BTreeMap<String, String>,
    drawable: &str,
    kotlin: &str,
    marks: &[Mark],
    colors: &[Color],
) {
    for mark in marks {
        // A resource name takes letters, digits and `_`.
        let name = mark.name.replace('-', "_");
        files.insert(format!("{drawable}/{PREFIX}{name}.xml"), vector(mark));
    }
    files.insert(kotlin.to_owned(), palette(colors));
}

/// One mark in black. The caller tints it, as Compose's `Icon` does with the content color.
fn vector(mark: &Mark) -> String {
    let (width, height) = (&mark.width, &mark.height);
    let mut text = format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<!-- Written by `cargo km-native-assets`. Change icons.rs in km-remote-pages instead. -->
<vector xmlns:android="http://schemas.android.com/apk/res/android"
    android:width="{width}dp"
    android:height="{height}dp"
    android:viewportWidth="{width}"
    android:viewportHeight="{height}">
"#
    );
    for shape in &mark.shapes {
        text.push_str("    <path");
        let mut attribute = |name: &str, value: &str| {
            text.push_str(&format!("\n        android:{name}=\"{value}\""));
        };
        attribute("pathData", &shape.path);
        if shape.fill != Fill::None {
            attribute("fillColor", "#FF000000");
        }
        if shape.fill == Fill::EvenOdd {
            attribute("fillType", "evenOdd");
        }
        if shape.stroked {
            attribute("strokeColor", "#FF000000");
            attribute("strokeWidth", STROKE_WIDTH);
            attribute("strokeLineCap", "round");
            attribute("strokeLineJoin", "round");
        }
        text.push_str(" />\n");
    }
    text.push_str("</vector>\n");
    text
}

fn palette(colors: &[Color]) -> String {
    let mut text = String::from(
        "// Written by `cargo km-native-assets`. Change palette.rs in tools/dev/km-native-assets instead.

package com.rrgmc.karaokemachine.remotenative.theme

import androidx.compose.ui.graphics.Color

/** The app's colors, named by what they are for. */
class Palette(
",
    );
    for color in colors {
        text.push_str(&format!(
            "    /** {} */\n    val {}: Color,\n",
            color.purpose, color.name
        ));
    }
    text.push_str(")\n");
    for (set, value) in [
        ("LightPalette", (|color| color.light) as fn(&Color) -> Rgb),
        ("DarkPalette", |color| color.dark),
    ] {
        text.push_str(&format!("\nval {set} = Palette(\n"));
        for color in colors {
            let Rgb(rgb) = value(color);
            text.push_str(&format!("    {} = Color(0xFF{rgb:06X}),\n", color.name));
        }
        text.push_str(")\n");
    }
    text
}
