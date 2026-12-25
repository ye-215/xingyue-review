//! E1 引擎基准骨架（`XY-PLAN-014` E1 / `XY-SPEC-005 v0.2 §6`）。
//!
//! 当前只覆盖旧引擎 `xy-rule`（`EngineBackend::Legacy`）的静态规则主路径，产出 E1 基线；
//! E2 起在同一 benchmark 名与同一输入下追加 `xy-reader-rule` 的对照组（`new_*`），
//! E5 用同一脚本做 G0 性能对照。
//!
//! 运行（Linux）：
//!   cargo bench --manifest-path tools/engine-bench/Cargo.toml -- --save-baseline e1-legacy
//! 只跑某组：
//!   cargo bench --manifest-path tools/engine-bench/Cargo.toml -- rule_eval

use criterion::{black_box, criterion_group, criterion_main, BatchSize, Criterion};
use serde_json::json;
use std::cell::RefCell;
use std::rc::Rc;
use xy_rule::state::{ContentKind, Env};
use xy_rule::{eval_field, eval_list, eval_string};

fn host() -> Rc<RefCell<Env>> {
    Rc::new(RefCell::new(Env::new(&json!({
        "bookSourceUrl": "https://bench.invalid",
        "bookSourceName": "bench"
    }))))
}

/// 合成列表页：200 条书籍项（无真实站点数据/正文），覆盖列表定位 + 字段抽取。
fn list_html() -> String {
    let mut s = String::with_capacity(200 * 180);
    s.push_str("<html><body><div class=\"book-list\"><ul>");
    for i in 0..200 {
        s.push_str(&format!(
            "<li class=\"book-item\"><a class=\"name\" href=\"/book/{i}\">书籍标题 {i}</a>\
             <span class=\"author\">作者 {i}</span><p class=\"intro\">简介文本 {i}，用于基准抽取。</p></li>"
        ));
    }
    s.push_str("</ul></div></body></html>");
    s
}

/// 合成正文页：120 段正文（无真实内容），覆盖正文规则与替换。
fn content_html() -> String {
    let mut s = String::with_capacity(120 * 160);
    s.push_str("<html><body><div id=\"chapter\"><h1>第 1 章 基准</h1>");
    for i in 0..120 {
        s.push_str(&format!(
            "<p>这是第 {i} 段示例正文，包含标点、数字{i}与常见中文片段，用于衡量正文解析与替换成本。</p>"
        ));
    }
    s.push_str("</div></body></html>");
    s
}

fn json_api() -> String {
    let mut s = String::from("{\"items\":[");
    for i in 0..200 {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&format!(
            "{{\"id\":\"{i}\",\"title\":\"书籍标题 {i}\",\"author\":\"作者 {i}\",\"url\":\"/book/{i}\"}}"
        ));
    }
    s.push_str("]}");
    s
}

fn bench_rule_eval(c: &mut Criterion) {
    let list = list_html();
    let content = content_html();
    let json_api = json_api();
    let base = "https://bench.invalid/";

    let mut g = c.benchmark_group("rule_eval/legacy");
    g.bench_function("static/css_list_200_items", |b| {
        b.iter(|| {
            let env = host();
            let items = eval_list(&env, black_box("tag.li"), black_box(&list), ContentKind::Html, base)
                .expect("list rule");
            black_box(items)
        })
    });
    g.bench_function("static/css_field_on_list_item", |b| {
        let env = host();
        let items = eval_list(&env, "tag.li", &list, ContentKind::Html, base).expect("list rule");
        let first = items.into_iter().next().expect("first item");
        b.iter(|| {
            let v = eval_field(&env, black_box("tag.a@href"), black_box(&first), base).expect("field rule");
            black_box(v)
        })
    });
    g.bench_function("static/css_field_list_200", |b| {
        b.iter_batched(
            host,
            |env| {
                let v = eval_string(&env, black_box("class.book-item@tag.a@text"), black_box(&list), ContentKind::Html, base)
                    .expect("field rule");
                black_box(v)
            },
            BatchSize::SmallInput,
        )
    });
    g.bench_function("static/content_extract_120_paras", |b| {
        b.iter_batched(
            host,
            |env| {
                let v = eval_string(&env, black_box("id.chapter@tag.p@text"), black_box(&content), ContentKind::Html, base)
                    .expect("content rule");
                black_box(v)
            },
            BatchSize::SmallInput,
        )
    });
    g.bench_function("static/content_replace_chain", |b| {
        b.iter_batched(
            host,
            |env| {
                let v = eval_string(
                    &env,
                    black_box("id.chapter@tag.p@text##示例##样例###标点##、"),
                    black_box(&content),
                    ContentKind::Html,
                    base,
                )
                .expect("replace rule");
                black_box(v)
            },
            BatchSize::SmallInput,
        )
    });
    g.bench_function("json/list_200_items", |b| {
        b.iter_batched(
            host,
            |env| {
                let items = eval_list(&env, black_box("@json:$.items[*]"), black_box(&json_api), ContentKind::Json, base)
                    .expect("json list");
                let v = eval_field(&env, black_box("$.title"), &items[0], base).expect("json field");
                black_box(v)
            },
            BatchSize::SmallInput,
        )
    });
    g.bench_function("template/basic", |b| {
        b.iter_batched(
            host,
            |env| {
                let v = eval_string(
                    &env,
                    black_box("{{id.chapter@tag.h1@text}} / {{tag.p.0@text}}"),
                    black_box(&content),
                    ContentKind::Html,
                    base,
                )
                .expect("template rule");
                black_box(v)
            },
            BatchSize::SmallInput,
        )
    });
    g.finish();
}

criterion_group!(benches, bench_rule_eval);
criterion_main!(benches);