//! The remote's marks, read out of `km-remote-pages/src/icons.rs`.
//!
//! The file is read as text, because its module is private to the web pages and holds constants with
//! no list of them. The reader knows only the SVG that the marks use. **Anything else is an error and
//! never skipped**, so a new element or attribute cannot be missing from an app without notice.

/// The width of every stroke, in the mark's own units. `.icon` in `app.css` has the same value.
pub const STROKE_WIDTH: &str = "2.2";

/// One mark: its name, its box and what is drawn in it.
#[derive(Debug, PartialEq, Eq)]
pub struct Mark {
    /// The constant's name in lower case, with `-` between words.
    pub name: String,
    /// The width of the view box, which always starts at 0.
    pub width: String,
    /// The height of the view box.
    pub height: String,
    /// The shapes, in the order they are drawn.
    pub shapes: Vec<Shape>,
}

/// One shape, as a path. A circle is written as two arcs, because Android draws paths only.
#[derive(Debug, PartialEq, Eq)]
pub struct Shape {
    /// The path data, which SVG and Android read alike.
    pub path: String,
    /// How the inside is painted.
    pub fill: Fill,
    /// Whether the outline is painted, with round caps and joins.
    pub stroked: bool,
}

/// How the inside of a shape is painted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fill {
    /// Not at all.
    None,
    /// Everything inside the outline.
    Solid,
    /// With the holes that SVG's `evenodd` rule leaves.
    EvenOdd,
}

