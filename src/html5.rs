use crate::core::{AnyContent, Css, HtmlTag, Js, Json, Node, Raw, Tag};

attr_enums! {
    Rel {
        Alternate => "alternate",
        Author => "author",
        Bookmark => "bookmark",
        Canonical => "canonical",
        DnsPrefetch => "dns-prefetch",
        External => "external",
        Help => "help",
        Icon => "icon",
        License => "license",
        Manifest => "manifest",
        ModulePreload => "modulepreload",
        Next => "next",
        NoFollow => "nofollow",
        NoOpener => "noopener",
        NoReferrer => "noreferrer",
        Opener => "opener",
        Preconnect => "preconnect",
        Prefetch => "prefetch",
        Preload => "preload",
        Prev => "prev",
        Search => "search",
        Stylesheet => "stylesheet",
        Tag => "tag",
    }

    Target {
        Self_ => "_self",
        Blank => "_blank",
        Parent => "_parent",
        Top => "_top",
    }

    InputType {
        Button => "button",
        Checkbox => "checkbox",
        Color => "color",
        Date => "date",
        DatetimeLocal => "datetime-local",
        Email => "email",
        File => "file",
        Hidden => "hidden",
        Image => "image",
        Month => "month",
        Number => "number",
        Password => "password",
        Radio => "radio",
        Range => "range",
        Reset => "reset",
        Search => "search",
        Submit => "submit",
        Tel => "tel",
        Text => "text",
        Time => "time",
        Url => "url",
        Week => "week",
    }

    ButtonType {
        Button => "button",
        Submit => "submit",
        Reset => "reset",
    }

    FormMethod {
        Get => "get",
        Post => "post",
        Dialog => "dialog",
    }

    Loading {
        Eager => "eager",
        Lazy => "lazy",
    }

    Decoding {
        Sync => "sync",
        Async => "async",
        Auto => "auto",
    }

    CrossOrigin {
        Anonymous => "anonymous",
        UseCredentials => "use-credentials",
    }

    ReferrerPolicy {
        NoReferrer => "no-referrer",
        NoReferrerWhenDowngrade => "no-referrer-when-downgrade",
        Origin => "origin",
        OriginWhenCrossOrigin => "origin-when-cross-origin",
        SameOrigin => "same-origin",
        StrictOrigin => "strict-origin",
        StrictOriginWhenCrossOrigin => "strict-origin-when-cross-origin",
        UnsafeUrl => "unsafe-url",
    }

    FetchPriority {
        High => "high",
        Low => "low",
        Auto => "auto",
    }

    Preload {
        None => "none",
        Metadata => "metadata",
        Auto => "auto",
    }

    Direction {
        Ltr => "ltr",
        Rtl => "rtl",
        Auto => "auto",
    }

    AutoCapitalize {
        Off => "off",
        On => "on",
        Sentences => "sentences",
        Words => "words",
        Characters => "characters",
    }

    InputMode {
        None => "none",
        Text => "text",
        Decimal => "decimal",
        Numeric => "numeric",
        Tel => "tel",
        Search => "search",
        Email => "email",
        Url => "url",
    }

    EnterKeyHint {
        Enter => "enter",
        Done => "done",
        Go => "go",
        Next => "next",
        Previous => "previous",
        Search => "search",
        Send => "send",
    }

    Wrap {
        Hard => "hard",
        Soft => "soft",
    }

    TrackKind {
        Subtitles => "subtitles",
        Captions => "captions",
        Descriptions => "descriptions",
        Chapters => "chapters",
        Metadata => "metadata",
    }

    Translate {
        Yes => "yes",
        No => "no",
    }

    Scope {
        Row => "row",
        Col => "col",
        RowGroup => "rowgroup",
        ColGroup => "colgroup",
    }
}

attrs!(impl<T: Tag> for T {
    id => "id",
    lang => "lang",
    nonce => "nonce",
    tabindex => "tabindex",
});

