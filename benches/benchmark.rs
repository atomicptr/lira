use std::hint::black_box;
use std::io;
use std::time::Duration;

use criterion::{BatchSize, BenchmarkId, Criterion, criterion_group, criterion_main};
use lira::html5;
use lira::prelude::*;

const GRID_SIZE: usize = 100;
const LARGE_GRID_SIZE: usize = 1000;
const LARGE_SAMPLE_SIZE: usize = 20;
const NESTING_DEPTH: usize = 1000;
const TEXT_REPEAT: usize = 200;
const ATTR_LIST_SIZE: usize = 1000;
const TITLES: [&str; 4] = ["Inbox", "Drafts & notes", "Sent \"mail\"", "Archive"];
const TONES: [&str; 3] = ["info", "warning", "danger"];
const LABELS: [Option<&str>; 3] = [Some("Open"), None, Some("Close <x>")];
const PLAIN_TEXT: &str = "The quick brown fox jumps over the lazy dog. ";
const MIXED_TEXT: &str = "Tom & Jerry <b>\"quoted\"</b> it's ";

fn render_table_grid(size: usize) -> String {
    table()
        .child(tbody().children((1..=size).map(|row| {
            tr().class((row % 2 == 0).then_some("even"))
                .children((1..=size).map(move |col| td().text(format!("{row}x{col}"))))
        })))
        .into()
}

fn table_grid_without_format(size: usize) -> impl Renderable {
    table().child(tbody().children((1..=size).map(move |row| {
        tr().class((row % 2 == 0).then_some("even"))
            .children((1..=size).map(move |col| td().child((row, "x", col))))
    })))
}

fn nested(depth: usize, out: &mut Buffer) {
    if depth == 0 {
        span().text("leaf").render_to(out);
        return;
    }

    div()
        .child(from_fn(|out| nested(depth - 1, out)))
        .render_to(out);
}

fn page(items: &[(&str, bool)]) -> String {
    html()
        .lang("en")
        .child(
            head()
                .child(meta().charset("utf-8"))
                .child(title().text("Benchmark"))
                .child(link().rel(Rel::Stylesheet).href("/app.css")),
        )
        .child(
            body().child(
                html5::main()
                    .class("container")
                    .child(ul().children(items.iter().map(|&(name, done)| {
                        li().class(["item", if done { "done" } else { "" }])
                            .text(name)
                    }))),
            ),
        )
        .render()
}

struct ListItem {
    id: String,
    href: String,
    title: &'static str,
    tone: &'static str,
    label: Option<&'static str>,
    count: usize,
    selected: bool,
    hidden: bool,
}

fn list_items(seed: usize) -> Vec<ListItem> {
    (0..ATTR_LIST_SIZE)
        .map(|i| {
            let n = seed.wrapping_add(i);
            ListItem {
                id: format!("item-{n}"),
                href: format!("/items/{n}?tab=details&page={}", n % 7),
                title: TITLES[n % TITLES.len()],
                tone: TONES[n % TONES.len()],
                label: LABELS[n % LABELS.len()],
                count: n % 100,
                selected: n % 5 == 0,
                hidden: n % 11 == 0,
            }
        })
        .collect()
}

fn attribute_list(items: &[ListItem]) -> String {
    ul().children(items.iter().map(|item| {
        li().id(item.id.as_str())
            .class(["item", item.tone])
            .class_when(item.selected, "selected")
            .title(item.title)
            .lang("en")
            .tabindex(0)
            .hidden(item.hidden)
            .data("count", item.count)
            .data("href", item.href.as_str())
            .aria("label", item.label)
            .attr("role", "option")
            .text(item.title)
    }))
    .render()
}

fn benchmark(c: &mut Criterion) {
    let mut group = c.benchmark_group("Lira Benchmarks");

    group.measurement_time(Duration::from_secs(5));
    group.warm_up_time(Duration::from_secs(1));
    group.sample_size(200);
    group.noise_threshold(0.02);

    group.bench_function("render table grid: 100x100", |b| {
        b.iter(|| render_table_grid(black_box(GRID_SIZE)))
    });

    group.bench_function("render table grid without format!: 100x100", |b| {
        b.iter(|| table_grid_without_format(black_box(GRID_SIZE)).render())
    });

    group.bench_function("render nested divs: depth 1000", |b| {
        b.iter(|| from_fn(|out| nested(black_box(NESTING_DEPTH), out)).render())
    });

    let items: Vec<(&str, bool)> = (0..100)
        .map(|i| ("Some <escaped> & item", i % 3 == 0))
        .collect();
    group.bench_function("render page with 100 list items", |b| {
        b.iter(|| page(black_box(&items)))
    });

    let mut seed = 0;
    group.bench_function("render list with 1000 items x 10 attributes", |b| {
        b.iter_batched_ref(
            || {
                seed += 1;
                list_items(seed)
            },
            |items| attribute_list(items),
            BatchSize::SmallInput,
        )
    });

    for (name, text) in [("plain", PLAIN_TEXT), ("mixed", MIXED_TEXT)] {
        let text = text.repeat(TEXT_REPEAT);
        group.bench_with_input(BenchmarkId::new("escape text", name), &text, |b, text| {
            b.iter(|| p().text(black_box(text.as_str())).render())
        });
    }

    group.finish();

    let mut large = c.benchmark_group("Lira Large Benchmarks");
    large.sample_size(LARGE_SAMPLE_SIZE);
    large.measurement_time(Duration::from_secs(10));

    large.bench_function("render table grid: 1000x1000", |b| {
        b.iter(|| table_grid_without_format(black_box(LARGE_GRID_SIZE)).render())
    });

    large.bench_function("write_to table grid: 1000x1000", |b| {
        b.iter(|| table_grid_without_format(black_box(LARGE_GRID_SIZE)).write_to(io::sink()))
    });

    large.finish();
}

criterion_group!(benches, benchmark);
criterion_main!(benches);
