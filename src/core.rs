use std::fmt::{self, Debug, Display, Write as _};
use std::io;
use std::marker::PhantomData;
use std::mem;
use std::ops::{Deref, DerefMut};

const STREAM_CHUNK: usize = 16 * 1024;

/// Output may be flushed after each closed element; never truncate across one.
pub struct Buffer<'a> {
    buf: String,
    sink: Option<&'a mut dyn io::Write>,
    error: Option<io::Error>,
}

impl Buffer<'_> {
    #[inline]
    pub(crate) fn element_closed(&mut self) {
        if self.sink.is_some() && self.buf.len() >= STREAM_CHUNK {
            self.flush();
        }
    }

    #[cold]
    fn flush(&mut self) {
        if let Some(sink) = self.sink.as_mut()
            && self.error.is_none()
            && let Err(error) = sink.write_all(self.buf.as_bytes())
        {
            self.error = Some(error);
        }
        self.buf.clear();
    }
}

impl Deref for Buffer<'_> {
    type Target = String;

    #[inline]
    fn deref(&self) -> &String {
        &self.buf
    }
}

impl DerefMut for Buffer<'_> {
    #[inline]
    fn deref_mut(&mut self) -> &mut String {
        &mut self.buf
    }
}

pub trait Renderable {
    fn render_to(self, out: &mut Buffer);

    fn render_into(self, out: &mut String)
    where
        Self: Sized,
    {
        let mut buffer = Buffer {
            buf: mem::take(out),
            sink: None,
            error: None,
        };
        self.render_to(&mut buffer);
        *out = buffer.buf;
    }

    fn render(self) -> String
    where
        Self: Sized,
    {
        self.render_with_capacity(0)
    }

    fn render_with_capacity(self, capacity: usize) -> String
    where
        Self: Sized,
    {
        let mut out = String::with_capacity(capacity);
        self.render_into(&mut out);
        out
    }

    /// Streams in chunks.
    fn write_to(self, mut writer: impl io::Write) -> io::Result<()>
    where
        Self: Sized,
    {
        let mut buffer = Buffer {
            buf: String::with_capacity(2 * STREAM_CHUNK),
            sink: Some(&mut writer),
            error: None,
        };
        self.render_to(&mut buffer);
        buffer.flush();

        buffer.error.map_or(Ok(()), Err)
    }

    fn boxed<'a>(self) -> BoxedRenderable<'a>
    where
        Self: Sized + 'a,
    {
        Box::new(move |out: &mut Buffer| self.render_to(out))
    }
}

pub type BoxedRenderable<'a> = Box<dyn FnOnce(&mut Buffer) + 'a>;

impl Renderable for BoxedRenderable<'_> {
    #[inline]
    fn render_to(self, out: &mut Buffer) {
        self(out);
    }
}

const fn escape_table() -> [Option<&'static str>; 256] {
    let mut table = [None; 256];
    let mut b = 0;
    while b < 0x20 {
        if !matches!(b, 0x09 | 0x0A | 0x0D) {
            table[b] = Some("\u{FFFD}");
        }
        b += 1;
    }

    table[b'&' as usize] = Some("&amp;");
    table[b'<' as usize] = Some("&lt;");
    table[b'>' as usize] = Some("&gt;");
    table[b'"' as usize] = Some("&quot;");
    table[b'\'' as usize] = Some("&#39;");
    table
}

const ESCAPES: [Option<&str>; 256] = escape_table();

#[inline]
pub fn write_escaped(out: &mut String, src: &str) {
    write_replacing(out, src, |b| ESCAPES[usize::from(b)]);
}

#[inline(always)]
fn write_replacing(out: &mut String, src: &str, replacement: impl Fn(u8) -> Option<&'static str>) {
    let mut start = 0;

    for (i, &b) in src.as_bytes().iter().enumerate() {
        let Some(rep) = replacement(b) else {
            continue;
        };

        out.push_str(&src[start..i]);
        out.push_str(rep);
        start = i + 1;
    }

    out.push_str(&src[start..]);
}

pub(crate) fn write_display(out: &mut String, value: &impl Display) {
    let _ = write!(out, "{value}");
}

pub trait EnumeratedValue {
    fn write_enumerated(&self, name: AttrName, out: &mut String);
}

impl EnumeratedValue for bool {
    #[inline]
    fn write_enumerated(&self, name: AttrName, out: &mut String) {
        (if *self { "true" } else { "false" }).write_attr(name, out);
    }
}

