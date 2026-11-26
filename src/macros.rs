macro_rules! attrs {
    (impl $(<$generic:ident: $bound:path>)? for $target:ty { $($(#[$meta:meta])* $method:ident $(: $kind:ident)? => $name:literal),* $(,)? }) => {
        impl<$($generic: $bound,)? Attrs, Children> $crate::core::Node<$target, Attrs, Children> {
            $(attrs!(@method $target; $(#[$meta])* $method $(: $kind)? => $name);)*
        }
    };
    (@method $target:ty; $(#[$meta:meta])* $method:ident => $name:literal) => {
        $(#[$meta])*
        #[inline]
        pub fn $method<V: $crate::core::AttrValue>(self, value: V) -> $crate::core::Node<$target, (Attrs, $crate::core::Attr<V>), Children> {
            self.attr(const { $crate::core::AttrName::new($name) }, value)
        }
    };
    (@method $target:ty; $(#[$meta:meta])* $method:ident: enumerated => $name:literal) => {
        $(#[$meta])*
        #[inline]
        pub fn $method<V: $crate::core::EnumeratedValue>(self, value: V) -> $crate::core::Node<$target, (Attrs, $crate::core::Attr<$crate::core::Enumerated<V>>), Children> {
            self.attr(const { $crate::core::AttrName::new($name) }, $crate::core::Enumerated(value))
        }
    };
    (@method $target:ty; $(#[$meta:meta])* $method:ident: bool => $name:literal) => {
        $(#[$meta])*
        #[inline]
        pub fn $method(self, value: bool) -> $crate::core::Node<$target, (Attrs, $crate::core::Attr<bool>), Children> {
            self.attr(const { $crate::core::AttrName::new($name) }, value)
        }
    };
    (@method $target:ty; $(#[$meta:meta])* $method:ident: $ty:ident => $name:literal) => {
        $(#[$meta])*
        #[inline]
        pub fn $method<V: $crate::core::StrValue>(self, value: V) -> $crate::core::Node<$target, (Attrs, $crate::core::Attr<V>), Children> {
            self.attr(const { $crate::core::AttrName::new($name) }, value)
        }
    };
}

macro_rules! elements {
    ($($(#[$meta:meta])* $tag:ident $(= $name:literal)? => $marker:ident: $kind:ident $(+ $extra:ident)* $({ $($attrs:tt)* })?;)*) => {$(
        #[derive(Clone, Copy, Debug)]
        pub struct $marker;

        $(#[$meta])*
        #[inline]
        pub const fn $tag() -> $crate::core::Node<$marker> {
            const { $crate::core::Node::builtin(elements!(@name $tag $(, $name)?)) }
        }

        elements!(@kind $marker: $kind);
        $(impl $extra for $marker {})*

        $(attrs!(impl for $marker { $($attrs)* });)?
    )*};
    (@name $tag:ident) => { stringify!($tag) };
    (@name $tag:ident, $name:literal) => { $name };
    (@kind $marker:ident: children) => { elements!(@tag $marker: $crate::core::AnyContent); };
    (@kind $marker:ident: text) => { elements!(@tag $marker: $crate::core::TextContent); };
    (@kind $marker:ident: void) => { elements!(@tag $marker: $crate::core::VoidContent); };
    (@kind $marker:ident: none) => { elements!(@tag $marker: $crate::core::NoContent); };
    (@kind $marker:ident: svg) => { elements!(@tag $marker: $crate::svg::SvgContent); };
    (@kind $marker:ident: svg_text) => { elements!(@tag $marker: $crate::svg::SvgTextContent); };
    (@kind $marker:ident: foreign) => { elements!(@tag $marker: $crate::svg::ForeignContent); };
    (@tag $marker:ident: $content:path) => {
        impl $crate::core::Tag for $marker {
            type Content = $content;
        }
    };
}

macro_rules! attr_enums {
    ($($(#[$meta:meta])* $name:ident { $($(#[$variant_meta:meta])* $variant:ident => $value:literal),* $(,)? })*) => {$(
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum $name {
            $($(#[$variant_meta])* $variant),*
        }

        impl $name {
            pub const fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $value),*
                }
            }
        }

        impl AsRef<str> for $name {
            fn as_ref(&self) -> &str {
                self.as_str()
            }
        }

        impl $crate::core::AttrValue for $name {
            #[inline]
            fn write_attr(&self, name: $crate::core::AttrName, out: &mut String) {
                $crate::core::AttrValue::write_attr(&self.as_str(), name, out);
            }
        }

        impl $crate::core::StrValue for $name {}

        impl $crate::core::EnumeratedValue for $name {
            #[inline]
            fn write_enumerated(&self, name: $crate::core::AttrName, out: &mut String) {
                $crate::core::AttrValue::write_attr(&self.as_str(), name, out);
            }
        }
    )*};
}
