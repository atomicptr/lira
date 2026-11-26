use lira::prelude::*;

#[test]
fn test_div() {
    let res = div()
        .class("my-favorite-class")
        .text("Hello, World!")
        .render();

    assert_eq!("<div class=\"my-favorite-class\">Hello, World!</div>", res);
}

#[test]
fn test_html_document() {
    let res = html()
        .lang("en")
        .child(
            head()
                .child(title().text("My HTML Page"))
                .child(link().rel(Rel::Stylesheet).href("/app.css")),
        )
        .child(
            body()
                .id("body")
                .child(div().text("Best Page"))
                .child(img().src("/icon.png")),
        )
        .render();

    assert_eq!(
        "<!DOCTYPE html><html lang=\"en\"><head><title>My HTML Page</title><link rel=\"stylesheet\" href=\"/app.css\" /></head><body id=\"body\"><div>Best Page</div><img src=\"/icon.png\" /></body></html>",
        res
    )
}

#[test]
fn test_self_closing_tags() {
    let res = img()
        .src("https://example.com/image.png")
        .class("img w-full")
        .render();
    assert_eq!(
        "<img src=\"https://example.com/image.png\" class=\"img w-full\" />",
        res
    );
}

#[test]
fn test_flags() {
    let res = div().attr("x-my-cool-flag", true).spellcheck(true).render();
    assert_eq!("<div x-my-cool-flag spellcheck=\"true\"></div>", res);
}

#[test]
fn test_data_attributes() {
    let res = div().data("name", "lira").data("lang", "Rust").render();
    assert_eq!("<div data-name=\"lira\" data-lang=\"Rust\"></div>", res);
}

#[test]
fn test_empty_class_and_id() {
    let res = div().class("").id("").render();
    assert_eq!("<div id=\"\"></div>", res);
}

#[test]
fn test_text_html_injection() {
    let res = div().text("<script>alert('xss')</script>").render();
    assert_eq!(
        "<div>&lt;script&gt;alert(&#39;xss&#39;)&lt;/script&gt;</div>",
        res
    );
}

#[test]
fn test_text_html_injection_with_raw() {
    let res = div()
        .raw("<script>alert('this time its fine')</script>")
        .render();

    assert_eq!(
        "<div><script>alert('this time its fine')</script></div>",
        res
    );
}

#[test]
fn test_attribute_html_injection() {
    let res = div()
        .attr("title", "\" onmouseover=\"alert('xss')")
        .render();
    assert_eq!(
        "<div title=\"&quot; onmouseover=&quot;alert(&#39;xss&#39;)\"></div>",
        res
    );
}

#[test]
fn test_data_attribute_injection() {
    let res = div().data("evil", "><img src=x onerror=alert(1)>").render();

    assert_eq!(
        "<div data-evil=\"&gt;&lt;img src=x onerror=alert(1)&gt;\"></div>",
        res
    );
}

#[test]
fn test_empty_document() {
    let res = html().render();
    assert_eq!("<!DOCTYPE html><html></html>", res);
}

#[test]
fn test_weird_unicode_in_text() {
    let res = div().text("💩 < 𝛑 & \"quotes\"").render();
    assert_eq!("<div>💩 &lt; 𝛑 &amp; &quot;quotes&quot;</div>", res);
}

#[test]
fn test_closed_node_appends_correctly() {
    // text() after child() should append inside <div>...</div>
    let res = div().child(span().text("one")).text("two").render();

    assert_eq!("<div><span>one</span>two</div>", res);
}

#[test]
fn test_open_child_close_behavior() {
    let res = div().child(span()).render();
    assert_eq!("<div><span></span></div>", res);
}

#[test]
fn test_attribute_value_escaping() {
    let res = div().attr("title", "5 > 3 & 2 < 4").render();
    assert_eq!("<div title=\"5 &gt; 3 &amp; 2 &lt; 4\"></div>", res);
}

#[test]
fn test_void_node_has_no_closing_tag() {
    let res = img().render();
    assert!(!res.contains("</img>"));
}

#[test]
fn test_weird_attribute_name() {
    let res = div().attr("😎cool", "<bad>").render();
    assert_eq!("<div 😎cool=\"&lt;bad&gt;\"></div>", res);
}

