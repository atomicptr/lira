use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, header};
use axum::routing::{get, post};
use http_body_util::BodyExt;
use lira::prelude::*;
use serde::{Deserialize, Serialize};
use tower::ServiceExt;

#[test]
fn test_datastar_attributes() {
    let res = div()
        .data_signals("count", 0)
        .data_signals("user.name__ifmissing", "'anon'")
        .data_computed("double", "$count * 2")
        .data_init_with("delay.500ms", "@get('/feed')")
        .data_indicator("fetching")
        .child(
            button()
                .data_on("click__debounce.500ms.leading", "$count++")
                .data_attr("disabled", "$fetching")
                .data_class("active", "$count > 0")
                .data_style("background-color", "$red && 'red'")
                .text("+"),
        )
        .child(input().data_bind("search__event.input.change"))
        .child(span().data_text("$double").data_show(true))
        .child(pre().data_json_signals_with("terse", "{include: /count/}"))
        .child(
            div()
                .data_ignore_with("self")
                .data_ignore_morph(true)
                .data_ref("box")
                .data_preserve_attr(["open", "class"]),
        )
        .render();

    assert_eq!(
        concat!(
            r#"<div data-signals:count="0" data-signals:user.name__ifmissing="&#39;anon&#39;" "#,
            r#"data-computed:double="$count * 2" data-init__delay.500ms="@get(&#39;/feed&#39;)" data-indicator:fetching>"#,
            r#"<button data-on:click__debounce.500ms.leading="$count++" data-attr:disabled="$fetching" "#,
            r#"data-class:active="$count &gt; 0" data-style:background-color="$red &amp;&amp; &#39;red&#39;">+</button>"#,
            r#"<input data-bind:search__event.input.change />"#,
            r#"<span data-text="$double" data-show="true"></span>"#,
            r#"<pre data-json-signals__terse="{include: /count/}"></pre>"#,
            r#"<div data-ignore__self data-ignore-morph data-ref:box data-preserve-attr="open class"></div></div>"#,
        ),
        res
    );
}

#[test]
fn test_datastar_map_attributes() {
    let res = div()
        .data_signals_map("{foo: 1}")
        .data_class_map("{hidden: !$open}")
        .data_json_signals(true)
        .data_on_interval_with("duration.2s", "$tick++")
        .render();
    assert_eq!(
        r#"<div data-signals="{foo: 1}" data-class="{hidden: !$open}" data-json-signals data-on-interval__duration.2s="$tick++"></div>"#,
        res
    );
}

#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "kebab-case")]
fn test_datastar_keys_reject_uppercase() {
    let _ = div().data_signals("fooBar", 1);
}

#[test]
fn test_patch_elements_event() {
    let event = PatchElements::new(div().id("feed").child(p().text("a\nb")))
        .selector("#main")
        .mode(PatchMode::Inner)
        .view_transition_selector("#main")
        .namespace(ElementNamespace::Svg)
        .id("1")
        .retry(Duration::from_secs(2));

    assert_eq!(
        concat!(
            "event: datastar-patch-elements\nid: 1\nretry: 2000\n",
            "data: selector #main\ndata: mode inner\n",
            "data: useViewTransition true\ndata: viewTransitionSelector #main\n",
            "data: namespace svg\n",
            "data: elements <div id=\"feed\"><p>a\ndata: elements b</p></div>\n\n",
        ),
        event.to_string()
    );

    assert_eq!(
        "event: datastar-patch-elements\ndata: selector #a\ndata: mode remove\n\n",
        PatchElements::remove("#a").to_string()
    );

    assert_eq!(
        concat!(
            "event: datastar-patch-elements\ndata: selector body\ndata: mode append\n",
            "data: elements <script data-effect=\"el.remove()\">alert(1)</script>\n\n",
        ),
        PatchElements::execute_script("alert(1)").to_string()
    );
}

#[test]
fn test_patch_signals_event_splits_lines() {
    let event = PatchSignals::new("{\"a\": 1,\r\n\"b\": 2}\r")
        .only_if_missing(true)
        .retry(Duration::from_secs(1));

    assert_eq!(
        concat!(
            "event: datastar-patch-signals\ndata: onlyIfMissing true\n",
            "data: signals {\"a\": 1,\ndata: signals \"b\": 2}\n\n",
        ),
        event.to_string()
    );
}

#[test]
fn test_sse_fields_strip_line_breaks() {
    assert_eq!(
        "event: datastar-patch-elements\nid: 1 event: x\ndata: selector #a  b\ndata: mode remove\n\n",
        PatchElements::remove("#a\r\nb")
            .id("1\nevent: x")
            .to_string()
    );
}

async fn body_of(app: Router, request: Request<Body>) -> (header::HeaderMap, String) {
    let response = app.oneshot(request).await.expect("infallible router");
    let headers = response.headers().clone();
    let body = response
        .into_body()
        .collect()
        .await
        .expect("body")
        .to_bytes();
    (headers, String::from_utf8(body.to_vec()).expect("utf-8"))
}

#[derive(Debug, Deserialize, Serialize)]
struct Search {
    q: String,
}

#[tokio::test]
async fn test_axum_datastar() {
    let app = Router::new()
        .route(
            "/",
            get(
                |ds: DatastarRequest, ReadSignals(search): ReadSignals<Option<Search>>| async move {
                    Events([
                        PatchSignals::json(&search).unwrap(),
                        PatchSignals::new(format!("{{\"ds\": {}}}", ds.is_datastar)),
                    ])
                },
            ),
        )
        .route(
            "/",
            post(|ReadSignals(search): ReadSignals<Search>| async move {
                PatchElements::new(p().id("out").text(search.q))
            }),
        );

    let (headers, body) = body_of(
        app.clone(),
        Request::get("/?x=1&datastar=%7B%22q%22%3A%22a+b%22%7D")
            .header("datastar-request", "true")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(headers[header::CONTENT_TYPE], "text/event-stream");
    assert_eq!(headers[header::CACHE_CONTROL], "no-cache");
    assert_eq!(
        concat!(
            "event: datastar-patch-signals\ndata: signals {\"q\":\"a b\"}\n\n",
            "event: datastar-patch-signals\ndata: signals {\"ds\": true}\n\n",
        ),
        body
    );

    let (_, body) = body_of(app.clone(), get_request("/")).await;
    assert_eq!(
        "event: datastar-patch-signals\ndata: signals null\n\nevent: datastar-patch-signals\ndata: signals {\"ds\": false}\n\n",
        body
    );

    let (_, body) = body_of(
        app.clone(),
        Request::post("/")
            .body(Body::from("{\"q\":\"<b>\"}"))
            .unwrap(),
    )
    .await;
    assert_eq!(
        "event: datastar-patch-elements\ndata: elements <p id=\"out\">&lt;b&gt;</p>\n\n",
        body
    );

    for request in [
        get_request("/?datastar=%ZZ"),
        get_request("/?datastar=%+a"),
        get_request("/?datastar=%7B"),
        Request::post("/").body(Body::from("{}")).unwrap(),
    ] {
        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), 400);
    }
}

fn get_request(uri: &str) -> Request<Body> {
    Request::get(uri).body(Body::empty()).unwrap()
}
