use lira::htmx::{append, inherited, inherited_append};
use lira::prelude::*;

#[test]
fn test_htmx_attributes() {
    let res = form()
        .hx_post("/items")
        .hx_target("#list")
        .hx_swap("beforeend scroll:bottom")
        .hx_boost(true)
        .hx_push_url(false)
        .hx_on(":after:request", "this.reset()")
        .hx_status("422", "target:#errors")
        .hx_indicator(inherited("#spinner"))
        .hx_include(append("[name=csrf]"))
        .hx_select(inherited_append("#extra"))
        .hx_ignore(false)
        .hx_preserve(true)
        .render();

    assert_eq!(
        concat!(
            r##"<form hx-post="/items" hx-target="#list" hx-swap="beforeend scroll:bottom" hx-boost="true" "##,
            r##"hx-push-url="false" hx-on::after:request="this.reset()" hx-status:422="target:#errors" "##,
            r##"hx-indicator:inherited="#spinner" hx-include:append="[name=csrf]" hx-select:inherited:append="#extra" hx-preserve></form>"##,
        ),
        res
    );
}

#[test]
#[should_panic(expected = "can't be nested")]
fn test_htmx_suffixes_cannot_be_nested() {
    let _ = div().hx_include(inherited(append("x"))).render();
}

#[test]
fn test_htmx_partial() {
    let res = (
        hx_partial()
            .hx_target("#messages")
            .hx_swap(HxSwap::BeforeEnd)
            .child(div().text("New")),
        hx_partial().id("count").child(span().child(5)),
    )
        .render();

    assert_eq!(
        r##"<hx-partial hx-target="#messages" hx-swap="beforeend"><div>New</div></hx-partial><hx-partial id="count"><span>5</span></hx-partial>"##,
        res
    );
}

#[test]
fn test_alpine_directives() {
    let res = div()
        .x_data("{ open: false, items: [] }")
        .x_cloak(true)
        .child(
            button()
                .x_on("click", "open = !open")
                .x_bind("aria-expanded", "open")
                .x_bind("disabled", false)
                .text("Toggle"),
        )
        .child(
            input()
                .x_model_with("debounce.250ms", "search")
                .x_on("keydown.enter.prevent", "submit()"),
        )
        .child(
            ul().x_show("open")
                .x_transition_modifiers("opacity.duration.500ms")
                .x_transition_classes("enter", "transition ease-out")
                .child(
                    template()
                        .x_for("item in items")
                        .x_bind_key("item.id")
                        .child(li().x_text("item.name")),
                ),
        )
        .child(
            template()
                .x_if("items.length > 0")
                .child(p().text("Has items")),
        )
        .render();

    assert_eq!(
        concat!(
            r#"<div x-data="{ open: false, items: [] }" x-cloak>"#,
            r#"<button x-on:click="open = !open" x-bind:aria-expanded="open" x-bind:disabled="false">Toggle</button>"#,
            r#"<input x-model.debounce.250ms="search" x-on:keydown.enter.prevent="submit()" />"#,
            r#"<ul x-show="open" x-transition.opacity.duration.500ms x-transition:enter="transition ease-out">"#,
            r#"<template x-for="item in items" x-bind:key="item.id"><li x-text="item.name"></li></template></ul>"#,
            r#"<template x-if="items.length &gt; 0"><p>Has items</p></template></div>"#,
        ),
        res
    );
}

#[test]
fn test_alpine_booleans_are_expressions() {
    let res = div().x_show(true).x_bind_class(false).render();
    assert_eq!(r#"<div x-show="true" x-bind:class="false"></div>"#, res);
}

#[test]
#[should_panic(expected = "only valid on `hx-*` attributes")]
fn test_htmx_suffixes_require_htmx_attributes() {
    let _ = div().hx_get("/").title(inherited("x")).render();
}

#[test]
fn test_alpine_expressions_are_escaped() {
    let res = div().x_text("'\" onclick=\"alert(1)").render();
    assert_eq!(
        r#"<div x-text="&#39;&quot; onclick=&quot;alert(1)"></div>"#,
        res
    );
}

#[test]
fn test_suffixed_attributes_are_not_duplicates() {
    let res = div().hx_get(inherited("/a")).hx_get("/b").render();
    assert_eq!(r#"<div hx-get:inherited="/a" hx-get="/b"></div>"#, res);
}
