# lira

Fast, safe, batteries-included Rust eDSL for writing HTML.

## Usage

Get it from Cargo: [lira](https://crates.io/crates/lira)

```bash
$ cargo add lira
```

```rust
use lira::prelude::*;

fn layout(content: impl Renderable) -> impl Renderable {
    html()
        .lang("en")
        .child(head().child(title().child("lira")).child(link().rel(Rel::Stylesheet).href("/app.css")))
        .child(body().child(main().class("container").child(content)))
}

fn todo_list(todos: &[(&str, bool)]) -> impl Renderable {
    let items = todos.iter().map(|&(name, done)| li().class_when(done, "done").child(name));
    ul().children_or(items, li().child("Nothing to do"))
}

let html = layout(todo_list(&[("write html", true)])).render();
assert!(html.starts_with("<!DOCTYPE html>"));
```

## Features

| Feature  | Adds                                                     |
|----------|----------------------------------------------------------|
| `htmx`   | `hx_*` attributes (htmx 4)                               |
| `alpine` | `x_*` attributes (Alpine.js 3)                           |
| `datastar` | `data_*` attributes and SSE events (Datastar 1.0), pulls in `serde` |
| `axum`   | `IntoResponse`, with `htmx` also `HxRequest`/`HxResponse`, with `datastar` also SSE responses, `DatastarRequest`/typed `ReadSignals<T>` |

## Extending

```rust
use lira::prelude::*;

trait Tracking: HasAttributes {
    fn track(self, event: &'static str, expr: &'static str) -> Self::With<&'static str> {
        self.attr(AttrName::prefixed("data-track-", event), expr)
    }
}

impl<N: HasAttributes> Tracking for N {}

struct Badge;

impl Tag for Badge {
    type Content = TextContent;
}

let badge = Node::<Badge>::new("x-badge").track("click", "$count++").child("new");
assert_eq!(badge.render(), r#"<x-badge data-track-click="$count++">new</x-badge>"#);
```

## License

MIT
