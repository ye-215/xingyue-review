#[cfg(target_os = "android")]
use std::sync::atomic::{AtomicUsize, Ordering};

slint::include_modules!();

#[cfg(target_os = "android")]
static PAUSE_COUNT: AtomicUsize = AtomicUsize::new(0);
#[cfg(target_os = "android")]
static RESUME_COUNT: AtomicUsize = AtomicUsize::new(0);
#[cfg(target_os = "android")]
static CONFIG_COUNT: AtomicUsize = AtomicUsize::new(0);

struct UiState {
    current: usize,
    flips: usize,
    flip_ms: Vec<f64>,
    data_dir: Option<std::path::PathBuf>,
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
    let state = std::rc::Rc::new(std::cell::RefCell::new(UiState {
        current: initial_page,
        flips: 0,
        flip_ms: Vec::new(),
        data_dir,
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

    // 周期刷新生命周期计数
    let timer = slint::Timer::default();
    {
        let ui_weak = ui.as_weak();
        timer.start(
            slint::TimerMode::Repeated,
            std::time::Duration::from_millis(250),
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
    state: &std::rc::Rc<std::cell::RefCell<UiState>>,
    pages: &[slint::Image],
    delta: i32,
) {
    let t0 = std::time::Instant::now();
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