#[test]
fn test_global_boolean_attributes() {
    let res = div()
        .draggable(true)
        .autofocus(true)
        .contenteditable(false)
        .hidden(true)
        .inert(false)
        .translate(Translate::No)
        .render();
    assert_eq!(
        "<div draggable=\"true\" autofocus contenteditable=\"false\" hidden translate=\"no\"></div>",
        res
    );
}

#[test]
fn test_global_value_attributes() {
    let res = div()
        .accesskey("k")
        .class("my-class")
        .id("my-id")
        .lang("en")
        .title("tooltip")
        .tabindex(5)
        .autocapitalize(AutoCapitalize::Words)
        .render();

    assert_eq!(
        "<div accesskey=\"k\" class=\"my-class\" id=\"my-id\" lang=\"en\" title=\"tooltip\" tabindex=\"5\" autocapitalize=\"words\"></div>",
        res
    );
}

#[test]
fn test_href_attribute() {
    let res = link().href("style.css").rel(Rel::Stylesheet).render();
    assert_eq!("<link href=\"style.css\" rel=\"stylesheet\" />", res);

    let res = base().href("/").target(Target::Blank).render();
    assert_eq!("<base href=\"/\" target=\"_blank\" />", res);
}

#[test]
fn test_rel_variants() {
    let res = link().rel(Rel::Alternate).render();
    assert_eq!("<link rel=\"alternate\" />", res);
}

#[test]
fn test_src_attribute() {
    let res = img().src("image.png").render();
    assert_eq!("<img src=\"image.png\" />", res);
}

#[test]
fn test_input_types() {
    let res = input().type_(InputType::Text).render();
    assert_eq!("<input type=\"text\" />", res);

    let res = input().type_(InputType::Email).render();
    assert_eq!("<input type=\"email\" />", res);
}

#[test]
fn test_target_variants() {
    let res = base().target(Target::Self_).render();
    assert_eq!("<base target=\"_self\" />", res);

    let res = base().target(Target::Top).render();
    assert_eq!("<base target=\"_top\" />", res);
}

#[test]
fn test_form_attributes() {
    let res = form()
        .action("/submit")
        .method(FormMethod::Post)
        .accept_charset("UTF-8")
        .autocomplete("on")
        .render();
    assert_eq!(
        "<form action=\"/submit\" method=\"post\" accept-charset=\"UTF-8\" autocomplete=\"on\"></form>",
        res
    );
}

#[test]
fn test_input_attributes() {
    let res = input()
        .name("username")
        .value("bob")
        .checked(true)
        .accept("image/*")
        .capture(true)
        .autocomplete("off")
        .render();

    assert_eq!(
        "<input name=\"username\" value=\"bob\" checked accept=\"image/*\" capture autocomplete=\"off\" />",
        res
    );
}

#[test]
fn test_button_attributes() {
    let res = button()
        .type_(ButtonType::Submit)
        .name("btn")
        .value("Go")
        .disabled(true)
        .render();

    assert_eq!(
        "<button type=\"submit\" name=\"btn\" value=\"Go\" disabled></button>",
        res
    );
}

#[test]
fn test_textarea_attributes() {
    let res = textarea()
        .name("msg")
        .rows(4)
        .cols(20)
        .disabled(true)
        .autocomplete("on")
        .text("hello")
        .render();

    assert_eq!(
        "<textarea name=\"msg\" rows=\"4\" cols=\"20\" disabled autocomplete=\"on\">hello</textarea>",
        res
    );
}

#[test]
fn test_select_and_option() {
    let res = select()
        .name("choices")
        .disabled(true)
        .multiple(true)
        .autocomplete("off")
        .child(option().value("1").selected(true).text("One"))
        .child(option().value("2").text("Two"))
        .render();

    assert_eq!(
        "<select name=\"choices\" disabled multiple autocomplete=\"off\"><option value=\"1\" selected>One</option><option value=\"2\">Two</option></select>",
        res
    );
}

#[test]
fn test_details_and_dialog_open() {
    let res = details()
        .open(true)
        .child(summary().text("Click me"))
        .render();
    assert_eq!("<details open><summary>Click me</summary></details>", res);

    let res = dialog().open(true).text("Hello").render();
    assert_eq!("<dialog open>Hello</dialog>", res);
}

#[test]
fn test_hr_void_element() {
    let res = hr().render();
    assert_eq!("<hr />", res);
}

#[test]
fn test_javascript_script() {
    let res = script()
        .type_("module")
        .js("import Something from 'library';\nSomething.doSomething();\n")
        .render();
    assert_eq!(
        "<script type=\"module\">import Something from 'library';\nSomething.doSomething();\n</script>",
        res
    );
}

