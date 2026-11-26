//! ```compile_fail
//! use lira::prelude::*;
//!
//! let _ = lira::xml::element("a").child(input().disabled(true));
//! ```

use crate::core::{
    Buffer, Each, Raw, Renderable, each, node_combinators, number_types, string_types,
    write_display,
};

const XML_DECLARATION: &str = r#"<?xml version="1.0" encoding="UTF-8"?>"#;
const CDATA_END: &str = "]]>";

#[derive(Clone, Copy, PartialEq, Eq)]
enum XmlContext {
    Attribute,
    Text,
    CData,
}

fn write_xml_text(out: &mut String, src: &str, context: XmlContext) {
    let markup = context != XmlContext::CData;
    let attribute = context == XmlContext::Attribute;
    let mut start = 0;

    for (i, c) in src.char_indices() {
        let replacement = match c {
            '&' if markup => "&amp;",
            '<' if markup => "&lt;",
            '>' if markup => "&gt;",
            '"' if markup => "&quot;",
            '\'' if markup => "&apos;",
            '\t' if attribute => "&#9;",
            '\n' if attribute => "&#10;",
            '\r' if markup => "&#13;",
            '\t' | '\n' | '\r' => continue,
            '\u{0}'..='\u{1F}' | '\u{FFFE}' | '\u{FFFF}' => "\u{FFFD}",
            _ => continue,
        };

        out.push_str(&src[start..i]);
        out.push_str(replacement);
        start = i + c.len_utf8();
    }

    out.push_str(&src[start..]);
}

const fn is_name_start_char(c: char) -> bool {
    matches!(c,
        ':' | 'A'..='Z' | '_' | 'a'..='z'
        | '\u{C0}'..='\u{D6}' | '\u{D8}'..='\u{F6}' | '\u{F8}'..='\u{2FF}' | '\u{370}'..='\u{37D}'
        | '\u{37F}'..='\u{1FFF}' | '\u{200C}'..='\u{200D}' | '\u{2070}'..='\u{218F}' | '\u{2C00}'..='\u{2FEF}'
        | '\u{3001}'..='\u{D7FF}' | '\u{F900}'..='\u{FDCF}' | '\u{FDF0}'..='\u{FFFD}' | '\u{10000}'..='\u{EFFFF}'
    )
}

const fn is_name_char(c: char) -> bool {
    is_name_start_char(c)
        || matches!(c, '-' | '.' | '0'..='9' | '\u{B7}' | '\u{300}'..='\u{36F}' | '\u{203F}'..='\u{2040}')
}

const fn decode_char(bytes: &[u8], i: usize) -> (char, usize) {
    let first = bytes[i] as u32;
    let (mut code, len) = match first {
        0x00..=0x7F => (first, 1),
        0xC0..=0xDF => (first & 0x1F, 2),
        0xE0..=0xEF => (first & 0x0F, 3),
        _ => (first & 0x07, 4),
    };

    let mut j = 1;
    while j < len {
        code = (code << 6) | (bytes[i + j] as u32 & 0x3F);
        j += 1;
    }

    match char::from_u32(code) {
        Some(c) => (c, len),
        None => ('\u{FFFD}', len),
    }
}

pub const fn is_valid_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    if bytes.is_empty() || bytes[0] == b':' || bytes[bytes.len() - 1] == b':' {
        return false;
    }

    let mut colons = 0;
    let mut i = 0;
    while i < bytes.len() {
        let (c, len) = decode_char(bytes, i);
        let valid = if i == 0 {
            is_name_start_char(c)
        } else {
            is_name_char(c)
        };
        if !valid {
            return false;
        }

        if c == ':' {
            colons += 1;
        }
        i += len;
    }

    colons <= 1
}

