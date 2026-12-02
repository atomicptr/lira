//! [Datastar](https://data-star.dev) v1.0 attributes and SSE events.
//!
//! Keyed attributes take the key with optional `__` modifiers, e.g.
//! `data_on("click__debounce.500ms", "...")`. Keys must be kebab-case.

use std::fmt::{self, Display, Formatter};
use std::time::Duration;

use serde::Serialize;

use crate::core::{Attr, AttrName, AttrValue, Enumerated, EnumeratedValue, Node, Renderable, Tag};
use crate::html5::script;

attrs!(impl<T: Tag> for T {
    data_attr_map: enumerated => "data-attr",
    data_class_map: enumerated => "data-class",
    data_computed_map: enumerated => "data-computed",
    data_signals_map: enumerated => "data-signals",
    data_style_map: enumerated => "data-style",
    data_effect: enumerated => "data-effect",
    data_init: enumerated => "data-init",
    data_on_intersect: enumerated => "data-on-intersect",
    data_on_interval: enumerated => "data-on-interval",
    data_on_signal_patch: enumerated => "data-on-signal-patch",
    data_on_signal_patch_filter: enumerated => "data-on-signal-patch-filter",
    data_show: enumerated => "data-show",
    data_text: enumerated => "data-text",
    data_preserve_attr => "data-preserve-attr",
    /// `true` shows all signals; a filter expression narrows them.
    data_json_signals => "data-json-signals",
    data_ignore: bool => "data-ignore",
    data_ignore_morph: bool => "data-ignore-morph",
});

#[track_caller]
fn keyed(prefix: &'static str, key: &'static str) -> AttrName {
    debug_assert!(
        !key.bytes().any(|b| b.is_ascii_uppercase()),
        "Datastar keys must be lowercase kebab-case, use `__case` for other casings: {key:?}"
    );
    AttrName::prefixed(prefix, key)
}

/// Also covers modifiers on keyless attributes, e.g. `data_init_with("delay.500ms", ..)`.
macro_rules! keyed_attrs {
    ($($method:ident => $prefix:literal),* $(,)?) => {
        impl<T: Tag, A, C> Node<T, A, C> {$(
            #[inline]
            #[track_caller]
            pub fn $method<V: EnumeratedValue>(
                self,
                key: &'static str,
                expression: V,
            ) -> Node<T, (A, Attr<Enumerated<V>>), C> {
                self.attr(keyed($prefix, key), Enumerated(expression))
            }
        )*}
    };
}

keyed_attrs! {
    data_attr => "data-attr:",
    data_class => "data-class:",
    data_computed => "data-computed:",
    data_on => "data-on:",
    data_signals => "data-signals:",
    data_style => "data-style:",
    data_init_with => "data-init__",
    data_on_intersect_with => "data-on-intersect__",
    data_on_interval_with => "data-on-interval__",
    data_on_signal_patch_with => "data-on-signal-patch__",
}

macro_rules! flag_attrs {
    ($($method:ident => $prefix:literal),* $(,)?) => {
        impl<T: Tag, A, C> Node<T, A, C> {$(
            #[inline]
            #[track_caller]
            pub fn $method(self, key: &'static str) -> Node<T, (A, Attr<bool>), C> {
                self.attr(keyed($prefix, key), true)
            }
        )*}
    };
}

flag_attrs! {
    data_bind => "data-bind:",
    data_indicator => "data-indicator:",
    data_ref => "data-ref:",
    data_ignore_with => "data-ignore__",
}

impl<T: Tag, A, C> Node<T, A, C> {
    #[inline]
    #[track_caller]
    pub fn data_json_signals_with<V: AttrValue>(
        self,
        modifiers: &'static str,
        value: V,
    ) -> Node<T, (A, Attr<V>), C> {
        self.attr(keyed("data-json-signals__", modifiers), value)
    }
}

const PATCH_ELEMENTS: &str = "datastar-patch-elements";
const PATCH_SIGNALS: &str = "datastar-patch-signals";
const DEFAULT_RETRY: Duration = Duration::from_millis(1000);

attr_enums! {
    #[derive(Default)]
    PatchMode {
        #[default]
        Outer => "outer",
        Inner => "inner",
        Replace => "replace",
        Prepend => "prepend",
        Append => "append",
        Before => "before",
        After => "after",
        Remove => "remove",
    }

    #[derive(Default)]
    ElementNamespace {
        #[default]
        Html => "html",
        Svg => "svg",
        MathMl => "mathml",
    }
}

