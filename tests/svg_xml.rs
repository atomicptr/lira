use lira::prelude::*;
use lira::svg;
use lira::xml::{self, cdata, document, element};

#[test]
fn test_inline_svg_icon() {
    let res = button()
        .child(
            svg::svg()
                .view_box("0 0 24 24")
                .attr("aria-hidden", "true")
                .child(
                    svg::circle()
                        .cx(12)
                        .cy(12)
                        .r(10)
                        .stroke("currentColor")
                        .fill("none"),
                )
                .child(svg::use_().href("#icon-check")),
        )
        .render();

    assert_eq!(
        r##"<button><svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="10" stroke="currentColor" fill="none"></circle><use href="#icon-check"></use></svg></button>"##,
        res
    );
}

#[test]
fn test_svg_camel_case_elements_and_text() {
    let res = svg::svg()
        .child(
            svg::defs().child(
                svg::linear_gradient()
                    .id("g")
                    .child(svg::stop().offset("0%").stop_color("red")),
            ),
        )
        .child(svg::text().x(0).y(10).text("a < b"))
        .standalone()
        .render();

    assert_eq!(
        r#"<?xml version="1.0" encoding="UTF-8"?><svg xmlns="http://www.w3.org/2000/svg"><defs><linearGradient id="g"><stop offset="0%" stop-color="red"></stop></linearGradient></defs><text x="0" y="10">a &lt; b</text></svg>"#,
        res
    );
}

#[test]
fn test_xml_feed() {
    let items = [("First", "<p>Hello</p>"), ("Second", "a ]]> b")];
    let res = document(
        element("rss").attr("version", "2.0").child(
            element("channel")
                .child(element("title").text("News & \"Updates\""))
                .children(items.iter().map(|&(title, body)| {
                    element("item")
                        .child(element("title").text(title))
                        .child(element("description").child(cdata(body)))
                }))
                .child(
                    element("atom:link")
                        .attr("rel", "self")
                        .attr("isPermaLink", false),
                ),
        ),
    )
    .render();

    assert_eq!(
        concat!(
            r#"<?xml version="1.0" encoding="UTF-8"?><rss version="2.0"><channel><title>News &amp; &quot;Updates&quot;</title>"#,
            r#"<item><title>First</title><description><![CDATA[<p>Hello</p>]]></description></item>"#,
            r#"<item><title>Second</title><description><![CDATA[a ]]]]><![CDATA[> b]]></description></item>"#,
            r#"<atom:link rel="self" isPermaLink="false" /></channel></rss>"#,
        ),
        res
    );
}

#[test]
fn test_xml_replaces_forbidden_characters() {
    let res = element("a")
        .attr("b", "x\0y")
        .text("1\u{1}2\t3")
        .child(cdata("\u{FFFF}"))
        .render();
    assert_eq!(
        "<a b=\"x\u{FFFD}y\">1\u{FFFD}2\t3<![CDATA[\u{FFFD}]]></a>",
        res
    );
}

#[test]
fn test_xml_escapes_whitespace_in_attributes() {
    let res = element("a")
        .attr("b", "l1\nl2\tx\r")
        .attr("skip", None::<&str>)
        .text("t1\nt2\r")
        .render();
    assert_eq!("<a b=\"l1&#10;l2&#9;x&#13;\">t1\nt2&#13;</a>", res);
}

#[test]
fn test_xml_name_validation() {
    assert!(xml::is_valid_name("dc:creator"));
    assert!(!xml::is_valid_name(":"));
    assert!(!xml::is_valid_name("a:"));
    assert!(!xml::is_valid_name("a:b:c"));
    assert!(xml::is_valid_name("_x.y-z9"));
    assert!(xml::is_valid_name("größe"));
    assert!(xml::is_valid_name("a\u{B7}\u{301}"));
    assert!(xml::is_valid_name("\u{10000}x"));
    assert!(!xml::is_valid_name("\u{B7}a"));
    assert!(!xml::is_valid_name("a\u{FFFE}"));
    assert!(!xml::is_valid_name("\u{F0000}"));
    assert!(!xml::is_valid_name(""));
    assert!(!xml::is_valid_name("9lives"));
    assert!(!xml::is_valid_name("-x"));
    assert!(!xml::is_valid_name("a b"));
    assert!(!xml::is_valid_name("a\"b"));
    assert!(!xml::is_valid_name("a>b"));
}

#[test]
#[should_panic(expected = "invalid XML name")]
fn test_xml_invalid_attribute_name_panics() {
    let name: &'static str = Box::leak("x onload".to_owned().into_boxed_str());
    let _ = element("a").attr(name, "1");
}

const SVG_OPEN: &str = concat!("<svg xmlns=\"http:/", "/www.w3.org/2000/svg\"");

#[test]
fn test_svg_foreign_object_accepts_html() {
    let res = svg::svg()
        .child(
            svg::foreign_object()
                .width(10)
                .child(div().hidden(true).text("x")),
        )
        .child(svg::text().child("t"))
        .render();
    assert_eq!(
        format!(
            "{SVG_OPEN}><foreignObject width=\"10\"><div hidden>x</div></foreignObject><text>t</text></svg>"
        ),
        res
    );
}

#[test]
fn test_svg_text_replaces_control_characters() {
    let res = svg::svg()
        .id("a\0")
        .child(svg::text().text("a\u{1}b"))
        .standalone()
        .render();
    assert_eq!(
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>{SVG_OPEN} id=\"a\u{FFFD}\"><text>a\u{FFFD}b</text></svg>"
        ),
        res
    );
}

#[test]
fn test_xml_cdata_keeps_carriage_returns() {
    let res = element("a").child(cdata("x\ry]]>z")).render();
    assert_eq!(
        "<a><![CDATA[x]]>&#13;<![CDATA[y]]]]><![CDATA[>z]]></a>",
        res
    );
}

#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "attribute `b` set more than once on <a>")]
fn test_xml_duplicate_attributes_panic_in_debug() {
    let _ = element("a").attr("b", 1).attr("b", 2).render();
}

#[test]
fn test_xml_attributes_are_case_sensitive() {
    let res = element("a").attr("b", 1).attr("B", 2).render();
    assert_eq!(r#"<a b="1" B="2" />"#, res);
}
