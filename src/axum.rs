use axum_core::response::{IntoResponse, Response};
use http::header::{CONTENT_TYPE, HeaderValue};

use crate::core::{AttrList, HtmlTag, Node, Renderable};

const TEXT_HTML: HeaderValue = HeaderValue::from_static("text/html; charset=utf-8");

#[derive(Clone, Copy, Debug)]
pub struct HtmlResponse<R>(pub R);

impl<R: Renderable> IntoResponse for HtmlResponse<R> {
    fn into_response(self) -> Response {
        ([(CONTENT_TYPE, TEXT_HTML)], self.0.render()).into_response()
    }
}

impl<T: HtmlTag, A: AttrList, C: Renderable> IntoResponse for Node<T, A, C> {
    fn into_response(self) -> Response {
        HtmlResponse(self).into_response()
    }
}

#[cfg(feature = "htmx")]
pub use htmx::{HxRequest, HxRequestType, HxResponse};

#[cfg(feature = "htmx")]
mod htmx {
    use std::convert::Infallible;

    use axum_core::extract::FromRequestParts;
    use axum_core::response::{IntoResponse, IntoResponseParts, Response, ResponseParts};
    use http::StatusCode;
    use http::header::{HeaderMap, HeaderName, HeaderValue, VARY};
    use http::request::Parts;

    const HX_REQUEST: HeaderName = HeaderName::from_static("hx-request");
    const HX_REQUEST_TYPE: HeaderName = HeaderName::from_static("hx-request-type");
    const HX_BOOSTED: HeaderName = HeaderName::from_static("hx-boosted");
    const HX_HISTORY_RESTORE_REQUEST: HeaderName =
        HeaderName::from_static("hx-history-restore-request");
    const HX_CURRENT_URL: HeaderName = HeaderName::from_static("hx-current-url");
    const HX_SOURCE: HeaderName = HeaderName::from_static("hx-source");
    const HX_TARGET: HeaderName = HeaderName::from_static("hx-target");

    const HX_LOCATION: HeaderName = HeaderName::from_static("hx-location");
    const HX_PUSH_URL: HeaderName = HeaderName::from_static("hx-push-url");
    const HX_REDIRECT: HeaderName = HeaderName::from_static("hx-redirect");
    const HX_REFRESH: HeaderName = HeaderName::from_static("hx-refresh");
    const HX_REPLACE_URL: HeaderName = HeaderName::from_static("hx-replace-url");
    const HX_RESELECT: HeaderName = HeaderName::from_static("hx-reselect");
    const HX_RESWAP: HeaderName = HeaderName::from_static("hx-reswap");
    const HX_RETARGET: HeaderName = HeaderName::from_static("hx-retarget");
    const HX_TRIGGER: HeaderName = HeaderName::from_static("hx-trigger");

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum HxRequestType {
        Full,
        Partial,
    }

    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct HxRequest {
        pub is_htmx: bool,
        pub request_type: Option<HxRequestType>,
        pub boosted: bool,
        pub history_restore: bool,
        pub current_url: Option<String>,
        pub source: Option<String>,
        pub target: Option<String>,
    }

    impl HxRequest {
        pub fn from_headers(headers: &HeaderMap) -> Self {
            let text = |name: &HeaderName| {
                headers
                    .get(name)
                    .and_then(|value| value.to_str().ok())
                    .map(str::to_owned)
            };
            let flag = |name: &HeaderName| headers.get(name).is_some_and(|value| value == "true");
            let request_type =
                headers
                    .get(HX_REQUEST_TYPE)
                    .and_then(|value| match value.as_bytes() {
                        b"full" => Some(HxRequestType::Full),
                        b"partial" => Some(HxRequestType::Partial),
                        _ => None,
                    });

            Self {
                is_htmx: flag(&HX_REQUEST),
                request_type,
                boosted: flag(&HX_BOOSTED),
                history_restore: flag(&HX_HISTORY_RESTORE_REQUEST),
                current_url: text(&HX_CURRENT_URL),
                source: text(&HX_SOURCE),
                target: text(&HX_TARGET),
            }
        }