#[test]
fn test_children_func() {
    let res = div()
        .class("root")
        .children([1, 2, 3, 4, 5].map(|item| div().text(item.to_string())))
        .render();

    assert_eq!(
        "<div class=\"root\"><div>1</div><div>2</div><div>3</div><div>4</div><div>5</div></div>",
        res
    );
}

#[test]
fn test_map() {
    let res = div()
        .class("root")
        .children([1, 2, 3, 4, 5].map(|item| {
            div()
                .class(if item % 2 == 0 { "even" } else { "odd" })
                .text(item.to_string())
        }))
        .render();

    assert_eq!(
        "<div class=\"root\"><div class=\"odd\">1</div><div class=\"even\">2</div><div class=\"odd\">3</div><div class=\"even\">4</div><div class=\"odd\">5</div></div>",
        res
    );
}

#[test]
fn test_optional_attribute() {
    let res = div()
        .class("root")
        .children([1, 2, 3, 4, 5].map(|item| {
            div()
                .class((item % 2 == 0).then_some("even"))
                .text(item.to_string())
        }))
        .render();

    assert_eq!(
        "<div class=\"root\"><div>1</div><div class=\"even\">2</div><div>3</div><div class=\"even\">4</div><div>5</div></div>",
        res
    );
}

#[test]
fn test_layout_wrapping() {
    let layout = |content| div().id("layout").child(content);
    let res = div().text("Content").map(layout).render();
    assert_eq!("<div id=\"layout\"><div>Content</div></div>", res);
}

#[test]
fn test_basic_table() {
    let res = table()
        .child(thead().child(tr().child(th().text("Name")).child(th().text("Age"))))
        .child(
            tbody()
                .child(tr().child(td().text("Alice")).child(td().text("30")))
                .child(tr().child(td().text("Bob")).child(td().text("25"))),
        )
        .render();

    assert_eq!(
        "<table><thead><tr><th>Name</th><th>Age</th></tr></thead><tbody><tr><td>Alice</td><td>30</td></tr><tr><td>Bob</td><td>25</td></tr></tbody></table>",
        res
    );
}

#[test]
fn test_table_with_tfoot() {
    let res = table()
        .child(thead().child(tr().child(th().text("Item")).child(th().text("Price"))))
        .child(tbody().child(tr().child(td().text("Book")).child(td().text("$10"))))
        .child(tfoot().child(tr().child(td().text("Total")).child(td().text("$10"))))
        .render();

    assert_eq!(
        "<table><thead><tr><th>Item</th><th>Price</th></tr></thead><tbody><tr><td>Book</td><td>$10</td></tr></tbody><tfoot><tr><td>Total</td><td>$10</td></tr></tfoot></table>",
        res
    );
}

#[test]
fn test_ul_li_nesting() {
    let res = ul()
        .child(li().text("One"))
        .child(li().text("Two"))
        .child(li().child(ul().child(li().text("2.1")).child(li().text("2.2"))))
        .render();

    assert_eq!(
        "<ul><li>One</li><li>Two</li><li><ul><li>2.1</li><li>2.2</li></ul></li></ul>",
        res
    );
}

#[test]
fn test_mixed_table_and_ul() {
    let res = div()
        .child(table().child(tr().child(td().text("Menu"))))
        .child(ul().child(li().text("Home")).child(li().text("About")))
        .render();

    assert_eq!(
        "<div><table><tr><td>Menu</td></tr></table><ul><li>Home</li><li>About</li></ul></div>",
        res
    );
}

#[test]
#[should_panic(expected = "invalid attribute name")]
fn test_invalid_attribute_name_is_rejected() {
    let name: &'static str = Box::leak("x onmouseover".to_owned().into_boxed_str());
    let _ = div().attr(name, "alert(1)");
}

#[test]
#[should_panic(expected = "invalid attribute key")]
fn test_invalid_data_key_is_rejected() {
    let key: &'static str = Box::leak("x\"y".to_owned().into_boxed_str());
    let _ = div().data(key, "v");
}

#[test]
fn test_attribute_values() {
    let res = div()
        .attr("hx-post", "/counter")
        .attr("x-show", true)
        .attr("x-hide", false)
        .attr("x-maybe", None::<&str>)
        .attr("x-count", 42)
        .class(["btn", "", "btn-primary"])
        .render();

    assert_eq!(
        "<div hx-post=\"/counter\" x-show x-count=\"42\" class=\"btn btn-primary\"></div>",
        res
    );
}