impl<V: EnumeratedValue> EnumeratedValue for Option<V> {
    #[inline]
    fn write_enumerated(&self, name: AttrName, out: &mut String) {
        if let Some(value) = self {
            value.write_enumerated(name, out);
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Enumerated<V>(pub V);

impl<V: EnumeratedValue> AttrValue for Enumerated<V> {
    #[inline]
    fn write_attr(&self, name: AttrName, out: &mut String) {
        self.0.write_enumerated(name, out);
    }
}

macro_rules! string_types {
    ($mac:ident!($($prefix:tt)*)) => {
        $mac!($($prefix)* &str, String, &String, ::std::borrow::Cow<'_, str>, Box<str>, ::std::rc::Rc<str>, ::std::sync::Arc<str>);
    };
}

macro_rules! number_types {
    ($mac:ident!($($prefix:tt)*)) => {
        $mac!($($prefix)* i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64);
    };
}

pub(crate) use {number_types, string_types};

macro_rules! impl_values {
    ($write:ident: $($ty:ty),* $(,)?) => {$(
        impl Renderable for $ty {
            #[inline]
            fn render_to(self, out: &mut Buffer) {
                $write(out, &self);
            }
        }

        impl TextNode for $ty {}

        impl AttrValue for $ty {
            #[inline]
            fn write_attr(&self, name: AttrName, out: &mut String) {
                name.write(out);
                out.push_str("=\"");
                $write(out, self);
                out.push('"');
            }
        }

        impl EnumeratedValue for $ty {
            #[inline]
            fn write_enumerated(&self, name: AttrName, out: &mut String) {
                self.write_attr(name, out);
            }
        }
    )*};
}

fn write_str(out: &mut String, value: &impl AsRef<str>) {
    write_escaped(out, value.as_ref());
}

string_types!(impl_values!(write_str:));
number_types!(impl_values!(write_display:));

pub trait StrValue: AttrValue {}

macro_rules! impl_str_values {
    ($($ty:ty),*) => {$(
        impl StrValue for $ty {}
    )*};
}

string_types!(impl_str_values!());

impl<V: StrValue> StrValue for Option<V> {}

macro_rules! node_combinators {
    ($marker:ident) => {
        impl $marker for () {}
        impl<R: $marker> $marker for Option<R> {}
        impl<R: $marker> $marker for Vec<R> {}
        impl<R: $marker, const N: usize> $marker for [R; N] {}
        impl<L: $marker, R: $marker> $marker for $crate::core::Either<L, R> {}
        impl<I: IntoIterator<Item: $marker>> $marker for $crate::core::Each<I> {}
        impl<I: IntoIterator<Item: $marker>, S: $marker + Clone> $marker for $crate::core::Join<I, S> {}
        impl<I: IntoIterator<Item: $marker>, F: $marker> $marker for $crate::core::EachOr<I, F> {}
        $crate::core::tuples!(node_combinators!(@tuples $marker:));
    };
    (@tuples $marker:ident: $(($($name:ident),+)),*) => {$(
        impl<$($name: $marker),+> $marker for ($($name,)+) {}
    )*};
}

pub(crate) use node_combinators;

pub trait TextNode: Renderable {}

impl<S: AsRef<str>> TextNode for Text<S> {}
node_combinators!(TextNode);

#[derive(Clone, Copy, Debug)]
pub struct Text<S>(S);

impl<S: AsRef<str>> Renderable for Text<S> {
    #[inline]
    fn render_to(self, out: &mut Buffer) {
        write_escaped(out, self.0.as_ref());
    }
}

/// Unescaped.
#[derive(Clone, Copy, Debug)]
pub struct Raw<S>(pub S);

impl<S: AsRef<str>> Renderable for Raw<S> {
    #[inline]
    fn render_to(self, out: &mut Buffer) {
        out.push_str(self.0.as_ref());
    }
}

impl<R: Renderable> Renderable for Option<R> {
    #[inline]
    fn render_to(self, out: &mut Buffer) {
        if let Some(inner) = self {
            inner.render_to(out);
        }
    }
}

impl<R: Renderable> Renderable for Vec<R> {
    fn render_to(self, out: &mut Buffer) {
        self.into_iter().for_each(|item| item.render_to(out));
    }
}

impl<R: Renderable, const N: usize> Renderable for [R; N] {
    fn render_to(self, out: &mut Buffer) {
        self.into_iter().for_each(|item| item.render_to(out));
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Either<L, R> {
    Left(L),
    Right(R),
}

impl<L: Renderable, R: Renderable> Renderable for Either<L, R> {
    #[inline]
    fn render_to(self, out: &mut Buffer) {
        match self {
            Either::Left(left) => left.render_to(out),
            Either::Right(right) => right.render_to(out),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Each<I>(I);

pub fn each<I>(items: I) -> Each<I>
where
    I: IntoIterator,
    I::Item: Renderable,
{
    Each(items)
}

impl<I> Renderable for Each<I>
where
    I: IntoIterator,
    I::Item: Renderable,
{
    #[inline]
    fn render_to(self, out: &mut Buffer) {
        self.0.into_iter().for_each(|item| item.render_to(out));
    }
}

#[derive(Clone, Debug)]
pub struct Join<I, S>(I, S);

pub fn join<I, S>(items: I, separator: S) -> Join<I, S>
where
    I: IntoIterator,
    I::Item: Renderable,
    S: Renderable + Clone,
{
    Join(items, separator)
}

impl<I, S> Renderable for Join<I, S>
where
    I: IntoIterator,
    I::Item: Renderable,
    S: Renderable + Clone,
{
    fn render_to(self, out: &mut Buffer) {
        for (i, item) in self.0.into_iter().enumerate() {
            if i > 0 {
                self.1.clone().render_to(out);
            }
            item.render_to(out);
        }
    }
}

#[derive(Clone, Debug)]
pub struct EachOr<I, F>(I, F);

impl<I, F> Renderable for EachOr<I, F>
where
    I: IntoIterator,
    I::Item: Renderable,
    F: Renderable,
{
    fn render_to(self, out: &mut Buffer) {
        let mut empty = true;
        for item in self.0 {
            empty = false;
            item.render_to(out);
        }

        if empty {
            self.1.render_to(out);
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct FromFn<F>(F);

/// Unescaped.
pub fn from_fn<F: FnOnce(&mut Buffer)>(fun: F) -> FromFn<F> {
    FromFn(fun)
}

impl<F: FnOnce(&mut Buffer)> Renderable for FromFn<F> {
    #[inline]
    fn render_to(self, out: &mut Buffer) {
        (self.0)(out);
    }
}

impl Renderable for () {
    #[inline]
    fn render_to(self, _out: &mut Buffer) {}
}

macro_rules! tuples {
    ($mac:ident!($($prefix:tt)*)) => {
        $mac!($($prefix)*
            (A), (A, B), (A, B, C), (A, B, C, D), (A, B, C, D, E), (A, B, C, D, E, F),
            (A, B, C, D, E, F, G), (A, B, C, D, E, F, G, H), (A, B, C, D, E, F, G, H, I),
            (A, B, C, D, E, F, G, H, I, J), (A, B, C, D, E, F, G, H, I, J, K),
            (A, B, C, D, E, F, G, H, I, J, K, L)
        );
    };
}

pub(crate) use tuples;

macro_rules! impl_tuples {
    ($(($($name:ident),+)),*) => {$(
        impl<$($name: Renderable),+> Renderable for ($($name,)+) {
            #[inline]
            #[allow(non_snake_case)]
            fn render_to(self, out: &mut Buffer) {
                let ($($name,)+) = self;
                $($name.render_to(out);)+
            }
        }
    )*};
}

tuples!(impl_tuples!());

const fn is_valid_attr_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    if bytes.is_empty() {
        return false;
    }

    let mut i = 0;
    while i < bytes.len() {
        if matches!(
            bytes[i],
            0..=0x20 | 0x7F | b'"' | b'\'' | b'<' | b'>' | b'/' | b'=' | b'&'
        ) {
            return false;
        }
        i += 1;
    }

    true
}

const fn is_valid_tag_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    if bytes.is_empty() || !bytes[0].is_ascii_alphabetic() {
        return false;
    }

    let mut i = 1;
    while i < bytes.len() {
        if !(bytes[i].is_ascii_alphanumeric() || matches!(bytes[i], b'-' | b'_' | b'.' | b':')) {
            return false;
        }
        i += 1;
    }

    true
}

const RESERVED_TAGS: [&str; 5] = ["script", "style", "svg", "math", "plaintext"];

/// ```compile_fail
/// use lira::prelude::*;
///
/// let _ = div().attr(const { AttrName::new("x onclick") }, "alert(1)");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AttrName {
    prefix: &'static str,
    name: &'static str,
}

impl AttrName {
    #[track_caller]
    pub const fn new(name: &'static str) -> Self {
        assert!(
            is_valid_attr_name(name),
            "invalid attribute name: must be non-empty without whitespace, control characters, quotes, <, >, / or ="
        );
        Self { prefix: "", name }
    }

    /// ```compile_fail
    /// use lira::prelude::*;
    ///
    /// let _ = div().attr(const { AttrName::prefixed("x onload=alert(1) y-", "k") }, "v");
    /// ```
    #[track_caller]
    pub const fn prefixed(prefix: &'static str, key: &'static str) -> Self {
        assert!(
            prefix.is_empty() || is_valid_attr_name(prefix),
            "invalid attribute prefix: must not contain whitespace, control characters, quotes, <, >, / or ="
        );
        assert!(
            is_valid_attr_name(key),
            "invalid attribute key: must be non-empty without whitespace, control characters, quotes, <, >, / or ="
        );
        Self { prefix, name: key }
    }

    #[inline]
    pub(crate) fn len(self) -> usize {
        self.prefix.len() + self.name.len()
    }

    pub(crate) fn eq_ignore_ascii_case(self, other: &str) -> bool {
        other.len() == self.len()
            && other.is_char_boundary(self.prefix.len())
            && other[..self.prefix.len()].eq_ignore_ascii_case(self.prefix)
            && other[self.prefix.len()..].eq_ignore_ascii_case(self.name)
    }

    #[cfg(feature = "htmx")]
    pub(crate) fn is_htmx(self) -> bool {
        let start = if self.prefix.is_empty() {
            self.name
        } else {
            self.prefix
        };
        start.len() > 3 && start.as_bytes()[..3].eq_ignore_ascii_case(b"hx-")
    }

    #[inline]
    pub fn write(self, out: &mut String) {
        out.push(' ');
        out.push_str(self.prefix);
        out.push_str(self.name);
    }
}

impl From<&'static str> for AttrName {
    #[track_caller]
    fn from(name: &'static str) -> Self {
        Self::new(name)
    }
}

pub trait AttrValue {
    fn write_attr(&self, name: AttrName, out: &mut String);

    #[doc(hidden)]
    const MERGED: Option<Merged> = None;

    #[doc(hidden)]
    fn write_merged(&self, _out: &mut String, _first: &mut bool) {}
}

#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Merged {
    Class,
    Style,
}

impl AttrValue for bool {
    #[inline]
    fn write_attr(&self, name: AttrName, out: &mut String) {
        if *self {
            name.write(out);
        }
    }
}

impl<V: AttrValue> AttrValue for Option<V> {
    #[inline]
    fn write_attr(&self, name: AttrName, out: &mut String) {
        if let Some(value) = self {
            value.write_attr(name, out);
        }
    }
}

fn write_tokens<S: AsRef<str>>(tokens: &[S], name: AttrName, out: &mut String) {
    let start = out.len();
    name.write(out);
    out.push_str("=\"");

    let mut first = true;
    for token in tokens {
        write_token(out, token.as_ref(), " ", &mut first);
    }

    if first {
        out.truncate(start);
    } else {
        out.push('"');
    }
}

fn write_token(out: &mut String, token: &str, separator: &str, first: &mut bool) {
    let token = token.trim();
    if token.is_empty() {
        return;
    }

    if !*first {
        out.push_str(separator);
    }
    *first = false;
    write_escaped(out, token);
}

impl<S: AsRef<str>, const N: usize> AttrValue for [S; N] {
    fn write_attr(&self, name: AttrName, out: &mut String) {
        write_tokens(self, name, out);
    }
}

impl<S: AsRef<str>> AttrValue for Vec<S> {
    fn write_attr(&self, name: AttrName, out: &mut String) {
        write_tokens(self, name, out);
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Attr<V> {
    name: AttrName,
    value: V,
}

pub trait AttrList {
    fn write_attrs<L: AttrList>(&self, all: &L, out: &mut String);

    #[doc(hidden)]
    fn has_merged(&self, kind: Merged) -> bool;

    #[doc(hidden)]
    fn write_merged(&self, kind: Merged, out: &mut String, first: &mut bool);
}

impl AttrList for () {
    #[inline]
    fn write_attrs<L: AttrList>(&self, _all: &L, _out: &mut String) {}

    #[inline]
    fn has_merged(&self, _kind: Merged) -> bool {
        false
    }

    #[inline]
    fn write_merged(&self, _kind: Merged, _out: &mut String, _first: &mut bool) {}
}

impl<A: AttrList, V: AttrValue> AttrList for (A, Attr<V>) {
    #[inline]
    fn write_attrs<L: AttrList>(&self, all: &L, out: &mut String) {
        let (rest, attr) = self;
        rest.write_attrs(all, out);

        match V::MERGED {
            None => attr.value.write_attr(attr.name, out),
            Some(kind) if !rest.has_merged(kind) => write_merged_attr(all, kind, out),
            Some(_) => {}
        }
    }

    #[inline]
    fn has_merged(&self, kind: Merged) -> bool {
        V::MERGED == Some(kind) || self.0.has_merged(kind)
    }

    #[inline]
    fn write_merged(&self, kind: Merged, out: &mut String, first: &mut bool) {
        let (rest, attr) = self;
        rest.write_merged(kind, out, first);

        if V::MERGED == Some(kind) {
            attr.value.write_merged(out, first);
        }
    }
}

impl<L: AttrList, R: AttrList> AttrList for Either<L, R> {
    #[inline]
    fn write_attrs<All: AttrList>(&self, all: &All, out: &mut String) {
        match self {
            Either::Left(left) => left.write_attrs(all, out),
            Either::Right(right) => right.write_attrs(all, out),
        }
    }

    #[inline]
    fn has_merged(&self, kind: Merged) -> bool {
        match self {
            Either::Left(left) => left.has_merged(kind),
            Either::Right(right) => right.has_merged(kind),
        }
    }

    #[inline]
    fn write_merged(&self, kind: Merged, out: &mut String, first: &mut bool) {
        match self {
            Either::Left(left) => left.write_merged(kind, out, first),
            Either::Right(right) => right.write_merged(kind, out, first),
        }
    }
}

fn write_merged_attr<L: AttrList>(all: &L, kind: Merged, out: &mut String) {
    let start = out.len();
    out.push_str(match kind {
        Merged::Class => " class",
        Merged::Style => " style",
    });
    out.push_str("=\"");

    let mut first = true;
    all.write_merged(kind, out, &mut first);

    if first {
        out.truncate(start);
    } else {
        out.push('"');
    }
}

macro_rules! impl_value_collections {
    ($trait:ident, $method:ident) => {
        impl<V: $trait> $trait for Option<V> {
            fn $method(&self, out: &mut String, first: &mut bool) {
                if let Some(value) = self {
                    value.$method(out, first);
                }
            }
        }

        impl<V: $trait, const N: usize> $trait for [V; N] {
            fn $method(&self, out: &mut String, first: &mut bool) {
                self.iter().for_each(|value| value.$method(out, first));
            }
        }

        impl<V: $trait> $trait for Vec<V> {
            fn $method(&self, out: &mut String, first: &mut bool) {
                self.iter().for_each(|value| value.$method(out, first));
            }
        }
    };
}

pub trait ClassValue {
    fn write_classes(&self, out: &mut String, first: &mut bool);
}

macro_rules! impl_class_strings {
    ($($ty:ty),*) => {$(
        impl ClassValue for $ty {
            #[inline]
            fn write_classes(&self, out: &mut String, first: &mut bool) {
                write_token(out, self.as_ref(), " ", first);
            }
        }
    )*};
}

string_types!(impl_class_strings!());

impl_value_collections!(ClassValue, write_classes);

#[derive(Clone, Copy, Debug)]
pub struct ClassAttr<V>(V);

impl<V: ClassValue> AttrValue for ClassAttr<V> {
    const MERGED: Option<Merged> = Some(Merged::Class);

    fn write_attr(&self, _name: AttrName, _out: &mut String) {}

    fn write_merged(&self, out: &mut String, first: &mut bool) {
        self.0.write_classes(out, first);
    }
}

pub trait StyleValue {
    fn write_styles(&self, out: &mut String, first: &mut bool);
}

pub trait CssValue {
    fn write_css(&self, out: &mut String) -> bool;
}

fn is_safe_css_value(value: &str) -> bool {
    let mut brackets = Vec::new();
    let mut quote = None;
    let mut previous = '\0';

    for c in value.chars() {
        if matches!(c, '\\' | '\n' | '\r' | '\x0C') {
            return false;
        }

        if let Some(open) = quote {
            if c == open {
                quote = None;
            }
            continue;
        }

        match c {
            ';' | '{' | '}' => return false,
            '*' if previous == '/' => return false,
            '"' | '\'' => quote = Some(c),
            '(' => brackets.push(')'),
            '[' => brackets.push(']'),
            ')' | ']' if brackets.pop() != Some(c) => return false,
            _ => {}
        }
        previous = c;
    }

    !value.is_empty() && quote.is_none() && brackets.is_empty()
}

macro_rules! impl_style_strings {
    ($($ty:ty),*) => {$(
        impl StyleValue for $ty {
            #[inline]
            fn write_styles(&self, out: &mut String, first: &mut bool) {
                let declarations = AsRef::<str>::as_ref(self).trim_end_matches(|c: char| c == ';' || c.is_whitespace());
                write_token(out, declarations, "; ", first);
            }
        }

        impl CssValue for $ty {
            #[inline]
            fn write_css(&self, out: &mut String) -> bool {
                let value = AsRef::<str>::as_ref(self).trim();
                if !is_safe_css_value(value) {
                    return false;
                }

                write_escaped(out, value);
                true
            }
        }
    )*};
}

string_types!(impl_style_strings!());

macro_rules! impl_css_numbers {
    ($($ty:ty),*) => {$(
        impl CssValue for $ty {
            #[inline]
            fn write_css(&self, out: &mut String) -> bool {
                write_display(out, self);
                true
            }
        }
    )*};
}

number_types!(impl_css_numbers!());

impl<V: CssValue> CssValue for Option<V> {
    fn write_css(&self, out: &mut String) -> bool {
        self.as_ref().is_some_and(|value| value.write_css(out))
    }
}

fn is_valid_css_property(property: &str) -> bool {
    !property.is_empty()
        && property
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

impl<V: CssValue> StyleValue for (&'static str, V) {
    fn write_styles(&self, out: &mut String, first: &mut bool) {
        let (property, value) = self;
        debug_assert!(
            is_valid_css_property(property),
            "invalid CSS property: {property:?}"
        );
        if !is_valid_css_property(property) {
            return;
        }

        let start = out.len();
        if !*first {
            out.push_str("; ");
        }
        out.push_str(property);
        out.push_str(": ");

        if value.write_css(out) {
            *first = false;
        } else {
            out.truncate(start);
        }
    }
}

impl_value_collections!(StyleValue, write_styles);

#[derive(Clone, Copy, Debug)]
pub struct StyleAttr<V>(V);

impl<V: StyleValue> AttrValue for StyleAttr<V> {
    const MERGED: Option<Merged> = Some(Merged::Style);

    fn write_attr(&self, _name: AttrName, _out: &mut String) {}

    fn write_merged(&self, out: &mut String, first: &mut bool) {
        self.0.write_styles(out, first);
    }
}

pub trait Tag {
    type Content: ContentModel;

    const PREFIX: &'static str = "";

    const ATTRS: &'static str = "";
}

pub trait ContentModel {
    const VOID: bool = false;
}

pub trait Accepts<R> {}

pub trait HtmlContent: ContentModel {}

pub trait HtmlTag: Tag {}

impl<T: Tag<Content: HtmlContent>> HtmlTag for T {}

#[derive(Clone, Copy, Debug)]
pub struct AnyContent;

#[derive(Clone, Copy, Debug)]
pub struct TextContent;

#[derive(Clone, Copy, Debug)]
pub struct NoContent;

#[derive(Clone, Copy, Debug)]
pub struct VoidContent;

impl ContentModel for AnyContent {}
impl ContentModel for TextContent {}
impl ContentModel for NoContent {}
impl ContentModel for VoidContent {
    const VOID: bool = true;
}

impl HtmlContent for AnyContent {}
impl HtmlContent for TextContent {}
impl HtmlContent for NoContent {}
impl HtmlContent for VoidContent {}

impl<R: Renderable> Accepts<R> for AnyContent {}
impl<R: TextNode> Accepts<R> for TextContent {}

const VOID_ELEMENTS: [&str; 13] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track",
    "wbr",
];

const fn contains_ignore_ascii_case(names: &[&str], name: &str) -> bool {
    let mut i = 0;
    while i < names.len() {
        if name.as_bytes().eq_ignore_ascii_case(names[i].as_bytes()) {
            return true;
        }
        i += 1;
    }

    false
}

pub struct Node<T, A = (), C = ()> {
    tag: &'static str,
    attrs: A,
    children: C,
    _tag: PhantomData<fn() -> T>,
}

impl<T, A: Clone, C: Clone> Clone for Node<T, A, C> {
    fn clone(&self) -> Self {
        Node {
            tag: self.tag,
            attrs: self.attrs.clone(),
            children: self.children.clone(),
            _tag: PhantomData,
        }
    }
}

impl<T, A: Copy, C: Copy> Copy for Node<T, A, C> {}

impl<T, A: Debug, C: Debug> Debug for Node<T, A, C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Node")
            .field("tag", &self.tag)
            .field("attrs", &self.attrs)
            .field("children", &self.children)
            .finish()
    }
}

impl<T: Tag> Node<T> {
    #[track_caller]
    pub const fn new(tag: &'static str) -> Self {
        assert!(
            !contains_ignore_ascii_case(&RESERVED_TAGS, tag),
            "reserved tag name: use the built-in constructor"
        );
        Self::builtin(tag)
    }

    #[track_caller]
    pub(crate) const fn builtin(tag: &'static str) -> Self {
        assert!(is_valid_tag_name(tag), "invalid tag name");
        assert!(
            !<T::Content as ContentModel>::VOID || contains_ignore_ascii_case(&VOID_ELEMENTS, tag),
            "only HTML void elements can have a void content model"
        );
        Node {
            tag,
            attrs: (),
            children: (),
            _tag: PhantomData,
        }
    }
}

impl<T, A, C> Node<T, A, C> {
    #[inline]
    #[track_caller]
    pub fn attr<V: AttrValue>(
        self,
        name: impl Into<AttrName>,
        value: V,
    ) -> Node<T, (A, Attr<V>), C> {
        let name = name.into();
        assert!(
            !name.eq_ignore_ascii_case("class") && !name.eq_ignore_ascii_case("style"),
            "use `.class()`/`.style()` to set `class`/`style`"
        );
        self.push_attr(name, value)
    }

    #[inline]
    fn push_attr<V: AttrValue>(self, name: AttrName, value: V) -> Node<T, (A, Attr<V>), C> {
        self.map_parts(|attrs| (attrs, Attr { name, value }), |children| children)
    }

    #[inline]
    #[track_caller]
    pub fn data<V: AttrValue>(self, key: &'static str, value: V) -> Node<T, (A, Attr<V>), C> {
        self.attr(AttrName::prefixed("data-", key), value)
    }

    #[inline]
    #[track_caller]
    pub fn aria<V: EnumeratedValue>(
        self,
        key: &'static str,
        value: V,
    ) -> Node<T, (A, Attr<Enumerated<V>>), C> {
        self.attr(AttrName::prefixed("aria-", key), Enumerated(value))
    }

    #[inline]
    pub fn class<V: ClassValue>(self, value: V) -> Node<T, (A, Attr<ClassAttr<V>>), C> {
        self.push_attr(const { AttrName::new("class") }, ClassAttr(value))
    }

    #[inline]
    #[allow(clippy::type_complexity)]
    pub fn class_when<V: ClassValue>(
        self,
        condition: bool,
        value: V,
    ) -> Node<T, (A, Attr<ClassAttr<Option<V>>>), C> {
        self.class(condition.then_some(value))
    }

    #[inline]
    pub fn class_when_or_else<V: ClassValue>(
        self,
        condition: bool,
        value: V,
        otherwise: V,
    ) -> Node<T, (A, Attr<ClassAttr<V>>), C> {
        self.class(if condition { value } else { otherwise })
    }

    #[inline]
    pub fn style<V: StyleValue>(self, value: V) -> Node<T, (A, Attr<StyleAttr<V>>), C> {
        self.push_attr(const { AttrName::new("style") }, StyleAttr(value))
    }

    #[inline]
    #[allow(clippy::type_complexity)]
    pub fn style_when<V: StyleValue>(
        self,
        condition: bool,
        value: V,
    ) -> Node<T, (A, Attr<StyleAttr<Option<V>>>), C> {
        self.style(condition.then_some(value))
    }

    #[inline]
    pub fn style_when_or_else<V: StyleValue>(
        self,
        condition: bool,
        value: V,
        otherwise: V,
    ) -> Node<T, (A, Attr<StyleAttr<V>>), C> {
        self.style(if condition { value } else { otherwise })
    }

    #[inline]
    pub fn map<R>(self, fun: impl FnOnce(Self) -> R) -> R {
        fun(self)
    }

    #[inline]
    #[allow(clippy::type_complexity)]
    pub fn map_when<A2, C2>(
        self,
        condition: bool,
        fun: impl FnOnce(Self) -> Node<T, A2, C2>,
    ) -> Node<T, Either<A2, A>, Either<C2, C>> {
        if condition {
            fun(self).map_parts(Either::Left, Either::Left)
        } else {
            self.map_parts(Either::Right, Either::Right)
        }
    }

    #[inline]
    #[allow(clippy::type_complexity)]
    pub fn map_when_or_else<A1, C1, A2, C2>(
        self,
        condition: bool,
        fun: impl FnOnce(Self) -> Node<T, A1, C1>,
        otherwise: impl FnOnce(Self) -> Node<T, A2, C2>,
    ) -> Node<T, Either<A1, A2>, Either<C1, C2>> {
        if condition {
            fun(self).map_parts(Either::Left, Either::Left)
        } else {
            otherwise(self).map_parts(Either::Right, Either::Right)
        }
    }

    #[inline]
    fn map_parts<A2, C2>(
        self,
        attrs: impl FnOnce(A) -> A2,
        children: impl FnOnce(C) -> C2,
    ) -> Node<T, A2, C2> {
        Node {
            tag: self.tag,
            attrs: attrs(self.attrs),
            children: children(self.children),
            _tag: PhantomData,
        }
    }

    #[inline]
    pub fn tag(&self) -> &'static str {
        self.tag
    }

    #[inline]
    pub(crate) fn with_content<R>(self, content: R) -> Node<T, A, R> {
        self.map_parts(|attrs| attrs, |_| content)
    }

    #[inline]
    pub(crate) fn push<R>(self, child: R) -> Node<T, A, (C, R)> {
        self.map_parts(|attrs| attrs, |children| (children, child))
    }
}

impl<T: Tag, A, C> Node<T, A, C> {
    #[inline]
    pub fn text<S: AsRef<str>>(self, text: S) -> Node<T, A, (C, Text<S>)>
    where
        T::Content: Accepts<Text<S>>,
    {
        self.push(Text(text))
    }

    #[inline]
    pub fn child<R: Renderable>(self, child: R) -> Node<T, A, (C, R)>
    where
        T::Content: Accepts<R>,
    {
        self.push(child)
    }

    #[inline]
    pub fn child_when<R: Renderable>(
        self,
        condition: bool,
        child: impl FnOnce() -> R,
    ) -> Node<T, A, (C, Option<R>)>
    where
        T::Content: Accepts<Option<R>>,
    {
        self.push(condition.then(child))
    }

    #[inline]
    pub fn child_when_or_else<L: Renderable, R: Renderable>(
        self,
        condition: bool,
        child: impl FnOnce() -> L,
        otherwise: impl FnOnce() -> R,
    ) -> Node<T, A, (C, Either<L, R>)>
    where
        T::Content: Accepts<Either<L, R>>,
    {
        self.push(if condition {
            Either::Left(child())
        } else {
            Either::Right(otherwise())
        })
    }

    #[inline]
    pub fn children<I>(self, items: I) -> Node<T, A, (C, Each<I>)>
    where
        I: IntoIterator,
        I::Item: Renderable,
        T::Content: Accepts<Each<I>>,
    {
        self.push(Each(items))
    }

    #[inline]
    pub fn children_or<I, F>(self, items: I, fallback: F) -> Node<T, A, (C, EachOr<I, F>)>
    where
        I: IntoIterator,
        I::Item: Renderable,
        F: Renderable,
        T::Content: Accepts<EachOr<I, F>>,
    {
        self.push(EachOr(items, fallback))
    }

    #[inline]
    pub fn children_join<I, S>(self, items: I, separator: S) -> Node<T, A, (C, Join<I, S>)>
    where
        I: IntoIterator,
        I::Item: Renderable,
        S: Renderable + Clone,
        T::Content: Accepts<Join<I, S>>,
    {
        self.push(Join(items, separator))
    }
}

impl<T: Tag<Content = AnyContent>, A, C> Node<T, A, C> {
    /// Unescaped.
    #[inline]
    pub fn raw<S: AsRef<str>>(self, html: S) -> Node<T, A, (C, Raw<S>)> {
        self.push(Raw(html))
    }
}

impl<T: Tag, A: AttrList, C: Renderable> Renderable for Node<T, A, C> {
    #[inline]
    fn render_to(self, out: &mut Buffer) {
        out.push_str(T::PREFIX);
        out.push('<');
        out.push_str(self.tag);

        #[cfg(debug_assertions)]
        let attrs_start = out.len();

        out.push_str(T::ATTRS);
        self.attrs.write_attrs(&self.attrs, out);

        #[cfg(debug_assertions)]
        check_duplicate_attrs(self.tag, &out[attrs_start..], str::eq_ignore_ascii_case);

        if <T::Content as ContentModel>::VOID {
            out.push_str(" />");
        } else {
            out.push('>');
            self.children.render_to(out);
            out.push_str("</");
            out.push_str(self.tag);
            out.push('>');
        }

        out.element_closed();
    }
}

impl<T: Tag, A: AttrList, C: Renderable> From<Node<T, A, C>> for String {
    fn from(element: Node<T, A, C>) -> Self {
        element.render()
    }
}

impl<T: Tag, A: AttrList + Clone, C: Renderable + Clone> Display for Node<T, A, C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.clone().render())
    }
}

#[cfg(debug_assertions)]
pub(crate) fn check_duplicate_attrs(tag: &str, attrs: &str, same: fn(&str, &str) -> bool) {
    let mut names: Vec<&str> = Vec::new();
    let mut rest = attrs;

    while let Some(start) = rest.find(|c: char| c != ' ') {
        rest = &rest[start..];
        let end = rest.find([' ', '=']).unwrap_or(rest.len());
        let name = &rest[..end];

        assert!(
            !names.iter().any(|other| same(other, name)),
            "attribute `{name}` set more than once on <{tag}>"
        );
        names.push(name);

        rest = &rest[end..];
        if let Some(value) = rest.strip_prefix("=\"") {
            rest = value.find('"').map_or("", |close| &value[close + 1..]);
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Custom;

impl Tag for Custom {
    type Content = AnyContent;
}

#[track_caller]
pub const fn custom(tag: &'static str) -> Node<Custom> {
    Node::new(tag)
}

pub trait HasAttributes: Sized {
    type With<V>: HasAttributes;

    #[track_caller]
    fn attr<V: AttrValue>(self, name: impl Into<AttrName>, value: V) -> Self::With<V>;
}

impl<T, A, C> HasAttributes for Node<T, A, C> {
    type With<V> = Node<T, (A, Attr<V>), C>;

    #[inline]
    fn attr<V: AttrValue>(self, name: impl Into<AttrName>, value: V) -> Self::With<V> {
        Node::attr(self, name, value)
    }
}

fn write_raw_text(out: &mut String, src: &str, guard_comments: bool, lt_escape: &str) {
    let bytes = src.as_bytes();
    let mut start = 0;

    for (i, _) in src.match_indices('<') {
        let rest = &bytes[i + 1..];
        let closes = rest.first() == Some(&b'/');
        let opens_comment = guard_comments && rest.starts_with(b"!--");

        if closes || opens_comment {
            out.push_str(&src[start..i]);
            out.push_str(lt_escape);
            start = i + 1;
        }
    }

    out.push_str(&src[start..]);
}

#[derive(Clone, Copy, Debug)]
pub struct Js<S>(pub(crate) S);

impl<S: AsRef<str>> Renderable for Js<S> {
    fn render_to(self, out: &mut Buffer) {
        write_raw_text(out, self.0.as_ref(), true, "\\x3C");
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Css<S>(pub(crate) S);

impl<S: AsRef<str>> Renderable for Css<S> {
    fn render_to(self, out: &mut Buffer) {
        write_raw_text(out, self.0.as_ref(), false, "\\3C ");
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Json<S>(pub(crate) S);

impl<S: AsRef<str>> Renderable for Json<S> {
    fn render_to(self, out: &mut Buffer) {
        write_replacing(out, self.0.as_ref(), |b| match b {
            b'<' => Some("\\u003c"),
            b'>' => Some("\\u003e"),
            b'&' => Some("\\u0026"),
            _ => None,
        });
    }
}
