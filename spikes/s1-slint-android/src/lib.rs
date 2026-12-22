#[cfg(target_os = "android")]
use std::sync::atomic::{AtomicUsize, Ordering};

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

slint::include_modules!();

#[cfg(target_os = "android")]
static PAUSE_COUNT: AtomicUsize = AtomicUsize::new(0);
#[cfg(target_os = "android")]
static RESUME_COUNT: AtomicUsize = AtomicUsize::new(0);
#[cfg(target_os = "android")]
static CONFIG_COUNT: AtomicUsize = AtomicUsize::new(0);
/// Android Activity 的 jobject 指针（仅进程生命周期内有效）；桌面为 0。
static ACTIVITY_ADDR: AtomicUsize = AtomicUsize::new(0);
static IME_REQUEST_COUNT: AtomicUsize = AtomicUsize::new(0);

/// Linux x86_64 用同一份 `XingYueDeviceSans.otf` + 默认 LayoutOptions 算出的
/// `phase0_sample_doc()` 断行/分页指纹（S3-E 跨端对照基准）。
const EXPECTED_LAYOUT_FP: &str =
    "e7b294a6d938d4de5d72a540d7cd3b0fc125cc9412214ce0a005b3c4fa829d1c";
const DEVICE_FONT: &[u8] = include_bytes!("../../../assets/fonts/XingYueDeviceSans.otf");

struct UiState {
    current: usize,
    flips: usize,
    flip_ms: Vec<f64>,
    data_dir: Option<std::path::PathBuf>,
    last_back_at: Option<Instant>,
}

fn saved_file(data_dir: &Option<std::path::PathBuf>) -> Option<std::path::PathBuf> {
    data_dir.as_ref().map(|d| d.join("s1_last_page.txt"))
}

fn load_saved(data_dir: &Option<std::path::PathBuf>) -> Option<usize> {
    let path = saved_file(data_dir)?;
    let text = std::fs::read_to_string(path).ok()?;
    text.trim().parse::<usize>().ok().filter(|p| *p < 4)
}

fn save_page(data_dir: &Option<std::path::PathBuf>, page: usize) {
    if let Some(path) = saved_file(data_dir) {
        let _ = std::fs::write(path, page.to_string());
    }
}

fn stats_text(samples: &[f64]) -> String {
    if samples.is_empty() {
        return "尚未翻页（切图请求耗时，不含上屏）".into();
    }
    let mut v = samples.to_vec();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let p50 = v[(v.len() - 1) * 50 / 100];
    let p95 = v[(v.len() - 1) * 95 / 100];
    format!(
        "切图请求耗时 P50 {:.2} ms · P95 {:.2} ms（n={}，不含上屏）",
        p50,
        p95,
        v.len()
    )
}

fn percentile(sorted: &[f64], p: usize) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    sorted[(sorted.len() - 1) * p / 100]
}

fn sorted(v: &mut [f64]) -> &[f64] {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    v
}

// ── Android 软键盘兜底（JNI）──────────────────────────────────────────────
#[cfg(target_os = "android")]
mod android_ime {
    use jni::objects::{JObject, JValue};
    use jni::{jni_sig, jni_str, JavaVM};

    /// 在 UI 线程调用：优先对当前焦点 View 调 `InputMethodManager.showSoftInput`，
    /// 焦点为空时退回对 DecorView 调用。用于 MIUI 上 Slint 默认 requestFocus+showSoftInput
    /// 同帧执行偶尔不弹键盘的问题（由 Slint 侧延迟 Timer 重试）。
    pub fn show_soft_keyboard(activity_addr: usize) {
        let Ok(vm) = JavaVM::singleton() else {
            return;
        };
        let _ = vm.attach_current_thread(|env| -> jni::errors::Result<()> {
            let ptr = activity_addr as jni::sys::jobject;
            let activity = unsafe { env.as_cast_raw::<JObject>(&ptr)? };
            let activity_ref: &JObject = &activity;
            let window = env
                .call_method(activity_ref, jni_str!("getWindow"), jni_sig!(() -> JObject), &[])?
                .l()?;
            let decor = env
                .call_method(&window, jni_str!("getDecorView"), jni_sig!(() -> JObject), &[])?
                .l()?;
            let focus = env
                .call_method(
                    activity_ref,
                    jni_str!("getCurrentFocus"),
                    jni_sig!(() -> JObject),
                    &[],
                )?
                .l()?;
            let target = if focus.is_null() { decor } else { focus };
            let service_name = env.new_string("input_method")?;
            let imm = env
                .call_method(
                    activity_ref,
                    jni_str!("getSystemService"),
                    jni_sig!((name: JString) -> JObject),
                    &[JValue::Object(&service_name)],
                )?
                .l()?;
            let _ = env.call_method(
                &imm,
                jni_str!("showSoftInput"),
                jni_sig!((view: JObject, flags: jint) -> jboolean),
                &[JValue::Object(&target), JValue::Int(0)],
            )?;
            Ok(())
        });
    }
}

