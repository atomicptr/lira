//! ```compile_fail
//! use lira::prelude::*;
//!
//! let _ = lira::svg::svg().child(style().css("a{}"));
//! ```

use crate::core::{
    self, Accepts, AttrList, ContentModel, Node, Renderable, Tag, TextNode, node_combinators,
    number_types, string_types,
};
use crate::xml::{Document, document};

#[derive(Clone, Copy, Debug)]
pub struct SvgContent;

#[derive(Clone, Copy, Debug)]
pub struct SvgTextContent;

#[derive(Clone, Copy, Debug)]
pub struct ForeignContent;

pub trait SvgContentModel: ContentModel {}

impl ContentModel for SvgContent {}
impl ContentModel for SvgTextContent {}
impl ContentModel for ForeignContent {}

impl SvgContentModel for SvgContent {}
impl SvgContentModel for SvgTextContent {}
impl SvgContentModel for ForeignContent {}

impl<R: SvgNode> Accepts<R> for SvgContent {}
impl<R: TextNode> Accepts<R> for SvgTextContent {}
impl<R: Renderable> Accepts<R> for ForeignContent {}

pub trait SvgElement: Tag {}

impl<T: Tag<Content: SvgContentModel>> SvgElement for T {}

pub trait SvgNode: Renderable {}

impl<T: SvgElement, A: AttrList, C: Renderable> SvgNode for Node<T, A, C> {}
impl<S: AsRef<str>> SvgNode for core::Text<S> {}
node_combinators!(SvgNode);

macro_rules! impl_svg_text {
    ($($ty:ty),*) => {$(
        impl SvgNode for $ty {}
    )*};
}

string_types!(impl_svg_text!());
number_types!(impl_svg_text!());

attrs!(impl<T: SvgElement> for T {
    clip_path => "clip-path",
    clip_rule => "clip-rule",
    color => "color",
    display => "display",
    fill => "fill",
    fill_opacity => "fill-opacity",
    fill_rule => "fill-rule",
    filter => "filter",
    font_family => "font-family",
    font_size => "font-size",
    font_weight => "font-weight",
    mask => "mask",
    opacity => "opacity",
    stroke => "stroke",
    stroke_dasharray => "stroke-dasharray",
    stroke_dashoffset => "stroke-dashoffset",
    stroke_linecap => "stroke-linecap",
    stroke_linejoin => "stroke-linejoin",
    stroke_opacity => "stroke-opacity",
    stroke_width => "stroke-width",
    transform => "transform",
    visibility => "visibility",
});

#[derive(Clone, Copy, Debug)]
pub struct Svg;

#[inline]
pub const fn svg() -> Node<Svg> {
    const { Node::builtin("svg") }
}

impl Tag for Svg {
    type Content = SvgContent;
    const ATTRS: &'static str = r#" xmlns="http://www.w3.org/2000/svg""#;
}

attrs!(impl for Svg {
    height => "height",
    preserve_aspect_ratio => "preserveAspectRatio",
    view_box => "viewBox",
    width => "width",
    x => "x",
    y => "y",
});

elements! {
    a => A: svg {
        href => "href",
        target => "target",
    };
    defs => Defs: svg;
    desc => Desc: svg_text;
    g => G: svg;
    marker => Marker: svg {
        marker_height => "markerHeight",
        marker_units => "markerUnits",
        marker_width => "markerWidth",
        orient => "orient",
        ref_x => "refX",
        ref_y => "refY",
        view_box => "viewBox",
    };
    pattern => Pattern: svg {
        height => "height",
        pattern_content_units => "patternContentUnits",
        pattern_transform => "patternTransform",
        pattern_units => "patternUnits",
        view_box => "viewBox",
        width => "width",
        x => "x",
        y => "y",
    };
    switch => Switch: svg;
    symbol => Symbol: svg {
        height => "height",
        preserve_aspect_ratio => "preserveAspectRatio",
        view_box => "viewBox",
        width => "width",
    };
    title => Title: svg_text;
    use_ = "use" => Use: svg {
        height => "height",
        href => "href",
        width => "width",
        x => "x",
        y => "y",
    };

    circle => Circle: svg {
        cx => "cx",
        cy => "cy",
        r => "r",
    };
    ellipse => Ellipse: svg {
        cx => "cx",
        cy => "cy",
        rx => "rx",
        ry => "ry",
    };
    line => Line: svg {
        x1 => "x1",
        x2 => "x2",
        y1 => "y1",
        y2 => "y2",
    };
    path => Path: svg {
        d => "d",
        path_length => "pathLength",
    };
    polygon => Polygon: svg {
        points => "points",
    };
    polyline => Polyline: svg {
        points => "points",
    };
    rect => Rect: svg {
        height => "height",
        rx => "rx",
        ry => "ry",
        width => "width",
        x => "x",
        y => "y",
    };

    text => Text: svg {
        dx => "dx",
        dy => "dy",
        text_anchor => "text-anchor",
        x => "x",
        y => "y",
    };
    text_path = "textPath" => TextPath: svg {
        href => "href",
        start_offset => "startOffset",
    };
    tspan => Tspan: svg {
        dx => "dx",
        dy => "dy",
        x => "x",
        y => "y",
    };

    clip_path_element = "clipPath" => ClipPath: svg {
        clip_path_units => "clipPathUnits",
    };
    linear_gradient = "linearGradient" => LinearGradient: svg {
        gradient_transform => "gradientTransform",
        gradient_units => "gradientUnits",
        href => "href",
        spread_method => "spreadMethod",
        x1 => "x1",
        x2 => "x2",
        y1 => "y1",
        y2 => "y2",
    };
    mask_element = "mask" => Mask: svg {
        height => "height",
        mask_content_units => "maskContentUnits",
        mask_units => "maskUnits",
        width => "width",
        x => "x",
        y => "y",
    };
    radial_gradient = "radialGradient" => RadialGradient: svg {
        cx => "cx",
        cy => "cy",
        fr => "fr",
        fx => "fx",
        fy => "fy",
        gradient_transform => "gradientTransform",
        gradient_units => "gradientUnits",
        href => "href",
        r => "r",
        spread_method => "spreadMethod",
    };
    stop => Stop: svg {
        offset => "offset",
        stop_color => "stop-color",
        stop_opacity => "stop-opacity",
    };

    foreign_object = "foreignObject" => ForeignObject: foreign {
        height => "height",
        width => "width",
        x => "x",
        y => "y",
    };
    image => Image: svg {
        height => "height",
        href => "href",
        preserve_aspect_ratio => "preserveAspectRatio",
        width => "width",
        x => "x",
        y => "y",
    };
}

impl<A: AttrList, C: Renderable> Node<Svg, A, C> {
    #[inline]
    pub fn standalone(self) -> Document<Self> {
        document(self)
    }
}