#[test]
fn test_fragments_and_conditionals() {
    let show = false;
    let res = ul()
        .child((li().text("a"), li().text("b")))
        .child(show.then(|| li().text("hidden")))
        .child(if show {
            Either::Left(li().text("left"))
        } else {
            Either::Right(li().class("r").text("right"))
        })
        .render();

    assert_eq!(
        "<ul><li>a</li><li>b</li><li class=\"r\">right</li></ul>",
        res
    );
}

#[test]
fn test_heterogeneous_children() {
    let items: Vec<BoxedRenderable> = vec![p().text("text").boxed(), img().src("/a.png").boxed()];
    let res = div().child(items).render();
    assert_eq!("<div><p>text</p><img src=\"/a.png\" /></div>", res);
}

#[test]
fn test_attributes_after_children() {
    let res = div().text("x").id("late").render();
    assert_eq!("<div id=\"late\">x</div>", res);
}

#[test]
fn test_script_js_cannot_break_out() {
    let res = script()
        .js("const s = \"</SCRIPT><img src=x onerror=alert(1)>\"; if (a < b && c) {}")
        .render();
    assert_eq!(
        "<script>const s = \"\\x3C/SCRIPT><img src=x onerror=alert(1)>\"; if (a < b && c) {}</script>",
        res
    );
}