#[cfg(target_os = "android")]
fn request_show_keyboard() {
    let addr = ACTIVITY_ADDR.load(Ordering::Relaxed);
    if addr == 0 {
        return;
    }
    let _ = std::panic::catch_unwind(|| android_ime::show_soft_keyboard(addr));
}

#[cfg(not(target_os = "android"))]
fn request_show_keyboard() {}

// ── S3 真机基准（排版 + vello_cpu 光栅 + 跨端指纹）────────────────────────
struct S3Output {
    layout3000_p50_ms: f64,
    layout3000_p90_ms: f64,
    pages3000: usize,
    raster_p50_ms: f64,
    raster_p90_ms: f64,
    raster075_p50_ms: f64,
    raster075_p90_ms: f64,
    layout200k_ms: f64,
    pages200k: usize,
    index200k_kb: f64,
    scenes200k_mb: f64,
    fingerprint: String,
    rgba: Vec<u8>,
    width: u32,
    height: u32,
}

fn run_s3_bench() -> Result<S3Output, String> {
    use vello_cpu::kurbo::{Affine, Rect as VRect};
    use vello_cpu::peniko::{Blob, Color as VColor, FontData};
    use vello_cpu::{Glyph as VGlyph, Pixmap as VPixmap, RenderContext, Resources};
    use xy_text::{LayoutEngine, LayoutOptions, PageItem, PageScene};

    const BG: (u8, u8, u8) = (0xF5, 0xEF, 0xE3);
    const INK: (u8, u8, u8) = (0x2B, 0x2B, 0x2B);
    const IMG_FILL: (u8, u8, u8) = (0xC9, 0xD7, 0xE6);
    const IMG_STROKE: (u8, u8, u8) = (0x8A, 0xA4, 0xC0);

    fn vr(x: f32, y: f32, w: f32, h: f32) -> VRect {
        let (x, y, w, h) = (x as f64, y as f64, w as f64, h as f64);
        VRect::new(x, y, x + w, y + h)
    }
    fn paint(rgb: (u8, u8, u8)) -> VColor {
        VColor::from_rgba8(rgb.0, rgb.1, rgb.2, 255)
    }
    fn render(scene: &PageScene, font: &FontData, scale: f32) -> VPixmap {
        let w = (scene.width * scale).round() as u16;
        let h = (scene.height * scale).round() as u16;
        let mut ctx = RenderContext::new(w, h);
        let mut resources = Resources::new();
        ctx.set_transform(Affine::scale(scale as f64));
        ctx.set_paint(paint(BG));
        ctx.fill_rect(&vr(0.0, 0.0, scene.width, scene.height));
        for item in &scene.items {
            match item {
                PageItem::Divider(d) => {
                    ctx.set_paint(paint((0x88, 0x88, 0x88)));
                    ctx.fill_rect(&vr(
                        d.x,
                        d.y - d.thickness / 2.0,
                        d.width,
                        d.thickness.max(1.0),
                    ));
                }
                PageItem::Image(im) => {
                    ctx.set_paint(paint(IMG_FILL));
                    ctx.fill_rect(&vr(im.x, im.y, im.width, im.height));
                    ctx.set_paint(paint(IMG_STROKE));
                    let t = 1.5f32;
                    ctx.fill_rect(&vr(im.x, im.y, im.width, t));
                    ctx.fill_rect(&vr(im.x, im.y + im.height - t, im.width, t));
                    ctx.fill_rect(&vr(im.x, im.y, t, im.height));
                    ctx.fill_rect(&vr(im.x + im.width - t, im.y, t, im.height));
                }
                PageItem::Line(line) => {
                    ctx.set_paint(paint(INK));
                    let glyphs: Vec<VGlyph> = line
                        .glyphs
                        .iter()
                        .map(|g| VGlyph {
                            id: g.glyph_id,
                            x: g.x,
                            y: g.y,
                        })
                        .collect();
                    let _ = ctx
                        .glyph_run(&mut resources, font)
                        .font_size(line.font_size)
                        .hint(true)
                        .fill_glyphs(glyphs.into_iter());
                }
            }
        }
        let mut pixmap = VPixmap::new(w, h);
        ctx.flush();
        ctx.render(&mut pixmap, &mut resources);
        pixmap
    }

    let mut engine =
        LayoutEngine::new(DEVICE_FONT).map_err(|e| format!("字体/引擎初始化失败：{e}"))?;
    let opts = LayoutOptions::default();

    // 1) 跨端指纹（与 Linux 参考同一份文档、同一字体、默认参数）
    let sample = engine.layout(&xy_text::phase0_sample_doc(), &opts);
    let fingerprint = xy_text::layout_fingerprint_sha256(&sample);

    // 2) 3000 字布局：30 次取 P50/P90（与 PLAN-001 采样口径一致）
    let long3000 = xy_text::long_doc(3000);
    let mut ltimes = Vec::new();
    let mut r3000 = None;
    for _ in 0..30 {
        let t = Instant::now();
        let r = engine.layout(&long3000, &opts);
        ltimes.push(t.elapsed().as_secs_f64() * 1000.0);
        r3000 = Some(r);
    }
    let r3000 = r3000.ok_or_else(|| "3000 字布局无结果".to_string())?;

    // 3) 单页 1080×2400 光栅（vello_cpu）：预热 1 次 + 30 次取 P50/P90
    let vfont = FontData::new(Blob::new(std::sync::Arc::new(DEVICE_FONT.to_vec())), 0);
    let scene0 = sample.scenes.first().ok_or_else(|| "示例无场景".to_string())?;
    let _ = render(scene0, &vfont, 1.0);
    let mut rtimes = Vec::new();
    let mut last_pixmap = None;
    for _ in 0..30 {
        let t = Instant::now();
        let pix = render(scene0, &vfont, 1.0);
        rtimes.push(t.elapsed().as_secs_f64() * 1000.0);
        last_pixmap = Some(pix);
    }
    let pixmap = last_pixmap.ok_or_else(|| "光栅无结果".to_string())?;
    // 3b) 退路 C 备选：0.75x 离屏分辨率（810×1800）光栅，Slint 显示时上采样到 1080×2400
    let _ = render(scene0, &vfont, 0.75);
    let mut r075times = Vec::new();
    for _ in 0..30 {
        let t = Instant::now();
        let _ = render(scene0, &vfont, 0.75);
        r075times.push(t.elapsed().as_secs_f64() * 1000.0);
    }
    let width = pixmap.width() as u32;
    let height = pixmap.height() as u32;
    let rgba = pixmap.data_as_u8_slice().to_vec();

    // 4) 20 万字布局 + 序列化上界（替代 /proc/self/statm RSS 读数）
    let huge = xy_text::long_doc(200_000);
    let t = Instant::now();
    let rh = engine.layout(&huge, &opts);
    let layout200k_ms = t.elapsed().as_secs_f64() * 1000.0;
    let index200k_kb = rh.page_index_json().len() as f64 / 1024.0;
    let scenes200k_mb = serde_json::to_string(&rh.scenes)
        .map(|s| s.len() as f64 / 1048576.0)
        .unwrap_or(0.0);

    let ltimes_sorted = sorted(&mut ltimes);
    let rtimes_sorted = sorted(&mut rtimes);
    let r075_sorted = sorted(&mut r075times);
    Ok(S3Output {
        layout3000_p50_ms: percentile(ltimes_sorted, 50),
        layout3000_p90_ms: percentile(ltimes_sorted, 90),
        pages3000: r3000.page_count(),
        raster_p50_ms: percentile(rtimes_sorted, 50),
        raster_p90_ms: percentile(rtimes_sorted, 90),
        raster075_p50_ms: percentile(r075_sorted, 50),
        raster075_p90_ms: percentile(r075_sorted, 90),
        layout200k_ms,
        pages200k: rh.page_count(),
        index200k_kb,
        scenes200k_mb,
        fingerprint,
        rgba,
        width,
        height,
    })
}