/// Every mark in the text of `icons.rs`, in its order.
///
/// # Errors
///
/// When a constant holds something this cannot turn into paths. The message names the constant.
pub fn read(source: &str) -> Result<Vec<Mark>, String> {
    let macro_box = between(source, "viewBox=\"", "\"").ok_or("icons.rs has no viewBox")?;
    let marks = source
        .split("\npub const ")
        .skip(1)
        .map(|item| {
            let name = item.split(':').next().unwrap_or_default().trim();
            let name = name.to_lowercase().replace('_', "-");
            let body =
                between(item, "r#\"", "\"#").ok_or_else(|| format!("{name}: no raw string"))?;
            // The macro's own `<svg>` element, whose class strokes everything inside it.
            let svg = if item.contains("icon!(") {
                format!(r#"<svg class="icon" viewBox="{macro_box}">{body}</svg>"#)
            } else {
                body.to_owned()
            };
            mark(&name, &svg).map_err(|fault| format!("{name}: {fault}"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    if marks.is_empty() {
        return Err("icons.rs has no marks".into());
    }
    Ok(marks)
}

/// How the shapes inside an element are painted, which SVG inherits from element to element.
#[derive(Clone, Copy)]
struct Paint {
    filled: bool,
    stroked: bool,
}

/// Reads one `<svg>` element.
fn mark(name: &str, svg: &str) -> Result<Mark, String> {
    let mut size = None;
    let mut shapes = Vec::new();
    // The paint of each element that is still open.
    let mut open: Vec<Paint> = Vec::new();

    let mut rest = svg.trim();
    while !rest.is_empty() {
        let (tag, after) = rest
            .strip_prefix('<')
            .and_then(|tag| tag.split_once('>'))
            .ok_or_else(|| format!("text between the elements: `{rest}`"))?;
        rest = after.trim_start();
        if tag.starts_with('/') {
            open.pop().ok_or_else(|| format!("nothing for <{tag}>"))?;
            continue;
        }
        let closed = tag.ends_with('/');
        let (element, attributes) = attributes(tag.trim_end_matches('/'))?;

        let mut paint = open.last().copied().unwrap_or(Paint {
            filled: false,
            stroked: false,
        });
        let mut even_odd = false;
        let mut path = None;
        let (mut cx, mut cy, mut r) = (None, None, None);
        for (key, value) in attributes {
            match (element, key) {
                ("svg", "aria-hidden" | "focusable") => {}
                ("svg", "viewBox") => {
                    let parts: Vec<&str> = value.split_whitespace().collect();
                    let ["0", "0", width, height] = parts[..] else {
                        return Err(format!("a view box that does not start at 0: `{value}`"));
                    };
                    size = Some((width.to_owned(), height.to_owned()));
                }
                (_, "class") => match value {
                    "icon" => paint.stroked = true,
                    "icon-fill" => paint.filled = true,
                    "yt-icon" => {}
                    _ => return Err(format!("the class `{value}` is not known")),
                },
                (_, "fill") if value == "currentColor" => paint.filled = true,
                ("path", "fill-rule") if value == "evenodd" => even_odd = true,
                ("path", "d") => path = Some(value.to_owned()),
                ("circle", "cx") => cx = Some(number(value)?),
                ("circle", "cy") => cy = Some(number(value)?),
                ("circle", "r") => r = Some(number(value)?),
                _ => return Err(format!("`{key}=\"{value}\"` on <{element}> is not known")),
            }
        }

        match element {
            "svg" | "g" => {}
            "path" if path.is_some() => {}
            "circle" => match (cx, cy, r) {
                (Some(cx), Some(cy), Some(r)) => path = Some(circle(cx, cy, r)),
                _ => return Err("a circle with no cx, cy or r".into()),
            },
            _ => return Err(format!("<{element}> is not known")),
        }
        if let Some(path) = path {
            if !paint.filled && !paint.stroked {
                return Err(format!("nothing paints `{path}`"));
            }
            shapes.push(Shape {
                path,
                fill: match (paint.filled, even_odd) {
                    (false, _) => Fill::None,
                    (true, false) => Fill::Solid,
                    (true, true) => Fill::EvenOdd,
                },
                stroked: paint.stroked,
            });
        }
        if !closed {
            open.push(paint);
        }
    }

    let (width, height) = size.ok_or("no viewBox")?;
    if !open.is_empty() || shapes.is_empty() {
        return Err("an element is not closed, or nothing is drawn".into());
    }
    Ok(Mark {
        name: name.to_owned(),
        width,
        height,
        shapes,
    })
}

/// Each attribute of one element, with its value.
type Attributes<'a> = Vec<(&'a str, &'a str)>;

/// The element's name and its attributes, from what stands between `<` and `>`.
fn attributes(tag: &str) -> Result<(&str, Attributes<'_>), String> {
    let (element, mut rest) = tag.split_once(' ').unwrap_or((tag, ""));
    let mut found = Vec::new();
    rest = rest.trim();
    while !rest.is_empty() {
        let (key, after) = rest
            .split_once("=\"")
            .ok_or_else(|| format!("an attribute with no value in <{tag}>"))?;
        let (value, after) = after
            .split_once('"')
            .ok_or_else(|| format!("a value with no end in <{tag}>"))?;
        found.push((key, value));
        rest = after.trim_start();
    }
    Ok((element, found))
}

/// A circle as two half turns, from its left edge and back.
fn circle(cx: f64, cy: f64, r: f64) -> String {
    let (left, r, turn) = (short(cx - r), short(r), short(2.0 * r));
    let cy = short(cy);
    format!("M{left} {cy}a{r} {r} 0 1 0 {turn} 0a{r} {r} 0 1 0 -{turn} 0z")
}

fn number(value: &str) -> Result<f64, String> {
    value
        .parse()
        .map_err(|_| format!("`{value}` is not a number"))
}

/// A number with at most three decimals and no zeros at its end.
fn short(value: f64) -> String {
    let text = format!("{value:.3}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

fn between<'a>(text: &'a str, start: &str, end: &str) -> Option<&'a str> {
    let (_, after) = text.split_once(start)?;
    after.split_once(end).map(|(inside, _)| inside)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MACRO: &str = "viewBox=\"0 0 24 24\"\n";

    fn one(body: &str) -> Result<Mark, String> {
        let source = format!("{MACRO}\npub const THE_MARK: &str = icon!(\"m\", r#\"{body}\"#);\n");
        read(&source).map(|mut marks| marks.remove(0))
    }

    #[test]
    fn a_mark_is_stroked_and_a_filled_one_is_stroked_as_well() {
        let mark = one(r#"<path d="M1 1h2"/><path class="icon-fill" d="M2 2h2v2z"/>"#).unwrap();
        assert_eq!(mark.name, "the-mark");
        assert_eq!((mark.width.as_str(), mark.height.as_str()), ("24", "24"));
        let paint: Vec<_> = mark.shapes.iter().map(|s| (s.fill, s.stroked)).collect();
        assert_eq!(paint, [(Fill::None, true), (Fill::Solid, true)]);
    }

    #[test]
    fn a_group_paints_what_is_inside_it_and_nothing_after_it() {
        let mark = one(
            r#"<g class="icon-fill"><circle cx="5" cy="12" r="2.5"/></g><circle cx="5" cy="12" r="2"/>"#,
        )
        .unwrap();
        assert_eq!(mark.shapes[0].fill, Fill::Solid);
        assert_eq!(
            mark.shapes[0].path,
            "M2.5 12a2.5 2.5 0 1 0 5 0a2.5 2.5 0 1 0 -5 0z"
        );
        assert_eq!(mark.shapes[1].fill, Fill::None);
    }

    #[test]
    fn a_whole_svg_keeps_its_own_box_its_holes_and_has_no_stroke() {
        let source = format!(
            "{MACRO}\npub const Y: &str = r#\"<svg class=\"yt-icon\" viewBox=\"0 0 24 17\">\
             <path fill=\"currentColor\" fill-rule=\"evenodd\" d=\"M0 0h1v1z\"/></svg>\"#;"
        );
        let mark = read(&source).unwrap().remove(0);
        assert_eq!(mark.height, "17");
        assert_eq!(mark.shapes[0].fill, Fill::EvenOdd);
        assert!(!mark.shapes[0].stroked);
    }

    #[test]
    fn what_is_not_known_is_refused() {
        for body in [
            r#"<rect x="1"/>"#,
            r#"<g transform="scale(2)"><path d="M1 1h1"/></g>"#,
            r#"<path stroke-width="3" d="M1 1h1"/>"#,
            r#"<path class="other" d="M1 1h1"/>"#,
            r#"<path class="icon-fill"/>"#,
            "words",
            "",
        ] {
            let fault = one(body).unwrap_err();
            assert!(fault.starts_with("the-mark: "), "{body}: {fault}");
        }
    }

    #[test]
    fn every_constant_in_icons_rs_is_a_mark() {
        let source = crate::source(crate::ICONS).unwrap();
        let marks = read(&source).unwrap();
        assert_eq!(marks.len(), source.matches("&str =").count());
    }

    /// The marks are drawn with the stroke that the web page gives them.
    #[test]
    fn the_stroke_is_the_stylesheets() {
        let css = crate::source(crate::STYLES).unwrap();
        let rule = between(&css, "\n.icon {", "}").unwrap();
        for line in [
            "fill: none;",
            "stroke: currentColor;",
            &format!("stroke-width: {STROKE_WIDTH};"),
            "stroke-linecap: round;",
            "stroke-linejoin: round;",
        ] {
            assert!(rule.contains(line), "`.icon` in app.css has no `{line}`");
        }
    }
}