#[test]
fn test_script_json_cannot_break_out() {
    let res = script()
        .type_("application/json")
        .json(r#"{"html":"</script><!-- & >"}"#)
        .render();
    assert_eq!(
        r#"<script type="application/json">{"html":"\u003c/script\u003e\u003c!-- \u0026 \u003e"}</script>"#,
        res
    );
}

#[test]
fn test_style_css_cannot_break_out() {
    let res = style().css("a > b { content: \"</style>\" }").render();
    assert_eq!("<style>a > b { content: \"\\3C /style>\" }</style>", res);
}

#[test]
fn test_custom_elements() {
    let res = custom("my-widget")
        .attr("size", 3)
        .child(custom("my-icon"))
        .child(span())
        .render();
    assert_eq!(
        "<my-widget size=\"3\"><my-icon></my-icon><span></span></my-widget>",
        res
    );
}

#[test]
#[should_panic(expected = "reserved tag name")]
fn test_custom_raw_text_tags_are_rejected() {
    let _ = custom("SCRIPT");
}

#[test]
fn test_render_into_reuses_buffer() {
    let mut out = String::from("<!-- prefix -->");
    span().text("a").render_into(&mut out);
    assert_eq!("<!-- prefix --><span>a</span>", out);
}

#[test]
fn test_write_to_streams_in_chunks() {
    struct Counting {
        out: Vec<u8>,
        writes: usize,
    }

    impl std::io::Write for Counting {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.writes += 1;
            self.out.extend_from_slice(buf);
            Ok(buf.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    let page = || ul().children((0..10_000).map(|i| li().class("item").child(i)));
    let mut writer = Counting {
        out: Vec::new(),
        writes: 0,
    };
    page().write_to(&mut writer).unwrap();

    assert!(writer.writes > 1);
    assert_eq!(page().render().as_bytes(), writer.out);
}

#[test]
fn test_aria_booleans_are_strings() {
    let res = div()
        .aria("hidden", true)
        .aria("expanded", false)
        .aria("label", "Close")
        .aria("current", None::<&str>)
        .render();
    assert_eq!(
        "<div aria-hidden=\"true\" aria-expanded=\"false\" aria-label=\"Close\"></div>",
        res
    );
}

#[test]
fn test_empty_token_lists_are_omitted() {
    let res = link().rel([""]).sizes(vec![" "]).render();
    assert_eq!("<link />", res);
}

#[test]
fn test_control_characters_are_replaced() {
    let res = p().title("a\u{1}b").child("c\u{0}d\te").render();
    assert_eq!("<p title=\"a\u{FFFD}b\">c\u{FFFD}d\te</p>", res);
}

#[test]
fn test_enum_attributes_accept_strings() {
    let res = img()
        .loading(Loading::Lazy)
        .fetchpriority("future-value")
        .render();
    assert_eq!(
        r#"<img loading="lazy" fetchpriority="future-value" />"#,
        res
    );
}

#[test]
fn test_class_and_style_are_merged() {
    let active = true;
    let res = div()
        .class("btn")
        .id("x")
        .class_when(active, ["active", " primary "])
        .class_when(false, "hidden")
        .style("display: flex;")
        .style([("width", Some(10)), ("color", None)])
        .class(None::<&str>)
        .style(("margin", "0 auto"))
        .render();

    assert_eq!(
        r#"<div class="btn active primary" id="x" style="display: flex; width: 10; margin: 0 auto"></div>"#,
        res
    );
}

#[test]
fn test_style_pairs_reject_injection() {
    let user = "red; background: url(evil)";
    let res = p()
        .style([
            ("color", user),
            ("x", "a /* b"),
            ("content", "'a;b"),
            ("y", "(]"),
            ("z", "a\\"),
        ])
        .text("x")
        .render();
    assert_eq!("<p>x</p>", res);
}

#[test]
fn test_style_pairs_keep_quoted_values() {
    let res = p()
        .style([
            ("font-family", "'Inter', sans-serif"),
            ("background", "url(\"a.png\")"),
            ("content", "\"a;b\""),
        ])
        .render();
    assert_eq!(
        r#"<p style="font-family: &#39;Inter&#39;, sans-serif; background: url(&quot;a.png&quot;); content: &quot;a;b&quot;"></p>"#,
        res
    );
}

#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "attribute `id` set more than once on <div>")]
fn test_duplicate_attributes_panic_in_debug() {
    let _ = div().id("a").id("b").render();
}

#[test]
fn test_strings_as_children_everywhere() {
    let res = (
        title().child("A & B"),
        select().child(option().value(1).child("One")),
        p().child(("Hi ", b().child("you"), "! ", 3)),
    )
        .render();

    assert_eq!(
        r#"<title>A &amp; B</title><select><option value="1">One</option></select><p>Hi <b>you</b>! 3</p>"#,
        res
    );
}

#[test]
fn test_children_helpers() {
    let tags = ["rust", "html"];
    let empty: [&str; 0] = [];
    let res = div()
        .children_join(tags.map(|t| a().href("#").child(t)), ", ")
        .child(ul().children_or(empty.map(|t| li().child(t)), li().child("none")))
        .child_when(tags.len() > 1, || span().child("many"))
        .child_when(false, || span().child("never"))
        .render();

    assert_eq!(
        r##"<div><a href="#">rust</a>, <a href="#">html</a><ul><li>none</li></ul><span>many</span></div>"##,
        res
    );
}

#[test]
fn test_display_and_capacity() {
    let node = span().class("x").child("hi");
    assert_eq!(r#"<span class="x">hi</span>"#, format!("{node}"));
    assert!(node.render_with_capacity(256).capacity() >= 256);
}

#[test]
#[should_panic(expected = "use `.class()`/`.style()`")]
fn test_plain_class_attr_is_rejected() {
    let _ = div().attr("Class", "a");
}

#[test]
fn test_conditional_attributes_are_not_duplicates() {
    let res = button()
        .disabled(false)
        .disabled(true)
        .attr("x", None::<&str>)
        .attr("x", "1")
        .render();
    assert_eq!(r#"<button disabled x="1"></button>"#, res);
}

#[test]
fn test_text_lists_in_text_only_elements() {
    let res = option().children_join(["a", "b"], ", ").render();
    assert_eq!("<option>a, b</option>", res);
}

#[test]
fn test_when_or_else_helpers() {
    let render = |admin: bool| {
        div()
            .class("card")
            .map_when(admin, |n| n.class("admin").data("role", "admin"))
            .class_when_or_else(admin, "dark", "light")
            .style_when(admin, "border: 1px solid")
            .child_when_or_else(admin, || b().child("Admin"), || "User")
            .render()
    };

    assert_eq!(
        r#"<div class="card admin dark" data-role="admin" style="border: 1px solid"><b>Admin</b></div>"#,
        render(true)
    );
    assert_eq!(r#"<div class="card light">User</div>"#, render(false));
}

#[test]
fn test_map_when_or_else() {
    let render = |wide: bool| {
        div()
            .map_when_or_else(wide, |n| n.style(("width", 100)), |n| n.id("narrow"))
            .child("x")
            .render()
    };

    assert_eq!(r#"<div style="width: 100">x</div>"#, render(true));
    assert_eq!(r#"<div id="narrow">x</div>"#, render(false));
}