fn format_s3_result(r: &S3Output) -> (String, String, String, String, String, String) {
    let layout = format!(
        "3000 字布局：P50 {:.1} / P90 {:.1} ms（{} 页，门槛 P90 ≤ 250 ms）",
        r.layout3000_p50_ms, r.layout3000_p90_ms, r.pages3000
    );
    let raster = format!(
        "光栅 vello_cpu 1080×2400：P50 {:.1} / P90 {:.1} ms（门槛 P90 ≤ 30 ms）{}\n备选 0.75x（810×1800 上采样）：P50 {:.1} / P90 {:.1} ms（目标 ≤ 30 ms）{}",
        r.raster_p50_ms, r.raster_p90_ms,
        if r.raster_p90_ms <= 30.0 { " ✓" } else { " ✗" },
        r.raster075_p50_ms, r.raster075_p90_ms,
        if r.raster075_p90_ms <= 30.0 { " ✓" } else { " ✗" }
    );
    let mem: String = format!(
        "20 万字：布局 {:.0} ms / {} 页；PageIndex {:.1} KB；PageScene 上界 {:.1} MB（门槛 ≤ 60 MB）",
        r.layout200k_ms, r.pages200k, r.index200k_kb, r.scenes200k_mb
    );
    let fp_ok = r.fingerprint == EXPECTED_LAYOUT_FP;
    let fingerprint = format!(
        "跨端指纹：{}（{}）\n实际 {}… / Linux {}…",
        if fp_ok { "一致 ✓" } else { "不一致 ✗" },
        if fp_ok { "S3-E 通过" } else { "请回报下方实际值" },
        &r.fingerprint[..16],
        &EXPECTED_LAYOUT_FP[..16]
    );
    let base_ok = r.layout3000_p90_ms <= 250.0 && r.scenes200k_mb <= 60.0 && fp_ok;
    let std_ok = r.raster_p90_ms <= 30.0;
    let alt_ok = r.raster075_p90_ms <= 30.0;
    let verdict = if base_ok && std_ok {
        "S3-B/C/D/E 真机项：全部达标 ✓".to_string()
    } else if base_ok && !std_ok && alt_ok {
        "S3-B/D/E 达标；S3-C 标准 1080×2400 未达标 ✗，0.75x 备选达标（待 G1/ADR 决策）".to_string()
    } else {
        "S3-B/C/D/E 真机项：存在未达标项，请截图回报 ✗".to_string()
    };
    (
        layout,
        raster,
        mem,
        fingerprint,
        verdict,
        format!("运行完成：共 {} 页示例 / {} 页 20 万字", r.pages3000, r.pages200k),
    )
}