#[track_caller]
const fn validated(name: &'static str) -> &'static str {
    assert!(is_valid_name(name), "invalid XML name");
    name
}

#[derive(Clone, Copy, Debug)]
pub struct Element<A = (), C = ()> {
    name: &'static str,
    attrs: A,
    children: C,
}

#[derive(Clone, Copy, Debug)]
pub struct Attr<V> {
    name: &'static str,
    value: V,
}

pub trait XmlAttrList {
    fn write_attrs(self, out: &mut String);
}

impl XmlAttrList for () {
    #[inline]
    fn write_attrs(self, _out: &mut String) {}
}

impl<A: XmlAttrList, V: XmlValue> XmlAttrList for (A, Attr<V>) {
    #[inline]
    fn write_attrs(self, out: &mut String) {
        let (rest, attr) = self;
        rest.write_attrs(out);
        attr.value.write_attr(attr.name, out);
    }
}

pub trait XmlValue {
    fn write_value(self, out: &mut String);

    #[inline]
    fn write_attr(self, name: &str, out: &mut String)
    where
        Self: Sized,
    {
        out.push(' ');
        out.push_str(name);
        out.push_str("=\"");
        self.write_value(out);
        out.push('"');
    }
}

impl<V: XmlValue> XmlValue for Option<V> {
    #[inline]
    fn write_value(self, out: &mut String) {
        if let Some(value) = self {
            value.write_value(out);
        }
    }

    #[inline]
    fn write_attr(self, name: &str, out: &mut String) {
        if let Some(value) = self {
            value.write_attr(name, out);
        }
    }
}

macro_rules! impl_xml_values {
    ($write:ident: $($ty:ty),* $(,)?) => {$(
        impl XmlValue for $ty {
            #[inline]
            fn write_value(self, out: &mut String) {
                $write(out, &self);
            }
        }
    )*};
}

fn write_attr_str(out: &mut String, value: &impl AsRef<str>) {
    write_xml_text(out, value.as_ref(), XmlContext::Attribute);
}

string_types!(impl_xml_values!(write_attr_str:));
number_types!(impl_xml_values!(write_display:));
impl_xml_values!(write_display: bool);

pub trait XmlNode: Renderable {}

impl<A: XmlAttrList> XmlNode for Element<A> {}
impl<A: XmlAttrList, C: Renderable, R: Renderable> XmlNode for Element<A, (C, R)> {}
impl<S: AsRef<str>> XmlNode for Text<S> {}
impl<S: AsRef<str>> XmlNode for CData<S> {}
impl<S: AsRef<str>> XmlNode for Raw<S> {}
node_combinators!(XmlNode);

macro_rules! impl_xml_numbers {
    ($($ty:ty),*) => {$(
        impl XmlNode for $ty {}
    )*};
}

number_types!(impl_xml_numbers!());

#[derive(Clone, Copy, Debug)]
pub struct Text<S>(S);

impl<S: AsRef<str>> Renderable for Text<S> {
    #[inline]
    fn render_to(self, out: &mut Buffer) {
        write_xml_text(out, self.0.as_ref(), XmlContext::Text);
    }
}

#[derive(Clone, Copy, Debug)]
pub struct CData<S>(S);

pub fn cdata<S: AsRef<str>>(text: S) -> CData<S> {
    CData(text)
}

impl<S: AsRef<str>> Renderable for CData<S> {
    fn render_to(self, out: &mut Buffer) {
        out.push_str("<![CDATA[");
        for (i, line) in self.0.as_ref().split('\r').enumerate() {
            if i > 0 {
                out.push_str("]]>&#13;<![CDATA[");
            }

            for (j, part) in line.split(CDATA_END).enumerate() {
                if j > 0 {
                    out.push_str("]]]]><![CDATA[>");
                }
                write_xml_text(out, part, XmlContext::CData);
            }
        }
        out.push_str(CDATA_END);
    }
}

#[track_caller]
pub const fn element(name: &'static str) -> Element {
    Element {
        name: validated(name),
        attrs: (),
        children: (),
    }
}

pub fn document<R: Renderable>(root: R) -> Document<R> {
    Document(root)
}

#[derive(Clone, Copy, Debug)]
pub struct Document<R>(R);

impl<R: Renderable> Renderable for Document<R> {
    fn render_to(self, out: &mut Buffer) {
        out.push_str(XML_DECLARATION);
        self.0.render_to(out);
    }
}

impl<A, C> Element<A, C> {
    #[inline]
    #[track_caller]
    pub fn attr<V: XmlValue>(self, name: &'static str, value: V) -> Element<(A, Attr<V>), C> {
        Element {
            name: self.name,
            attrs: (
                self.attrs,
                Attr {
                    name: validated(name),
                    value,
                },
            ),
            children: self.children,
        }
    }

    #[inline]
    fn push<R>(self, child: R) -> Element<A, (C, R)> {
        Element {
            name: self.name,
            attrs: self.attrs,
            children: (self.children, child),
        }
    }

    #[inline]
    pub fn child<R: XmlNode>(self, child: R) -> Element<A, (C, R)> {
        self.push(child)
    }

    #[inline]
    pub fn children<I>(self, items: I) -> Element<A, (C, Each<I>)>
    where
        I: IntoIterator,
        I::Item: XmlNode,
    {
        self.push(each(items))
    }

    #[inline]
    pub fn text<S: AsRef<str>>(self, text: S) -> Element<A, (C, Text<S>)> {
        self.push(Text(text))
    }

    /// Unescaped.
    #[inline]
    pub fn raw<S: AsRef<str>>(self, xml: S) -> Element<A, (C, Raw<S>)> {
        self.push(Raw(xml))
    }
}

fn open_tag(name: &str, attrs: impl XmlAttrList, out: &mut String) {
    out.push('<');
    out.push_str(name);

    #[cfg(debug_assertions)]
    let attrs_start = out.len();

    attrs.write_attrs(out);

    #[cfg(debug_assertions)]
    crate::core::check_duplicate_attrs(name, &out[attrs_start..], str::eq);
}

impl<A: XmlAttrList> Renderable for Element<A> {
    #[inline]
    fn render_to(self, out: &mut Buffer) {
        open_tag(self.name, self.attrs, out);
        out.push_str(" />");
        out.element_closed();
    }
}

impl<A: XmlAttrList, C: Renderable, R: Renderable> Renderable for Element<A, (C, R)> {
    #[inline]
    fn render_to(self, out: &mut Buffer) {
        open_tag(self.name, self.attrs, out);
        out.push('>');
        self.children.render_to(out);
        out.push_str("</");
        out.push_str(self.name);
        out.push('>');
        out.element_closed();
    }
}
