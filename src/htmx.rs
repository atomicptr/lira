//! [htmx 4](https://four.htmx.org) attributes.

use crate::core::{Attr, AttrName, AttrValue, EnumeratedValue, Node, StrValue, Tag};

attr_enums! {
    HxSwap {
        InnerHtml => "innerHTML",
        OuterHtml => "outerHTML",
        TextContent => "textContent",
        BeforeBegin => "beforebegin",
        AfterBegin => "afterbegin",
        BeforeEnd => "beforeend",
        AfterEnd => "afterend",
        InnerMorph => "innerMorph",
        OuterMorph => "outerMorph",
        OuterSync => "outerSync",
        Delete => "delete",
        None => "none",
        Upsert => "upsert",
    }

    HxTarget {
        This => "this",
        Next => "next",
        Previous => "previous",
        Body => "body",
        Host => "host",
    }
}

pub fn inherited<V>(value: V) -> Suffixed<V> {
    Suffixed(value, ":inherited")
}

pub fn append<V>(value: V) -> Suffixed<V> {
    Suffixed(value, ":append")
}

pub fn inherited_append<V>(value: V) -> Suffixed<V> {
    Suffixed(value, ":inherited:append")
}

#[derive(Clone, Copy, Debug)]
pub struct Suffixed<V>(V, &'static str);

#[track_caller]
fn write_suffixed(
    name: AttrName,
    suffix: &'static str,
    out: &mut String,
    write: impl FnOnce(&mut String),
) {
    assert!(
        name.is_htmx(),
        "htmx suffixes are only valid on `hx-*` attributes"
    );

    let start = out.len();
    write(out);
    if out.len() == start {
        return;
    }

    let end = start + 1 + name.len();
    debug_assert!(
        out[start..].starts_with(' ') && name.eq_ignore_ascii_case(&out[start + 1..end]),
        "attribute values must start with `AttrName::write`"
    );
    assert!(
        !out[end..].starts_with(':'),
        "attribute name suffixes can't be nested"
    );
    out.insert_str(end, suffix);
}

impl<V: AttrValue> AttrValue for Suffixed<V> {
    #[inline]
    fn write_attr(&self, name: AttrName, out: &mut String) {
        write_suffixed(name, self.1, out, |out| self.0.write_attr(name, out));
    }
}

impl<V: StrValue> StrValue for Suffixed<V> {}

impl<V: EnumeratedValue> EnumeratedValue for Suffixed<V> {
    #[inline]
    fn write_enumerated(&self, name: AttrName, out: &mut String) {
        write_suffixed(name, self.1, out, |out| self.0.write_enumerated(name, out));
    }
}

attrs!(impl<T: Tag> for T {
    hx_get => "hx-get",
    hx_post => "hx-post",
    hx_put => "hx-put",
    hx_patch => "hx-patch",
    hx_delete => "hx-delete",
    hx_query => "hx-query",
    hx_action => "hx-action",
    hx_method => "hx-method",
    hx_trigger => "hx-trigger",

    hx_swap: HxSwap => "hx-swap",
    hx_target: HxTarget => "hx-target",
    hx_select => "hx-select",
    hx_select_oob => "hx-select-oob",
    hx_swap_oob: enumerated => "hx-swap-oob",

    hx_vals => "hx-vals",
    hx_headers => "hx-headers",
    hx_include => "hx-include",
    hx_encoding => "hx-encoding",
    hx_config => "hx-config",

    hx_boost: enumerated => "hx-boost",
    hx_confirm => "hx-confirm",
    hx_disable => "hx-disable",
    hx_indicator => "hx-indicator",
    hx_push_url: enumerated => "hx-push-url",
    hx_replace_url: enumerated => "hx-replace-url",
    hx_sync => "hx-sync",
    hx_validate: enumerated => "hx-validate",
    hx_on_handlers => "hx-on",

    hx_ignore: bool => "hx-ignore",
    hx_preserve: bool => "hx-preserve",
    hx_morph_skip: bool => "hx-morph-skip",
    hx_morph_skip_children: bool => "hx-morph-skip-children",
    hx_history_elt: bool => "hx-history-elt",

    hx_preload => "hx-preload",
    hx_pending => "hx-pending",
});

impl<T: Tag, A, C> Node<T, A, C> {
    #[inline]
    #[track_caller]
    pub fn hx_on<V: AttrValue>(self, event: &'static str, script: V) -> Node<T, (A, Attr<V>), C> {
        debug_assert!(
            !event.bytes().any(|b| b.is_ascii_uppercase()),
            "`hx_on` event names must be lowercase: {event:?}"
        );
        self.attr(AttrName::prefixed("hx-on:", event), script)
    }

    #[inline]
    #[track_caller]
    pub fn hx_status<V: AttrValue>(
        self,
        code: &'static str,
        config: V,
    ) -> Node<T, (A, Attr<V>), C> {
        self.attr(AttrName::prefixed("hx-status:", code), config)
    }
}

elements! {
    hx_partial = "hx-partial" => HxPartial: children;
}