struct S5Hold {
    _layout: xy_text::LayoutResult,
    started: Instant,
    pages: usize,
}

fn proc_mem_kb() -> (Option<u64>, Option<u64>) {
    let Ok(status) = std::fs::read_to_string("/proc/self/status") else {
        return (None, None);
    };
    let mut rss = None;
    let mut hwm = None;
    for line in status.lines() {
        if line.starts_with("VmRSS:") {
            rss = line.split_whitespace().nth(1).and_then(|v| v.parse().ok());
        } else if line.starts_with("VmHWM:") {
            hwm = line.split_whitespace().nth(1).and_then(|v| v.parse().ok());
        }
    }
    (rss, hwm)
}

struct S4Outcome {
    gen_ms: f64,
    index_ms: f64,
    chapters: usize,
    index_kb: f64,
    file_mb: f64,
    enc: &'static str,
    pass: bool,
}

fn run_s4_100mb_bench(base_dir: Option<std::path::PathBuf>) -> Result<S4Outcome, String> {
    use std::io::{BufWriter, Write};
    let dir = base_dir.unwrap_or_else(std::env::temp_dir);
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("s4_100mb_bench.txt");
    let target: u64 = 100 * 1024 * 1024;
    let gen_t = Instant::now();
    {
        let f = std::fs::File::create(&path).map_err(|e| format!("创建临时文件失败：{e}"))?;
        let mut w = BufWriter::with_capacity(256 * 1024, f);
        let filler = "这是一段用于测试大文件流式分章与按需读取的正文内容星阅本地书基准。\n";
        let chapters_target: u64 = 500;
        let body_target = target / chapters_target;
        let mut written: u64 = 0;
        let mut ci: u64 = 1;
        while written < target {
            let head = format!("第{ci}章 测试章节{ci}\n");
            w.write_all(head.as_bytes()).map_err(|e| format!("写文件失败：{e}"))?;
            written += head.len() as u64;
            let mut body: u64 = 0;
            while body < body_target && written < target {
                w.write_all(filler.as_bytes()).map_err(|e| format!("写文件失败：{e}"))?;
                written += filler.len() as u64;
                body += filler.len() as u64;
            }
            ci += 1;
        }
        w.flush().map_err(|e| format!("刷新文件失败：{e}"))?;
    }
    let gen_ms = gen_t.elapsed().as_secs_f64() * 1000.0;
    let t = Instant::now();
    let res = s4_local_books::index_txt_streaming(&path, None);
    let index_ms = t.elapsed().as_secs_f64() * 1000.0;
    let (_, enc, chapters, file_len) = res.map_err(|e| format!("S4 流式索引失败：{e}"))?;
    let index_kb = serde_json::to_vec(&chapters).map(|v| v.len()).unwrap_or(0) as f64 / 1024.0;
    let _ = std::fs::remove_file(&path);
    let file_mb = file_len as f64 / 1048576.0;
    Ok(S4Outcome {
        gen_ms,
        index_ms,
        chapters: chapters.len(),
        index_kb,
        file_mb,
        enc,
        pass: index_ms <= 3000.0,
    })
}

