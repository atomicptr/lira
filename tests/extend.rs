use lira::prelude::*;

trait Tracking: HasAttributes {
    fn track<V: AttrValue>(self, event: &'static str, expr: V) -> Self::With<V> {
        self.attr(AttrName::prefixed("data-track-", event), expr)
    }
}

impl<N: HasAttributes> Tracking for N {}

// A custom element that only accepts text, with its own attribute.
struct Badge;

impl Tag for Badge {
    type Content = TextContent;
}

fn badge() -> Node<Badge> {
    Node::new("x-badge")
}

// Element-specific attributes: an extension trait implemented only for that element.
trait BadgeAttributes: HasAttributes {
    fn tone(self, tone: &'static str) -> Self::With<&'static str> {
        self.attr("tone", tone)
    }
}

impl<A, C> BadgeAttributes for Node<Badge, A, C> {}

// Works for built-in elements too.
trait ButtonAttributes: HasAttributes {
    fn command(self, command: &'static str) -> Self::With<&'static str> {
        self.attr("command", command)
    }
}

impl<A, C> ButtonAttributes for Node<Button, A, C> {}

struct Color(u8, u8, u8);

impl AttrValue for Color {
    fn write_attr(&self, name: AttrName, out: &mut String) {
        name.write(out);
        out.push_str(&format!("=\"#{:02x}{:02x}{:02x}\"", self.0, self.1, self.2));
    }
}

#[test]
fn test_user_extensions() {
    let res = div()
        .track("click", "$open = !$open")
        .attr("data-color", Color(255, 0, 128))
        .child(badge().tone("info").text("new"))
        .child(img().track("load", "$loaded = true"))
        .child(button().command("show-modal"))
        .render();

    assert_eq!(
        r##"<div data-track-click="$open = !$open" data-color="#ff0080"><x-badge tone="info">new</x-badge><img data-track-load="$loaded = true" /><button command="show-modal"></button></div>"##,
        res
    );
}

#[test]
#[should_panic(expected = "invalid tag name")]
fn test_invalid_custom_element_tag() {
    let tag: &'static str = Box::leak("x badge".to_owned().into_boxed_str());
    let _ = Node::<Badge>::new(tag);
}

#[test]
#[should_panic(expected = "`.js()` requires a <script> tag")]
fn test_script_content_requires_script_tag() {
    let _ = Node::<Script>::new("div").js("</div><img src=x onerror=alert(1)>");
}

#[test]
#[should_panic(expected = "only HTML void elements")]
fn test_custom_void_elements_are_rejected() {
    struct Icon;

    impl Tag for Icon {
        type Content = VoidContent;
    }

    let _ = Node::<Icon>::new("x-icon");
}

#[test]
fn test_attribute_methods_can_chain() {
    trait Tooltip: HasAttributes {
        fn tooltip(
            self,
            text: &'static str,
        ) -> <Self::With<&'static str> as HasAttributes>::With<&'static str> {
            self.attr("data-tooltip", text).attr("aria-label", text)
        }
    }

    impl<N: HasAttributes> Tooltip for N {}

    assert_eq!(
        r#"<span data-tooltip="Hi" aria-label="Hi"></span>"#,
        span().tooltip("Hi").render()
    );
}
