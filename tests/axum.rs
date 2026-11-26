use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use axum::routing::get;
use http_body_util::BodyExt;
use lira::prelude::*;
use tower::ServiceExt;

async fn send(app: Router, request: Request<Body>) -> (StatusCode, header::HeaderMap, String) {
    let response = app.oneshot(request).await.expect("infallible router");
    let status = response.status();
    let headers = response.headers().clone();
    let body = response
        .into_body()
        .collect()
        .await
        .expect("in-memory body")
        .to_bytes();

    (
        status,
        headers,
        String::from_utf8(body.to_vec()).expect("utf-8 body"),
    )
}

fn get_request(uri: &str) -> Request<Body> {
    Request::get(uri)
        .body(Body::empty())
        .expect("valid request")
}

async fn page(hx: HxRequest) -> impl axum::response::IntoResponse {
    let content = p().text("content");
    let body = if hx.wants_partial() {
        Either::Left(content)
    } else {
        Either::Right(html().child(body().child(content)))
    };

    (HxResponse::new().vary(), HtmlResponse(body))
}

#[tokio::test]
async fn test_full_page_and_partial() {
    let app = Router::new().route("/", get(page));

    let (status, headers, body) = send(app.clone(), get_request("/")).await;
    assert_eq!(StatusCode::OK, status);
    assert_eq!("text/html; charset=utf-8", headers[header::CONTENT_TYPE]);
    assert_eq!("HX-Request, HX-Request-Type", headers[header::VARY]);
    assert_eq!(
        "<!DOCTYPE html><html><body><p>content</p></body></html>",
        body
    );

    let request = Request::get("/")
        .header("HX-Request", "true")
        .header("HX-Request-Type", "partial")
        .body(Body::empty())
        .expect("valid request");
    let (_, _, body) = send(app, request).await;
    assert_eq!("<p>content</p>", body);
}

#[test]
fn test_hx_request_from_headers() {
    let headers = header::HeaderMap::from_iter([
        (
            header::HeaderName::from_static("hx-request"),
            "true".parse().expect("valid value"),
        ),
        (
            header::HeaderName::from_static("hx-request-type"),
            "full".parse().expect("valid value"),
        ),
        (
            header::HeaderName::from_static("hx-boosted"),
            "true".parse().expect("valid value"),
        ),
        (
            header::HeaderName::from_static("hx-source"),
            "button#save".parse().expect("valid value"),
        ),
    ]);

    assert_eq!(
        HxRequest {
            is_htmx: true,
            request_type: Some(HxRequestType::Full),
            boosted: true,
            history_restore: false,
            current_url: None,
            source: Some("button#save".to_owned()),
            target: None,
        },
        HxRequest::from_headers(&headers)
    );
}

#[test]
fn test_wants_partial() {
    let request = |is_htmx, request_type, boosted| HxRequest {
        is_htmx,
        request_type,
        boosted,
        ..HxRequest::default()
    };

    assert!(!request(false, None, false).wants_partial());
    assert!(!request(false, Some(HxRequestType::Partial), false).wants_partial());
    assert!(request(true, None, false).wants_partial());
    assert!(request(true, Some(HxRequestType::Partial), false).wants_partial());
    assert!(!request(true, Some(HxRequestType::Full), false).wants_partial());

    assert!(!request(true, None, true).wants_partial());
    assert!(request(true, Some(HxRequestType::Partial), true).wants_partial());
}

#[tokio::test]
async fn test_hx_response_headers() {
    let app = Router::new().route(
        "/",
        get(|| async {
            (
                HxResponse::new()
                    .push_url("/items/1")
                    .reswap(HxSwap::OuterHtml)
                    .retarget(HxTarget::This)
                    .trigger("saved")
                    .trigger("closeModal"),
                div().text("saved"),
            )
        }),
    );

    let (status, headers, body) = send(app, get_request("/")).await;
    assert_eq!(StatusCode::OK, status);
    assert_eq!("/items/1", headers["hx-push-url"]);
    assert_eq!("outerHTML", headers["hx-reswap"]);
    assert_eq!("this", headers["hx-retarget"]);
    assert_eq!(
        vec!["saved", "closeModal"],
        headers.get_all("hx-trigger").iter().collect::<Vec<_>>()
    );
    assert_eq!("<div>saved</div>", body);
}

#[tokio::test]
async fn test_invalid_hx_response_header_is_an_error() {
    for response in [
        HxResponse::new().redirect("/a\r\nSet-Cookie: x=1"),
        HxResponse::new().push_url("/café"),
        HxResponse::new().location(" JavaScript:alert(1)"),
        HxResponse::new().redirect("java\tscript:alert(1)"),
    ] {
        let app = Router::new().route("/", get(move || async move { (response, div()) }));

        let (status, headers, body) = send(app, get_request("/")).await;
        assert_eq!(StatusCode::INTERNAL_SERVER_ERROR, status);
        assert!(!headers.contains_key(header::SET_COOKIE));
        assert_eq!("", body);
    }
}