fn run_ui(data_dir: Option<std::path::PathBuf>) {
    let ui = AppWindow::new().unwrap();

    let pages: Vec<slint::Image> = vec![
        slint::Image::load_from_data(include_bytes!("../assets/pages/page1.jpg"), Some("jpg"))
            .expect("page1.jpg"),
        slint::Image::load_from_data(include_bytes!("../assets/pages/page2.jpg"), Some("jpg"))
            .expect("page2.jpg"),
        slint::Image::load_from_data(include_bytes!("../assets/pages/page3.jpg"), Some("jpg"))
            .expect("page3.jpg"),
        slint::Image::load_from_data(include_bytes!("../assets/pages/page4.jpg"), Some("jpg"))
            .expect("page4.jpg"),
    ];

    let saved = load_saved(&data_dir);
    let initial_page = saved.unwrap_or(0);
    let s4_dir = data_dir.clone();
    let s5_hold: Rc<RefCell<Option<S5Hold>>> = Rc::new(RefCell::new(None));
    let state = Rc::new(RefCell::new(UiState {
        current: initial_page,
        flips: 0,
        flip_ms: Vec::new(),
        data_dir,
        last_back_at: None,
    }));

    let mut items = Vec::with_capacity(40);
    for i in 1..=40 {
        items.push(slint::SharedString::from(format!(
            "测试条目 {i} — 键盘弹出后应能滚动到这里"
        )));
    }
    ui.set_list_items(slint::ModelRc::new(slint::VecModel::from(items)));
    ui.set_page_image(pages[initial_page].clone());
    ui.set_page_number((initial_page + 1) as i32);
    ui.set_flip_count(0);
    ui.set_flip_stats(stats_text(&[]).into());
    ui.set_saved_info(
        match saved {
            Some(p) => format!("上次保存页码：第 {} 页（已恢复）", p + 1),
            None => "上次保存页码：无".into(),
        }
        .into(),
    );
    ui.set_lifecycle_info("暂停/恢复/配置变化：0/0/0".into());
    ui.set_last_event("等待操作".into());
    ui.set_ime_info("键盘请求：尚未触发（点输入框后此处会显示请求次数）".into());

    let hint_timer = Rc::new(slint::Timer::default());
    let auto_timer = Rc::new(slint::Timer::default());
    let ime_timer_a = Rc::new(slint::Timer::default());
    let ime_timer_b = Rc::new(slint::Timer::default());

    {
        let ui_weak = ui.as_weak();
        let state = state.clone();
        let pages = pages.clone();
        ui.on_flip_next(move || {
            if let Some(ui) = ui_weak.upgrade() {
                do_flip(&ui, &state, &pages, 1);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let state = state.clone();
        let pages = pages.clone();
        ui.on_flip_prev(move || {
            if let Some(ui) = ui_weak.upgrade() {
                do_flip(&ui, &state, &pages, -1);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        ui.on_toggle_menu(move || {
            if let Some(ui) = ui_weak.upgrade() {
                let open = !ui.get_menu_open();
                ui.set_menu_open(open);
                ui.set_last_event(if open { "打开测试浮层" } else { "关闭测试浮层" }.into());
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let state = state.clone();
        ui.on_reset_stats(move || {
            if let Some(ui) = ui_weak.upgrade() {
                let mut s = state.borrow_mut();
                s.flips = 0;
                s.flip_ms.clear();
                let info = stats_text(&s.flip_ms);
                drop(s);
                ui.set_flip_count(0);
                ui.set_flip_stats(info.into());
                ui.set_last_event("已清零翻页统计".into());
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        ui.on_tab_changed(move |tab| {
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_last_event(format!("切换到页签 {tab}").into());
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        ui.on_search_submitted(move |text| {
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_last_event(format!("记录了输入文字：{} 字", text.chars().count()).into());
            }
        });
    }
    // 输入框获得焦点：立即请求一次软键盘，并在 120ms / 280ms 各重试一次
    {
        let ui_weak = ui.as_weak();
        let timer_a = ime_timer_a.clone();
        let timer_b = ime_timer_b.clone();
        ui.on_search_focus(move || {
            let n = IME_REQUEST_COUNT.fetch_add(1, Ordering::Relaxed) + 1;
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_ime_info(format!("键盘请求：第 {n} 次触发，正在唤起…").into());
            }
            request_show_keyboard();
            let ui_a = ui_weak.clone();
            let n_a = n;
            timer_a.start(
                slint::TimerMode::SingleShot,
                Duration::from_millis(120),
                move || {
                    request_show_keyboard();
                    if let Some(ui) = ui_a.upgrade() {
                        ui.set_ime_info(format!("键盘请求：第 {n_a} 次（已执行 120ms 延迟重试）").into());
                    }
                },
            );
            let ui_b = ui_weak.clone();
            let n_b = n;
            timer_b.start(
                slint::TimerMode::SingleShot,
                Duration::from_millis(280),
                move || {
                    request_show_keyboard();
                    if let Some(ui) = ui_b.upgrade() {
                        ui.set_ime_info(format!("键盘请求：第 {n_b} 次（已执行 280ms 延迟重试）").into());
                    }
                },
            );
        });
    }
    // 返回手势：浮层打开→只关浮层；阅读页→首次拦截提示，2.5s 内再按回书架；其它页签→回书架；书架页→不拦截（退出）
    {
        let ui_weak = ui.as_weak();
        let state = state.clone();
        let hint_timer = hint_timer.clone();
        ui.on_back_requested(move || -> bool {
            let Some(ui) = ui_weak.upgrade() else {
                return false;
            };
            if ui.get_menu_open() {
                ui.set_menu_open(false);
                ui.set_last_event("返回手势：已关闭浮层（仍在阅读页）".into());
                return true;
            }
            let tab = ui.get_tab_index();
            if tab == 1 {
                let second = {
                    let mut s = state.borrow_mut();
                    let now = Instant::now();
                    let second = s
                        .last_back_at
                        .map(|t| now.duration_since(t) < Duration::from_millis(2500))
                        .unwrap_or(false);
                    s.last_back_at = if second { None } else { Some(now) };
                    second
                };
                if second {
                    ui.set_tab_index(0);
                    ui.set_back_hint_visible(false);
                    ui.set_last_event("返回手势：回到书架（未退出 App）".into());
                } else {
                    ui.set_back_hint_visible(true);
                    ui.set_back_hint_text(
                        "已拦截返回：阅读页不退出；2.5 秒内再按一次回到书架".into(),
                    );
                    ui.set_last_event("返回手势：已拦截（停留在阅读页）".into());
                    let ui_t = ui_weak.clone();
                    hint_timer.start(
                        slint::TimerMode::SingleShot,
                        Duration::from_millis(2500),
                        move || {
                            if let Some(ui) = ui_t.upgrade() {
                                ui.set_back_hint_visible(false);
                            }
                        },
                    );
                }
                return true;
            }
            if tab != 0 {
                ui.set_tab_index(0);
                ui.set_last_event(format!("返回手势：页签 {tab} → 书架（未退出）").into());
                return true;
            }
            false
        });
    }
    // 自动翻页 50 次（S1-B 预检：切图请求 P50/P95 + 无崩溃）
    {
        let ui_weak = ui.as_weak();
        let state = state.clone();
        let pages = pages.clone();
        let timer = auto_timer.clone();
        let counter = Rc::new(RefCell::new(0usize));
        ui.on_auto_flip(move || {
            if ui_weak.upgrade().is_none() {
                return;
            }
            *counter.borrow_mut() = 0;
            {
                let mut s = state.borrow_mut();
                s.flips = 0;
                s.flip_ms.clear();
            }
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_flip_count(0);
                ui.set_flip_stats(stats_text(&[]).into());
                ui.set_last_event("开始自动翻页 50 次…".into());
            }
            let ui_t = ui_weak.clone();
            let state_t = state.clone();
            let pages_t = pages.clone();
            let counter_t = counter.clone();
            let timer_inner = timer.clone();
            timer.start(
                slint::TimerMode::Repeated,
                Duration::from_millis(25),
                move || {
                    let Some(ui) = ui_t.upgrade() else {
                        timer_inner.stop();
                        return;
                    };
                    do_flip(&ui, &state_t, &pages_t, 1);
                    let mut c = counter_t.borrow_mut();
                    *c += 1;
                    if *c >= 50 {
                        drop(c);
                        timer_inner.stop();
                        ui.set_last_event("自动翻页 50 次完成（统计已更新）".into());
                    }
                },
            );
        });
    }
    // S3 真机基准
    {
        let ui_weak = ui.as_weak();
        ui.on_run_s3(move || {
            let Some(ui) = ui_weak.upgrade() else {
                return;
            };
            ui.set_s3_status("正在运行 S3 基准（3000 字布局、单页光栅、20 万字）…".into());
            ui.set_last_event("开始运行 S3 真机基准".into());
            match run_s3_bench() {
                Ok(r) => {
                    let (layout, raster, mem, fp, verdict, status) = format_s3_result(&r);
                    let mut buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::new(
                        r.width, r.height,
                    );
                    let dst = buf.make_mut_bytes();
                    if dst.len() == r.rgba.len() {
                        dst.copy_from_slice(&r.rgba);
                        ui.set_s3_preview(slint::Image::from_rgba8(buf));
                    }
                    ui.set_s3_layout(layout.into());
                    ui.set_s3_raster(raster.into());
                    ui.set_s3_mem(mem.into());
                    ui.set_s3_fingerprint(fp.into());
                    ui.set_s3_verdict(verdict.into());
                    ui.set_s3_status(status.into());
                    ui.set_last_event("S3 真机基准完成（结果见基准页）".into());
                }
                Err(e) => {
                    ui.set_s3_status(format!("S3 基准失败：{e}").into());
                    ui.set_s3_verdict("S3 真机门槛：运行失败 ✗".into());
                    ui.set_last_event("S3 真机基准失败".into());
                }
            }
        });
    }

    // S4 100MB 流式索引真机测试
    {
        let ui_weak = ui.as_weak();
        let s4_dir = s4_dir.clone();
        ui.on_run_s4(move || {
            let Some(ui) = ui_weak.upgrade() else { return; };
            ui.set_s4_status("正在准备 100MB 临时文件并流式索引…".into());
            ui.set_last_event("开始运行 S4 100MB 真机测试".into());
            match run_s4_100mb_bench(s4_dir.clone()) {
                Ok(r) => {
                    ui.set_s4_line1(format!(
                        "S4-A 100MB TXT 流式索引：{:.1} ms（门槛 ≤ 3000 ms）{}",
                        r.index_ms,
                        if r.pass { " ✓" } else { " ✗" }
                    ).into());
                    ui.set_s4_line2(format!(
                        "文件 {:.1} MB · 编码 {} · 章节 {} · 索引 {:.1} KB · 造数 {:.0} ms（已清理临时文件）",
                        r.file_mb, r.enc, r.chapters, r.index_kb, r.gen_ms
                    ).into());
                    ui.set_s4_verdict(if r.pass {
                        "S4-A Android 真机项：达标 ✓（请截图回报）".into()
                    } else {
                        "S4-A Android 真机项：未达标 ✗（请截图回报）".into()
                    });
                    ui.set_s4_status(format!("运行完成：索引 {:.1} ms / {} 章", r.index_ms, r.chapters).into());
                    ui.set_last_event("S4 100MB 真机测试完成".into());
                }
                Err(e) => {
                    ui.set_s4_status(format!("S4 测试失败：{e}").into());
                    ui.set_s4_verdict("S4-A Android 真机项：运行失败 ✗".into());
                    ui.set_last_event("S4 100MB 真机测试失败".into());
                }
            }
        });
    }
    // S5：保持 20 万字布局，供 30 分钟内存采样 / adb PSS 采集
    {
        let ui_weak = ui.as_weak();
        let hold = s5_hold.clone();
        ui.on_start_s5(move || {
            let Some(ui) = ui_weak.upgrade() else { return; };
            ui.set_s5_verdict("正在构建并保留 20 万字布局…".into());
            let t = Instant::now();
            let mut engine = match xy_text::LayoutEngine::new(DEVICE_FONT) {
                Ok(e) => e,
                Err(e) => { ui.set_s5_verdict(format!("S5 初始化失败：{e}").into()); return; }
            };
            let huge = xy_text::long_doc(200_000);
            let layout = engine.layout(&huge, &xy_text::LayoutOptions::default());
            let pages = layout.page_count();
            let ms = t.elapsed().as_secs_f64() * 1000.0;
            *hold.borrow_mut() = Some(S5Hold { _layout: layout, started: Instant::now(), pages });
            ui.set_s5_hold_info(format!(
                "S5 内存保持：已开始（{} 页 / 20 万字，首次构建 {:.0} ms），已保持 0 秒",
                pages, ms
            ).into());
            ui.set_s5_verdict("S5-M2 30 分钟内存稳定性：进行中（请保持停留 30 分钟并截图）".into());
            ui.set_last_event("S5 内存保持已启动".into());
        });
    }
    {
        let ui_weak = ui.as_weak();
        let hold = s5_hold.clone();
        ui.on_stop_s5(move || {
            let was = hold.borrow_mut().take();
            if let Some(ui) = ui_weak.upgrade() {
                let mins = was.as_ref().map(|h| h.started.elapsed().as_secs_f64() / 60.0);
                let msg = match mins {
                    Some(m) => format!("S5 内存保持已停止（保持 {:.1} 分钟）", m),
                    None => "S5 内存保持：当前未运行".to_string(),
                };
                let verdict = match mins {
                    Some(m) if m >= 30.0 => "S5-M2：已保持满 30 分钟 ✓（保持已停止；PSS 稳定性以 adb 采集结果为准）".to_string(),
                    Some(m) => format!("S5-M2：已停止（保持 {:.1} 分钟，未满 30 分钟，不计通过）", m),
                    None => "S5-M2：当前未运行".to_string(),
                };
                ui.set_s5_verdict(verdict.into());
                ui.set_s5_hold_info(msg.into());
                ui.set_last_event("S5 内存保持已停止".into());
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let hold = s5_hold.clone();
        // 必须常驻：局部 Timer 在闭包结束时会被 Drop，导致 500ms 刷新从未触发、VmRSS 一直“待采样”。
        let s5_timer: &'static slint::Timer = Box::leak(Box::new(slint::Timer::default()));
        s5_timer.start(slint::TimerMode::Repeated, Duration::from_millis(500), move || {
            let Some(ui) = ui_weak.upgrade() else { return; };
            let (rss, hwm) = proc_mem_kb();
            let mem = match (rss, hwm) {
                (Some(r), Some(h)) => format!("当前进程 VmRSS {:.1} MB · VmHWM {:.1} MB", r as f64 / 1024.0, h as f64 / 1024.0),
                _ => "进程内存：系统未开放 /proc/self/status 读取（PSS 请用 adb dumpsys meminfo）".to_string(),
            };
            ui.set_s5_mem_info(mem.into());
            if let Some(h) = hold.borrow().as_ref() {
                let secs = h.started.elapsed().as_secs();
                let info = format!(
                    "S5 内存保持：{} 页 / 20 万字，已保持 {} 分 {} 秒（目标 30 分钟）",
                    h.pages, secs / 60, secs % 60
                );
                ui.set_s5_hold_info(info.into());
                if secs >= 1800 {
                    ui.set_s5_verdict("S5-M2：已保持满 30 分钟 ✓（请截图；PSS 稳定性以 adb 采集结果为准）".into());
                }
            }
        });
    }

    // 周期刷新生命周期计数
    let timer = slint::Timer::default();
    {
        let ui_weak = ui.as_weak();
        timer.start(
            slint::TimerMode::Repeated,
            Duration::from_millis(250),
            move || {
                if let Some(ui) = ui_weak.upgrade() {
                    ui.set_lifecycle_info(
                        format!(
                            "暂停/恢复/配置变化：{}/{}/{}",
                            PAUSE_COUNT.load(Ordering::Relaxed),
                            RESUME_COUNT.load(Ordering::Relaxed),
                            CONFIG_COUNT.load(Ordering::Relaxed)
                        )
                        .into(),
                    );
                }
            },
        );
    }

    ui.run().unwrap();
}

fn do_flip(
    ui: &AppWindow,
    state: &Rc<RefCell<UiState>>,
    pages: &[slint::Image],
    delta: i32,
) {
    let t0 = Instant::now();
    let (page, flips, data_dir) = {
        let mut s = state.borrow_mut();
        let n = pages.len() as i32;
        s.current = ((s.current as i32 + delta + n) % n) as usize;
        s.flips += 1;
        let page = s.current;
        let flips = s.flips;
        let dir = s.data_dir.clone();
        save_page(&dir, page);
        (page, flips, dir)
    };
    ui.set_page_image(pages[page].clone());
    ui.set_page_number((page + 1) as i32);
    ui.set_flip_count(flips as i32);
    let ms = t0.elapsed().as_secs_f64() * 1000.0;
    let stats = {
        let mut s = state.borrow_mut();
        s.flip_ms.push(ms);
        stats_text(&s.flip_ms)
    };
    ui.set_flip_stats(stats.into());
    ui.set_saved_info(format!("上次保存页码：第 {} 页（已恢复）", page + 1).into());
    ui.set_last_event(
        format!(
            "翻到第 {} 页，切图请求 {:.2} ms{}",
            page + 1,
            ms,
            if data_dir.is_some() { "，已保存" } else { "" }
        )
        .into(),
    );
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    let data_dir = app.internal_data_path();
    ACTIVITY_ADDR.store(app.activity_as_ptr() as usize, Ordering::Relaxed);
    slint::android::init_with_event_listener(app, |event| {
        use slint::android::android_activity::{MainEvent, PollEvent};
        if let PollEvent::Main(ev) = event {
            match ev {
                MainEvent::Pause => {
                    PAUSE_COUNT.fetch_add(1, Ordering::Relaxed);
                }
                MainEvent::Resume { .. } => {
                    RESUME_COUNT.fetch_add(1, Ordering::Relaxed);
                }
                MainEvent::ConfigChanged { .. } => {
                    CONFIG_COUNT.fetch_add(1, Ordering::Relaxed);
                }
                _ => {}
            }
        }
    })
    .expect("failed to init Slint Android backend");
    run_ui(data_dir);
}
