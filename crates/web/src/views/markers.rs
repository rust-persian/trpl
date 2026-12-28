//! Classes that tell the CSS what is inside the wrapper of a block.
//!
//! The CSS could find this out by itself with `:has()`, but then the browser
//! has to recalculate the styles of the whole page after small changes, and
//! long chapters become slow. So the server, which knows the HTML, says it.

/// The classes for the element around `html`. Empty when nothing is special.
///
/// - `has-heading`: the block is a heading (`<h1>` … `<h4>`),
/// - `has-h2`, `has-h3`, `has-h4`: which heading it is,
/// - `has-label`: it has a file name or a caption for the next block.
pub fn marker_classes(html: &str) -> &'static str {
    let start = html.trim_start();

    if start.starts_with("<h1") {
        "has-heading"
    } else if start.starts_with("<h2") {
        "has-heading has-h2"
    } else if start.starts_with("<h3") {
        "has-heading has-h3"
    } else if start.starts_with("<h4") {
        "has-heading has-h4"
    } else if has_label(html) {
        "has-label"
    } else {
        ""
    }
}

/// Has the block a file name or a caption?
pub fn has_label(html: &str) -> bool {
    html.contains("class=\"filename\"") || html.contains("class=\"caption\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_headings_and_labels() {
        assert_eq!(marker_classes("<h2 id=\"a\">A</h2>"), "has-heading has-h2");
        assert_eq!(
            marker_classes("<p><span class=\"filename\">a.rs</span></p>"),
            "has-label"
        );
        assert_eq!(marker_classes("<p>text</p>"), "");
    }
}