attrs!(impl<T: HtmlTag> for T {
    accesskey => "accesskey",
    autocapitalize: AutoCapitalize => "autocapitalize",
    autofocus: bool => "autofocus",
    contenteditable: enumerated => "contenteditable",
    dir: Direction => "dir",
    draggable: enumerated => "draggable",
    enterkeyhint: EnterKeyHint => "enterkeyhint",
    hidden => "hidden",
    inert: bool => "inert",
    inputmode: InputMode => "inputmode",
    part => "part",
    popover => "popover",
    role => "role",
    slot => "slot",
    spellcheck: enumerated => "spellcheck",
    title => "title",
    translate: Translate => "translate",
});

#[derive(Clone, Copy, Debug)]
pub struct Html;

#[inline]
pub const fn html() -> Node<Html> {
    const { Node::builtin("html") }
}

impl Tag for Html {
    type Content = AnyContent;
    const PREFIX: &'static str = "<!DOCTYPE html>";
}

elements! {

    head => Head: children;
    base => Base: void {
        href => "href",
        target: Target => "target",
    };
    link => Link: void {
        as_ => "as",
        crossorigin: CrossOrigin => "crossorigin",
        fetchpriority: FetchPriority => "fetchpriority",
        href => "href",
        hreflang => "hreflang",
        integrity => "integrity",
        media => "media",
        referrerpolicy: ReferrerPolicy => "referrerpolicy",
        rel => "rel",
        sizes => "sizes",
        type_ => "type",
    };
    meta => Meta: void {
        charset => "charset",
        content => "content",
        http_equiv => "http-equiv",
        media => "media",
        name => "name",
    };
    style => Style: none {
        media => "media",
    };
    title => Title: text;

    body => Body: children;
    address => Address: children;
    article => Article: children;
    aside => Aside: children;
    footer => Footer: children;
    header => Header: children;
    h1 => H1: children;
    h2 => H2: children;
    h3 => H3: children;
    h4 => H4: children;
    h5 => H5: children;
    h6 => H6: children;
    hgroup => Hgroup: children;
    main => Main: children;
    nav => Nav: children;
    search => Search: children;
    section => Section: children;

    blockquote => Blockquote: children {
        cite => "cite",
    };
    dd => Dd: children;
    div => Div: children;
    dl => Dl: children;
    dt => Dt: children;
    figcaption => Figcaption: children;
    figure => Figure: children;
    hr => Hr: void;
    li => Li: children {
        value => "value",
    };
    menu => Menu: children;
    ol => Ol: children {
        reversed: bool => "reversed",
        start => "start",
        type_ => "type",
    };
    p => P: children;
    pre => Pre: children;
    ul => Ul: children;

    a => A: children {
        download => "download",
        href => "href",
        hreflang => "hreflang",
        ping => "ping",
        referrerpolicy: ReferrerPolicy => "referrerpolicy",
        rel => "rel",
        target: Target => "target",
        type_ => "type",
    };
    abbr => Abbr: children;
    b => B: children;
    bdi => Bdi: children;
    bdo => Bdo: children;
    br => Br: void;
    cite => Cite: children;
    code => Code: children;
    data => Data: children {
        value => "value",
    };
    dfn => Dfn: children;
    em => Em: children;
    i => I: children;
    kbd => Kbd: children;
    mark => Mark: children;
    q => Q: children {
        cite => "cite",
    };
    rp => Rp: children;
    rt => Rt: children;
    ruby => Ruby: children;
    s => S: children;
    samp => Samp: children;
    small => Small: children;
    span => Span: children;
    strong => Strong: children;
    sub => Sub: children;
    sup => Sup: children;
    time => Time: children {
        datetime => "datetime",
    };
    u => U: children;
    var => Var: children;
    wbr => Wbr: void;

    del => Del: children {
        cite => "cite",
        datetime => "datetime",
    };
    ins => Ins: children {
        cite => "cite",
        datetime => "datetime",
    };

    area => Area: void {
        alt => "alt",
        coords => "coords",
        download => "download",
        href => "href",
        referrerpolicy: ReferrerPolicy => "referrerpolicy",
        rel => "rel",
        shape => "shape",
        target: Target => "target",
    };

    audio => Audio: children {
        autoplay: bool => "autoplay",
        controls: bool => "controls",
        crossorigin: CrossOrigin => "crossorigin",
        loop_: bool => "loop",
        muted: bool => "muted",
        preload: Preload => "preload",
        src => "src",
    };
    canvas => Canvas: children {
        height => "height",
        width => "width",
    };
    embed => Embed: void {
        height => "height",
        src => "src",
        type_ => "type",
        width => "width",
    };
    iframe => Iframe: none {
        allow => "allow",
        allowfullscreen: bool => "allowfullscreen",
        height => "height",
        loading: Loading => "loading",
        name => "name",
        referrerpolicy: ReferrerPolicy => "referrerpolicy",
        sandbox => "sandbox",
        src => "src",
        srcdoc => "srcdoc",
        width => "width",
    };
    img => Img: void {
        alt => "alt",
        crossorigin: CrossOrigin => "crossorigin",
        decoding: Decoding => "decoding",
        fetchpriority: FetchPriority => "fetchpriority",
        height => "height",
        loading: Loading => "loading",
        referrerpolicy: ReferrerPolicy => "referrerpolicy",
        sizes => "sizes",
        src => "src",
        srcset => "srcset",
        width => "width",
    };
    map => Map: children {
        name => "name",
    };
    object => Object: children {
        form => "form",
        height => "height",
        name => "name",
        type_ => "type",
        width => "width",
    };
    picture => Picture: children;
    source => Source: void {
        height => "height",
        media => "media",
        sizes => "sizes",
        src => "src",
        srcset => "srcset",
        type_ => "type",
        width => "width",
    };
    track => Track: void {
        default: bool => "default",
        kind: TrackKind => "kind",
        label => "label",
        src => "src",
        srclang => "srclang",
    };
    video => Video: children {
        autoplay: bool => "autoplay",
        controls: bool => "controls",
        crossorigin: CrossOrigin => "crossorigin",
        height => "height",
        loop_: bool => "loop",
        muted: bool => "muted",
        playsinline: bool => "playsinline",
        poster => "poster",
        preload: Preload => "preload",
        src => "src",
        width => "width",
    };

    noscript => Noscript: children;
    script => Script: none {
        async_: bool => "async",
        crossorigin: CrossOrigin => "crossorigin",
        defer: bool => "defer",
        fetchpriority: FetchPriority => "fetchpriority",
        integrity => "integrity",
        nomodule: bool => "nomodule",
        referrerpolicy: ReferrerPolicy => "referrerpolicy",
        src => "src",
        type_ => "type",
    };

    caption => Caption: children;
    col => Col: void {
        span => "span",
    };
    colgroup => Colgroup: children {
        span => "span",
    };
    table => Table: children;
    tbody => Tbody: children;
    td => Td: children {
        colspan => "colspan",
        headers => "headers",
        rowspan => "rowspan",
    };
    tfoot => Tfoot: children;
    th => Th: children {
        abbr => "abbr",
        colspan => "colspan",
        headers => "headers",
        rowspan => "rowspan",
        scope: Scope => "scope",
    };
    thead => Thead: children;
    tr => Tr: children;

    button => Button: children {
        disabled: bool => "disabled",
        form => "form",
        formaction => "formaction",
        formenctype => "formenctype",
        formmethod: FormMethod => "formmethod",
        formnovalidate: bool => "formnovalidate",
        formtarget: Target => "formtarget",
        name => "name",
        popovertarget => "popovertarget",
        popovertargetaction => "popovertargetaction",
        type_: ButtonType => "type",
        value => "value",
    };
    datalist => Datalist: children;
    fieldset => Fieldset: children {
        disabled: bool => "disabled",
        form => "form",
        name => "name",
    };
    form => Form: children {
        accept_charset => "accept-charset",
        action => "action",
        autocomplete => "autocomplete",
        enctype => "enctype",
        method: FormMethod => "method",
        name => "name",
        novalidate: bool => "novalidate",
        rel => "rel",
        target: Target => "target",
    };
    input => Input: void {
        accept => "accept",
        alt => "alt",
        autocomplete => "autocomplete",
        capture => "capture",
        checked: bool => "checked",
        dirname => "dirname",
        disabled: bool => "disabled",
        form => "form",
        formaction => "formaction",
        formenctype => "formenctype",
        formmethod: FormMethod => "formmethod",
        formnovalidate: bool => "formnovalidate",
        formtarget: Target => "formtarget",
        height => "height",
        list => "list",
        max => "max",
        maxlength => "maxlength",
        min => "min",
        minlength => "minlength",
        multiple: bool => "multiple",
        name => "name",
        pattern => "pattern",
        placeholder => "placeholder",
        popovertarget => "popovertarget",
        popovertargetaction => "popovertargetaction",
        readonly: bool => "readonly",
        required: bool => "required",
        size => "size",
        src => "src",
        step => "step",
        type_: InputType => "type",
        value => "value",
        width => "width",
    };
    label => Label: children {
        for_ => "for",
    };
    legend => Legend: children;
    meter => Meter: children {
        high => "high",
        low => "low",
        max => "max",
        min => "min",
        optimum => "optimum",
        value => "value",
    };
    optgroup => Optgroup: children {
        disabled: bool => "disabled",
        label => "label",
    };
    option => OptionElement: text {
        disabled: bool => "disabled",
        label => "label",
        selected: bool => "selected",
        value => "value",
    };
    output => Output: children {
        for_ => "for",
        form => "form",
        name => "name",
    };
    progress => Progress: children {
        max => "max",
        value => "value",
    };
    select => Select: children {
        autocomplete => "autocomplete",
        disabled: bool => "disabled",
        form => "form",
        multiple: bool => "multiple",
        name => "name",
        required: bool => "required",
        size => "size",
    };
    textarea => Textarea: text {
        autocomplete => "autocomplete",
        cols => "cols",
        disabled: bool => "disabled",
        form => "form",
        maxlength => "maxlength",
        minlength => "minlength",
        name => "name",
        placeholder => "placeholder",
        readonly: bool => "readonly",
        required: bool => "required",
        rows => "rows",
        wrap: Wrap => "wrap",
    };

    details => Details: children {
        name => "name",
        open: bool => "open",
    };
    dialog => Dialog: children {
        open: bool => "open",
    };
    summary => Summary: children;

    slot => Slot: children {
        name => "name",
    };
    template => Template: children {
        shadowrootmode => "shadowrootmode",
    };
}

