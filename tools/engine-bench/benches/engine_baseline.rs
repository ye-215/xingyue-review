//! E1 引擎基准骨架（`XY-PLAN-014` E1 / `XY-SPEC-005 v0.2 §6`；M5-5 移除旧引擎对照组）。
//!
//! `rule_eval/new` 为新引擎 `xy-reader-rule`（编译后复用规则，每次新建执行器）；
//! `rule_compile/new` 对比未缓存编译与 `RuleCache` 命中。旧引擎 `xy-rule` 基线已在
//! `archive-e6-m5-5-old-engine` / `pre-e6-m5` tag 归档，运行时不再保留。
//!
//! 运行（Linux）：
//!   cargo bench --manifest-path tools/engine-bench/Cargo.toml -- --save-baseline e1-new
//! 只跑某组：
//!   cargo bench --manifest-path tools/engine-bench/Cargo.toml -- rule_eval

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use serde_json::json;
use xy_reader_model::failure::RuleStage;
use xy_reader_rule::ir::cache_key::RuleCache;
use xy_reader_rule::ir::compile::compile_rule;
use xy_reader_rule::{ContentKind as NewKind, RuleContext, RuleExecutor as NewEx};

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

fn new_ex(base: &str) -> NewEx {
    NewEx::new(RuleContext::new(RuleStage::Search, "bench").with_base_url(base))
}

fn bench_rule_eval_new(c: &mut Criterion) {
    let list = list_html();
    let content = content_html();
    let json_api = json_api();
    let base = "https://bench.invalid/";
    let list_rule = compile_rule("tag.li", "list").expect("compile list");
    let field_rule = compile_rule("tag.a@href", "field").expect("compile field");
    let list_field = compile_rule("class.book-item@tag.a@text", "field").expect("compile list field");
    let content_rule = compile_rule("id.chapter@tag.p@text", "content").expect("compile content");
    let replace_rule = compile_rule("id.chapter@tag.p@text##示例##样例###标点##、", "content").expect("compile replace");
    let json_list = compile_rule("@json:$.items[*]", "list").expect("compile json list");
    let json_field = compile_rule("$.title", "field").expect("compile json field");
    let template = compile_rule("{{id.chapter@tag.h1@text}} / {{tag.p.0@text}}", "tpl").expect("compile tpl");

    let mut g = c.benchmark_group("rule_eval/new");
    g.bench_function("static/css_list_200_items", |b| {
        b.iter(|| {
            let mut ex = new_ex(base);
            let items = ex.eval_list(&list_rule, black_box(&list), NewKind::Html).expect("list rule");
            black_box(items)
        })
    });
    g.bench_function("static/css_field_on_list_item", |b| {
        let items = new_ex(base).eval_list(&list_rule, &list, NewKind::Html).expect("list rule");
        let first = items.into_iter().next().expect("first item");
        b.iter(|| {
            let mut ex = new_ex(base);
            let v = ex.eval_field(&field_rule, black_box(&first)).expect("field rule");
            black_box(v)
        })
    });
    g.bench_function("static/css_field_list_200", |b| {
        b.iter(|| {
            let mut ex = new_ex(base);
            let v = ex.eval_string(&list_field, black_box(&list), NewKind::Html).expect("field rule");
            black_box(v)
        })
    });
    g.bench_function("static/content_extract_120_paras", |b| {
        b.iter(|| {
            let mut ex = new_ex(base);
            let v = ex.eval_string(&content_rule, black_box(&content), NewKind::Html).expect("content rule");
            black_box(v)
        })
    });
    g.bench_function("static/content_replace_chain", |b| {
        b.iter(|| {
            let mut ex = new_ex(base);
            let v = ex.eval_string(&replace_rule, black_box(&content), NewKind::Html).expect("replace rule");
            black_box(v)
        })
    });
    g.bench_function("json/list_200_items", |b| {
        b.iter(|| {
            let mut ex = new_ex(base);
            let items = ex.eval_list(&json_list, black_box(&json_api), NewKind::Json).expect("json list");
            let v = ex.eval_field(&json_field, &items[0]).expect("json field");
            black_box(v)
        })
    });
    g.bench_function("template/basic", |b| {
        b.iter(|| {
            let mut ex = new_ex(base);
            let v = ex.eval_string(&template, black_box(&content), NewKind::Html).expect("template rule");
            black_box(v)
        })
    });
    g.finish();

    let mut cg = c.benchmark_group("rule_compile/new");
    cg.bench_function("uncached_rule", |b| {
        b.iter(|| {
            let r = compile_rule(black_box("class.book-item@tag.a@text##示例##样例"), "f").expect("compile");
            black_box(r)
        })
    });
    let cache = RuleCache::new(64, 4);
    let warm = compile_rule("class.book-item@tag.a@text##示例##样例", "f").expect("warm");
    let _ = cache.compile_rule("class.book-item@tag.a@text##示例##样例", "f").expect("warm cache");
    let _ = warm;
    cg.bench_function("cache_hit", |b| {
        b.iter(|| {
            let r = cache.compile_rule(black_box("class.book-item@tag.a@text##示例##样例"), "f").expect("cache hit");
            black_box(r)
        })
    });
    cg.finish();
}

criterion_group!(benches, bench_rule_eval_new);
criterion_main!(benches);