/// A line break would end the SSE field; in CSS selectors it is plain whitespace.
fn single_line(value: String) -> String {
    if value.contains(['\r', '\n']) {
        value.replace(['\r', '\n'], " ")
    } else {
        value
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct EventMeta {
    id: Option<String>,
    retry: Option<Duration>,
}

impl EventMeta {
    fn write_header(&self, f: &mut Formatter, event: &str) -> fmt::Result {
        writeln!(f, "event: {event}")?;
        if let Some(id) = &self.id {
            writeln!(f, "id: {id}")?;
        }
        match self.retry {
            Some(retry) if retry != DEFAULT_RETRY => writeln!(f, "retry: {}", retry.as_millis()),
            _ => Ok(()),
        }
    }
}

/// Lone `\r` also ends an SSE line, so it must not leak into a data line.
fn write_data_lines(f: &mut Formatter, key: &str, value: &str) -> fmt::Result {
    value
        .split('\n')
        .flat_map(|line| line.strip_suffix('\r').unwrap_or(line).split('\r'))
        .try_for_each(|line| writeln!(f, "data: {key} {line}"))
}

/// A `datastar-patch-elements` SSE event.
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use]
pub struct PatchElements {
    elements: Option<String>,
    selector: Option<String>,
    mode: PatchMode,
    view_transition: bool,
    view_transition_selector: Option<String>,
    namespace: ElementNamespace,
    meta: EventMeta,
}

impl PatchElements {
    fn with_elements(elements: Option<String>) -> Self {
        Self {
            elements,
            selector: None,
            mode: PatchMode::Outer,
            view_transition: false,
            view_transition_selector: None,
            namespace: ElementNamespace::Html,
            meta: EventMeta::default(),
        }
    }

    /// Top-level elements need an `id` unless a selector is set.
    pub fn new(elements: impl Renderable) -> Self {
        Self::with_elements(Some(elements.render()))
    }

    pub fn remove(selector: impl Into<String>) -> Self {
        Self::with_elements(None)
            .selector(selector)
            .mode(PatchMode::Remove)
    }

    /// Appends a self-removing `<script>` to `<body>`.
    pub fn execute_script<S: AsRef<str>>(js: S) -> Self {
        Self::new(script().data_effect("el.remove()").js(js))
            .selector("body")
            .mode(PatchMode::Append)
    }

    pub fn selector(mut self, selector: impl Into<String>) -> Self {
        self.selector = Some(single_line(selector.into()));
        self
    }

    pub fn mode(mut self, mode: PatchMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn view_transition(mut self, enabled: bool) -> Self {
        self.view_transition = enabled;
        self
    }

    pub fn view_transition_selector(mut self, selector: impl Into<String>) -> Self {
        self.view_transition = true;
        self.view_transition_selector = Some(single_line(selector.into()));
        self
    }

    pub fn namespace(mut self, namespace: ElementNamespace) -> Self {
        self.namespace = namespace;
        self
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.meta.id = Some(single_line(id.into()));
        self
    }

    pub fn retry(mut self, retry: Duration) -> Self {
        self.meta.retry = Some(retry);
        self
    }
}

impl Display for PatchElements {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        self.meta.write_header(f, PATCH_ELEMENTS)?;
        if let Some(selector) = &self.selector {
            writeln!(f, "data: selector {selector}")?;
        }
        if self.mode != PatchMode::Outer {
            writeln!(f, "data: mode {}", self.mode.as_str())?;
        }
        if self.view_transition {
            writeln!(f, "data: useViewTransition true")?;
            if let Some(selector) = &self.view_transition_selector {
                writeln!(f, "data: viewTransitionSelector {selector}")?;
            }
        }
        if self.namespace != ElementNamespace::Html {
            writeln!(f, "data: namespace {}", self.namespace.as_str())?;
        }
        if let Some(elements) = &self.elements {
            write_data_lines(f, "elements", elements)?;
        }
        writeln!(f)
    }
}

/// A `datastar-patch-signals` SSE event with an RFC 7386 JSON merge patch.
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use]
pub struct PatchSignals {
    signals: String,
    only_if_missing: bool,
    meta: EventMeta,
}

impl PatchSignals {
    pub fn new(signals: impl Into<String>) -> Self {
        Self {
            signals: signals.into(),
            only_if_missing: false,
            meta: EventMeta::default(),
        }
    }

    pub fn json<T: Serialize + ?Sized>(signals: &T) -> serde_json::Result<Self> {
        serde_json::to_string(signals).map(Self::new)
    }

    pub fn only_if_missing(mut self, enabled: bool) -> Self {
        self.only_if_missing = enabled;
        self
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.meta.id = Some(single_line(id.into()));
        self
    }

    pub fn retry(mut self, retry: Duration) -> Self {
        self.meta.retry = Some(retry);
        self
    }
}

impl Display for PatchSignals {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        self.meta.write_header(f, PATCH_SIGNALS)?;
        if self.only_if_missing {
            writeln!(f, "data: onlyIfMissing true")?;
        }
        write_data_lines(f, "signals", &self.signals)?;
        writeln!(f)
    }
}