impl<Attrs> Node<Script, Attrs> {
    /// ```compile_fail
    /// use lira::prelude::*;
    ///
    /// let _ = script().js("a = '</scr").js("ipt>'");
    /// ```
    #[inline]
    #[track_caller]
    pub fn js<S: AsRef<str>>(self, source: S) -> Node<Script, Attrs, Js<S>> {
        assert_eq!(self.tag(), "script", "`.js()` requires a <script> tag");
        self.with_content(Js(source))
    }

    #[inline]
    pub fn json<S: AsRef<str>>(self, json: S) -> Node<Script, Attrs, Json<S>> {
        self.with_content(Json(json))
    }

    /// Unescaped.
    #[inline]
    pub fn raw<S: AsRef<str>>(self, source: S) -> Node<Script, Attrs, Raw<S>> {
        self.with_content(Raw(source))
    }
}

impl<Attrs> Node<Style, Attrs> {
    #[inline]
    #[track_caller]
    pub fn css<S: AsRef<str>>(self, source: S) -> Node<Style, Attrs, Css<S>> {
        assert_eq!(self.tag(), "style", "`.css()` requires a <style> tag");
        self.with_content(Css(source))
    }

    /// Unescaped.
    #[inline]
    pub fn raw<S: AsRef<str>>(self, source: S) -> Node<Style, Attrs, Raw<S>> {
        self.with_content(Raw(source))
    }
}