        pub fn wants_partial(&self) -> bool {
            match self.request_type {
                Some(request_type) => self.is_htmx && request_type == HxRequestType::Partial,
                None => self.is_htmx && !self.boosted && !self.history_restore,
            }
        }
    }

    impl<S: Send + Sync> FromRequestParts<S> for HxRequest {
        type Rejection = Infallible;

        async fn from_request_parts(
            parts: &mut Parts,
            _state: &S,
        ) -> Result<Self, Self::Rejection> {
            Ok(Self::from_headers(&parts.headers))
        }
    }

    #[derive(Clone, Debug, Default)]
    #[must_use]
    pub struct HxResponse {
        headers: Vec<(HeaderName, String)>,
        vary: bool,
    }

    fn is_script_url(url: &str) -> bool {
        let scheme: String = url
            .trim_start_matches(|c: char| c <= ' ')
            .chars()
            .filter(|c| !matches!(c, '\t' | '\n' | '\r'))
            .take_while(|&c| c != ':')
            .collect();

        url.contains(':')
            && (scheme.eq_ignore_ascii_case("javascript") || scheme.eq_ignore_ascii_case("js"))
    }

    impl HxResponse {
        pub fn new() -> Self {
            Self::default()
        }

        fn header(mut self, name: HeaderName, value: impl Into<String>) -> Self {
            self.headers.push((name, value.into()));
            self
        }

        pub fn location(self, url: impl Into<String>) -> Self {
            self.header(HX_LOCATION, url)
        }

        pub fn push_url(self, url: impl Into<String>) -> Self {
            self.header(HX_PUSH_URL, url)
        }

        pub fn replace_url(self, url: impl Into<String>) -> Self {
            self.header(HX_REPLACE_URL, url)
        }

        pub fn redirect(self, url: impl Into<String>) -> Self {
            self.header(HX_REDIRECT, url)
        }

        pub fn refresh(self) -> Self {
            self.header(HX_REFRESH, "true")
        }

        pub fn reselect(self, selector: impl Into<String>) -> Self {
            self.header(HX_RESELECT, selector)
        }

        pub fn reswap(self, swap: impl AsRef<str>) -> Self {
            self.header(HX_RESWAP, swap.as_ref())
        }

        pub fn retarget(self, target: impl AsRef<str>) -> Self {
            self.header(HX_RETARGET, target.as_ref())
        }

        pub fn trigger(self, events: impl Into<String>) -> Self {
            self.header(HX_TRIGGER, events)
        }

        pub fn vary(mut self) -> Self {
            self.vary = true;
            self
        }
    }

    fn header_value(name: &HeaderName, value: String) -> Option<HeaderValue> {
        let is_url = [HX_LOCATION, HX_REDIRECT, HX_PUSH_URL, HX_REPLACE_URL].contains(name);
        if !value.is_ascii() || (is_url && is_script_url(&value)) {
            return None;
        }

        HeaderValue::try_from(value).ok()
    }

    impl IntoResponseParts for HxResponse {
        type Error = StatusCode;

        fn into_response_parts(self, mut res: ResponseParts) -> Result<ResponseParts, Self::Error> {
            for (name, value) in self.headers {
                // htmx swaps error bodies into the page
                let value = header_value(&name, value).ok_or(StatusCode::INTERNAL_SERVER_ERROR)?;

                if name == HX_TRIGGER {
                    res.headers_mut().append(name, value);
                } else {
                    res.headers_mut().insert(name, value);
                }
            }

            if self.vary {
                res.headers_mut().append(
                    VARY,
                    HeaderValue::from_static("HX-Request, HX-Request-Type"),
                );
            }

            Ok(res)
        }
    }

    impl IntoResponse for HxResponse {
        fn into_response(self) -> Response {
            (self, ()).into_response()
        }
    }
}

#[cfg(feature = "datastar")]
pub use datastar::{DatastarRequest, Events, ReadSignals, SSE_HEADERS};

