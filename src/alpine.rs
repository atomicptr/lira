//! [Alpine.js](https://alpinejs.dev) v3 directives.

use crate::core::{Attr, AttrName, AttrValue, Enumerated, EnumeratedValue, Node, Tag};
use crate::html5::Template;

attrs!(impl<T: Tag> for T {
    x_data: enumerated => "x-data",
    x_init: enumerated => "x-init",
    x_show: enumerated => "x-show",
    x_text: enumerated => "x-text",
    x_html: enumerated => "x-html",
    x_model: enumerated => "x-model",
    x_modelable: enumerated => "x-modelable",
    x_effect: enumerated => "x-effect",
    x_ref: enumerated => "x-ref",
    x_teleport: enumerated => "x-teleport",
    x_id: enumerated => "x-id",
    x_bind_class: enumerated => "x-bind:class",
    x_bind_style: enumerated => "x-bind:style",
    x_bind_key: enumerated => "x-bind:key",
    x_cloak: bool => "x-cloak",
    x_ignore: bool => "x-ignore",
});

impl<T: Tag, A, C> Node<T, A, C> {
    #[inline]
    #[track_caller]
    pub fn x_bind<V: EnumeratedValue>(
        self,
        attribute: &'static str,
        expression: V,
    ) -> Node<T, (A, Attr<Enumerated<V>>), C> {
        self.attr(
            AttrName::prefixed("x-bind:", attribute),
            Enumerated(expression),
        )
    }

    #[inline]
    #[track_caller]
    pub fn x_on<V: EnumeratedValue>(
        self,
        event: &'static str,
        expression: V,
    ) -> Node<T, (A, Attr<Enumerated<V>>), C> {
        debug_assert!(
            !event.bytes().any(|b| b.is_ascii_uppercase()),
            "`x_on` event names must be lowercase: {event:?}"
        );
        self.attr(AttrName::prefixed("x-on:", event), Enumerated(expression))
    }

    #[inline]
    #[track_caller]
    pub fn x_model_with<V: EnumeratedValue>(
        self,
        modifiers: &'static str,
        expression: V,
    ) -> Node<T, (A, Attr<Enumerated<V>>), C> {
        self.attr(
            AttrName::prefixed("x-model.", modifiers),
            Enumerated(expression),
        )
    }

    #[inline]
    pub fn x_transition(self) -> Node<T, (A, Attr<bool>), C> {
        self.attr(const { AttrName::new("x-transition") }, true)
    }

    #[inline]
    #[track_caller]
    pub fn x_transition_modifiers(self, modifiers: &'static str) -> Node<T, (A, Attr<bool>), C> {
        self.attr(AttrName::prefixed("x-transition.", modifiers), true)
    }

    #[inline]
    #[track_caller]
    pub fn x_transition_classes<V: AttrValue>(
        self,
        phase: &'static str,
        classes: V,
    ) -> Node<T, (A, Attr<V>), C> {
        self.attr(AttrName::prefixed("x-transition:", phase), classes)
    }
}

attrs!(impl for Template {
    x_for: enumerated => "x-for",
    x_if: enumerated => "x-if",
});