#[cfg(feature = "datastar")]
mod datastar {
    use std::convert::Infallible;
    use std::fmt::{Display, Write as _};

    use axum_core::extract::{FromRequest, FromRequestParts, Request};
    use axum_core::response::{IntoResponse, Response};
    use http::header::{CACHE_CONTROL, CONTENT_TYPE, HeaderName, HeaderValue};
    use http::request::Parts;
    use http::{Method, StatusCode};
    use serde::de::DeserializeOwned;

    use crate::datastar::{PatchElements, PatchSignals};

    const DATASTAR_REQUEST: HeaderName = HeaderName::from_static("datastar-request");
    const SIGNALS_PARAM: &str = "datastar";

    pub const SSE_HEADERS: [(HeaderName, HeaderValue); 2] = [
        (CONTENT_TYPE, HeaderValue::from_static("text/event-stream")),
        (CACHE_CONTROL, HeaderValue::from_static("no-cache")),
    ];

    #[derive(Clone, Debug)]
    pub struct Events<I>(pub I);

    impl<I: IntoIterator<Item: Display>> IntoResponse for Events<I> {
        fn into_response(self) -> Response {
            let body = self.0.into_iter().fold(String::new(), |mut body, event| {
                let _ = write!(body, "{event}");
                body
            });
            (SSE_HEADERS, body).into_response()
        }
    }

    impl IntoResponse for PatchElements {
        fn into_response(self) -> Response {
            Events([self]).into_response()
        }
    }

    impl IntoResponse for PatchSignals {
        fn into_response(self) -> Response {
            Events([self]).into_response()
        }
    }

    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct DatastarRequest {
        pub is_datastar: bool,
    }

    impl<S: Send + Sync> FromRequestParts<S> for DatastarRequest {
        type Rejection = Infallible;

        async fn from_request_parts(
            parts: &mut Parts,
            _state: &S,
        ) -> Result<Self, Self::Rejection> {
            Ok(Self {
                is_datastar: parts
                    .headers
                    .get(DATASTAR_REQUEST)
                    .is_some_and(|v| v == "true"),
            })
        }
    }

    /// Signals sent by a Datastar request: the `datastar` query parameter for
    /// GET/DELETE, otherwise the JSON body. A missing parameter reads as `null`,
    /// so `ReadSignals<Option<T>>` yields `None`.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct ReadSignals<T>(pub T);

    fn percent_decode(src: &str) -> Option<String> {
        let mut out = Vec::with_capacity(src.len());
        let mut bytes = src.bytes();
        while let Some(b) = bytes.next() {
            out.push(match b {
                b'+' => b' ',
                b'%' => {
                    let mut hex = || char::from(bytes.next()?).to_digit(16);
                    u8::try_from(hex()? * 16 + hex()?).ok()?
                }
                b => b,
            });
        }
        String::from_utf8(out).ok()
    }

    fn query_signals(query: &str) -> Option<Option<String>> {
        query
            .split('&')
            .find_map(|pair| pair.strip_prefix(SIGNALS_PARAM)?.strip_prefix('='))
            .map(percent_decode)
    }

    fn bad_request(message: impl Display) -> Response {
        (StatusCode::BAD_REQUEST, message.to_string()).into_response()
    }

    impl<T: DeserializeOwned, S: Send + Sync> FromRequest<S> for ReadSignals<T> {
        type Rejection = Response;

        async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
            let signals = if matches!(*req.method(), Method::GET | Method::DELETE) {
                match req.uri().query().and_then(query_signals) {
                    None => serde_json::from_str("null"),
                    Some(Some(json)) => serde_json::from_str(&json),
                    Some(None) => return Err(bad_request("invalid `datastar` query parameter")),
                }
            } else {
                let body = String::from_request(req, state)
                    .await
                    .map_err(IntoResponse::into_response)?;
                serde_json::from_str(&body)
            };

            signals.map(Self).map_err(bad_request)
        }
    }
}
