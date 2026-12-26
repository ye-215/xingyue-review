use std::fs;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use xy_domain::{Anchor, BookOrigin, Progress};
use xy_reader::{
    chapter_doc_from_text, sample_view_model, ChapterSource, LocalBookSource, MemoryBook,
    MemoryChapter, MemoryProgressStore, PageRendered, ProgressManager, ProgressStore, ReaderConfig,
    ReaderError, ReaderEvent, ReaderViewModel, ReadingService, PROGRESS_DEBOUNCE,
};
use xy_reader_local::LocalOpenOptions;
use xy_reader_render::RenderTheme;
use xy_reader_text::LayoutOptions;
use xy_storage::Storage;

fn font_bytes() -> Vec<u8> {
    let path = format!(
        "{}/../../assets/fonts/XingYueTestSans.otf",
        env!("CARGO_MANIFEST_DIR")
    );
    fs::read(path).expect("测试字体 assets/fonts/XingYueTestSans.otf 可读")
}

fn test_layout() -> LayoutOptions {
    LayoutOptions::default()
}

/// 共享内存 store：测试里可在 service 外观察保存次数与最终进度。
#[derive(Clone, Default)]
struct SharedStore(Arc<Mutex<MemoryProgressStore>>);

impl SharedStore {
    fn new() -> Self {
        Self::default()
    }
    fn inner(&self) -> std::sync::MutexGuard<'_, MemoryProgressStore> {
        self.0.lock().unwrap()
    }
}

impl ProgressStore for SharedStore {
    fn save_progress(&mut self, progress: &Progress) -> Result<(), xy_domain::XyError> {
        self.0.lock().unwrap().save_progress(progress)
    }
    fn load_progress(&mut self, book_id: i64) -> Result<Option<Progress>, xy_domain::XyError> {
        self.0.lock().unwrap().load_progress(book_id)
    }
}

#[test]
fn chapter_doc_normalizes_and_strips_leading_title() {
    let doc = chapter_doc_from_text(
        "第一章 开端",
        "\r\n第一章 开端\r\n  正文一  \r\n\r\n正文二\r\n",
    );
    assert_eq!(doc.blocks.len(), 2);
    assert_eq!(doc.plain_text(), "正文一正文二");
    assert_eq!(doc.char_len(), "正文一正文二".chars().count());
    // 标题只在首个非空行时剥离；正文中再次出现同句不误删
    let doc2 = chapter_doc_from_text("标题", "正文\n标题\n");
    assert_eq!(doc2.plain_text(), "正文标题");
    // 空正文得到空文档
    assert_eq!(chapter_doc_from_text("标题", "\r\n  \n").char_len(), 0);
}

#[test]
fn progress_manager_merges_within_500ms_and_flushes_immediately() {
    let t0 = Instant::now();
    let mut mgr = ProgressManager::new(PROGRESS_DEBOUNCE);
    assert_eq!(mgr.debounce(), Duration::from_millis(500));
    let p = |off: usize, ts: i64| Progress {
        book_id: 7,
        anchor: Anchor::new(1, off),
        chapter_title: Some("第二章".into()),
        percent: 0.3,
        updated_at: ts,
        device_id: Some("test".into()),
    };
    mgr.record(p(10, 100), t0);
    mgr.record(p(20, 101), t0 + Duration::from_millis(300));
    assert!(mgr.take_due(t0 + Duration::from_millis(799)).is_none());
    let due = mgr
        .take_due(t0 + Duration::from_millis(800))
        .expect("窗口到期应取出最新一份");
    assert_eq!(due.anchor, Anchor::new(1, 20));
    assert_eq!(due.updated_at, 101);
    assert!(!mgr.has_pending());

    // flush 不受窗口限制
    mgr.record(p(30, 102), t0 + Duration::from_millis(900));
    let flushed = mgr.flush().expect("flush 应立即取出");
    assert_eq!(flushed.anchor, Anchor::new(1, 30));
    assert!(mgr.flush().is_none());
}

#[test]
fn open_streams_layout_raster_events_and_caches_pages() {
    let book = MemoryBook::new(
        "事件流测试",
        vec![MemoryChapter::new(
            "第一章 开端",
            "第一章 开端\n".to_string() + &"星阅排版事件流测试正文。".repeat(260),
        )],
    );
    let mut svc = ReadingService::new(
        &font_bytes(),
        Box::new(book),
        ReaderConfig::new(1, "事件流测试"),
        Box::new(MemoryProgressStore::new()),
    )
    .unwrap();
    let mut events = Vec::new();
    let opened = svc
        .stream_chapter(0, 0, Some(1), &mut |ev| events.push(ev))
        .unwrap();
    assert_eq!(opened.chapter_idx, 0);
    assert!(
        opened.page_count > 1,
        "长章应分多页，实际 {}",
        opened.page_count
    );
    assert_eq!(events.len(), 2, "应先发 ChapterOpened 再发第 1 页光栅");
    match &events[0] {
        ReaderEvent::ChapterOpened(info) => {
            assert_eq!(info, &opened);
            assert_eq!(
                info.char_count,
                "星阅排版事件流测试正文。".repeat(260).chars().count()
            );
        }
        other => panic!("首事件应为 ChapterOpened，实际 {other:?}"),
    }
    let first_frame = match &events[1] {
        ReaderEvent::PageRendered(page) => {
            assert_eq!(page.chapter_idx, 0);
            assert_eq!(page.page, 0);
            assert_eq!(page.page_count, opened.page_count);
            assert!(!page.cached);
            assert_eq!(page.frame.width, 1080);
            assert_eq!(page.frame.height, 2400);
            assert_eq!(page.frame.rgba.len(), 1080 * 2400 * 4);
            page.frame.clone()
        }
        other => panic!("第二事件应为 PageRendered，实际 {other:?}"),
    };
    // 重复渲染同一页命中 LRU 缓存，像素逐字节一致
    let cached: PageRendered = svc.render_page(0).unwrap();
    assert!(cached.cached);
    assert_eq!(cached.frame.rgba, first_frame.rgba);
    // 下一页未缓存
    let next = svc.render_page(1).unwrap();
    assert!(!next.cached);
    assert_eq!(next.page, 1);
    assert!(svc.cache_used_bytes() <= svc.cache_capacity_bytes());
    assert!(matches!(
        svc.render_page(opened.page_count),
        Err(ReaderError::PageOutOfRange { .. })
    ));
}

#[test]
fn view_model_flags_track_page_and_chapter_boundaries() {
    let book = MemoryBook::new(
        "ViewModel 边界",
        vec![
            MemoryChapter::new("第一章", "第一段。".repeat(300)),
            MemoryChapter::new("第二章", "第二段。".repeat(40)),
        ],
    );
    let mut svc = ReadingService::new(
        &font_bytes(),
        Box::new(book),
        ReaderConfig::new(9, "ViewModel 边界"),
        Box::new(MemoryProgressStore::new()),
    )
    .unwrap();
    let opened = svc.open_chapter(0, 0).unwrap();
    let vm = svc.view_model().unwrap();
    assert_eq!(vm.book_id, 9);
    assert_eq!(vm.chapter_idx, 0);
    assert_eq!(vm.page, 0);
    assert_eq!(vm.page_count, opened.page_count);
    assert!(!vm.can_prev_page);
    assert_eq!(vm.can_next_page, opened.page_count > 1);
    assert!(!vm.can_prev_chapter);
    assert!(vm.can_next_chapter);
    assert_eq!(vm.page_indicator, format!("1 / {}", opened.page_count));

    // 翻到末页
    let mut last = vm;
    while last.can_next_page {
        last = svc.next_page().unwrap().unwrap();
    }
    assert!(last.page + 1 == last.page_count);
    assert!(!last.can_next_page);
    assert!(svc.next_page().unwrap().is_none());

    // 翻回上一页
    let prev = svc.prev_page().unwrap().unwrap();
    assert_eq!(prev.page, last.page - 1);
    assert!(prev.can_next_page);

    // 切到末章末页
    svc.open_chapter(1, 0).unwrap();
    let vm = svc.view_model().unwrap();
    assert!(vm.can_prev_chapter);
    assert!(!vm.can_next_chapter);
    assert_eq!(vm.chapter_indicator, "第 2 / 2 章");
    assert!(matches!(
        svc.open_chapter(2, 0),
        Err(ReaderError::ChapterOutOfRange { idx: 2, count: 2 })
    ));
}

#[test]
fn progress_merges_then_flushes_on_switch_and_shutdown() {
    let book = MemoryBook::new(
        "进度节流",
        vec![
            MemoryChapter::new("第一章", "甲。".repeat(900)),
            MemoryChapter::new("第二章", "乙。".repeat(60)),
        ],
    );
    let store = SharedStore::new();
    let mut svc = ReadingService::new(
        &font_bytes(),
        Box::new(book),
        ReaderConfig::new(3, "进度节流").with_device_id("k40"),
        Box::new(store.clone()),
    )
    .unwrap();

    let opened = svc.open_chapter(0, 0).unwrap();
    assert!(
        opened.page_count >= 3,
        "样本应至少 3 页，实际 {}",
        opened.page_count
    );
    assert!(svc.has_pending_progress());
    assert_eq!(store.inner().save_calls(), 0, "500ms 窗口内不落库");

    // 连续翻两页只保留最新一份待写进度
    let _ = svc.next_page().unwrap().expect("第 2 页");
    let _ = svc.next_page().unwrap().expect("第 3 页");
    assert_eq!(store.inner().save_calls(), 0);
    assert_eq!(svc.view_model().unwrap().anchor.chapter_idx, 0);

    // 未到期不写
    assert!(svc.tick_progress_at(Instant::now()).unwrap().is_none());
    assert_eq!(store.inner().save_calls(), 0);

    // 到期后写一次
    let saved = svc
        .tick_progress_at(Instant::now() + Duration::from_millis(600))
        .unwrap()
        .expect("超过 500ms 应写库");
    assert_eq!(store.inner().save_calls(), 1);
    assert_eq!(saved.anchor, svc.view_model().unwrap().anchor);
    assert_eq!(saved.device_id.as_deref(), Some("k40"));
    assert_eq!(store.inner().get(3).unwrap().anchor, saved.anchor);

    // 再翻页后不等待，直接切章 → 立即 flush 上一章进度
    let prev_vm = svc.prev_page().unwrap().expect("回上一页");
    assert!(svc.has_pending_progress());
    svc.open_chapter(1, 0).unwrap();
    assert_eq!(store.inner().save_calls(), 2, "切章应立即 flush 旧章进度");
    assert_eq!(store.inner().get(3).unwrap().anchor, prev_vm.anchor);
    assert_eq!(svc.view_model().unwrap().chapter_idx, 1);
    assert!(svc.has_pending_progress(), "新章起始位置重新进入合并窗口");

    // 退出 shutdown → 立即 flush 新章进度
    let final_progress = svc.shutdown().unwrap().expect("退出应 flush");
    assert_eq!(store.inner().save_calls(), 3);
    assert_eq!(final_progress.anchor, Anchor::new(1, 0));
    assert_eq!(store.inner().get(3).unwrap().anchor, Anchor::new(1, 0));
    assert!(final_progress.chapter_title.as_deref() == Some("第二章"));
}

#[test]
fn sqlite_progress_survives_service_restart_and_open_resumed() {
    let tmp = tempfile::tempdir().unwrap();
    let txt_path = tmp.path().join("重启测试.txt");
    let content = format!(
        "第一章 开端\n{}\n第二章 继续\n{}\n",
        "开端正文。".repeat(150),
        "继续正文。".repeat(120)
    );
    fs::write(&txt_path, content.as_bytes()).unwrap();
    let db_path = tmp.path().join("library.db");

    // 首次进程/服务：注册本地书 → 读第 2 章指定偏移 → render → 退出 flush
    let (book_id, first_anchor) = {
        let storage = Storage::open(&db_path).unwrap();
        let source = LocalBookSource::open(&txt_path, &LocalOpenOptions::default()).unwrap();
        assert_eq!(source.chapter_count(), 2);
        assert_eq!(source.chapter_title(0).as_deref(), Some("第一章 开端"));
        let book_id = source.register_in_storage(&storage, 1000).unwrap();
        let stored = storage.get_book(book_id).unwrap().unwrap();
        assert_eq!(stored.name, "重启测试");
        assert_eq!(stored.origin, BookOrigin::Local);
        assert_eq!(stored.local_format.as_deref(), Some("txt"));
        assert_eq!(stored.total_chapters, 2);
        assert_eq!(storage.list_chapters(book_id).unwrap().len(), 2);

        let mut svc = ReadingService::new(
            &font_bytes(),
            Box::new(source),
            ReaderConfig::new(book_id, "重启测试").with_layout(test_layout()),
            Box::new(storage),
        )
        .unwrap();
        let opened = svc.open_chapter(1, 12).unwrap();
        assert_eq!(opened.anchor, Anchor::new(1, 12));
        // 标题行已剥离，偏移 12 落在规范化正文中
        assert!(opened.char_count >= 12);
        let page = svc.render_page(opened.page).unwrap();
        assert_eq!(page.chapter_idx, 1);
        let vm = svc.view_model().unwrap();
        assert_eq!(vm.anchor, Anchor::new(1, 12));
        svc.shutdown().unwrap().expect("退出 flush");
        (book_id, Anchor::new(1, 12))
    };

    // 重新打开数据库（等价新进程）→ 读回进度 → open_resumed 恢复到同章同偏移
    {
        let check = Storage::open(&db_path).unwrap();
        let saved = check.get_progress(book_id).unwrap().unwrap();
        assert_eq!(saved.anchor, first_anchor);
        assert_eq!(saved.device_id, None);
        assert_eq!(saved.chapter_title.as_deref(), Some("第二章 继续"));

        let source = LocalBookSource::open(&txt_path, &LocalOpenOptions::default()).unwrap();
        let mut svc = ReadingService::new(
            &font_bytes(),
            Box::new(source),
            ReaderConfig::new(book_id, "重启测试"),
            Box::new(check),
        )
        .unwrap();
        let opened = svc.open_resumed().unwrap();
        assert_eq!(opened.chapter_idx, 1);
        assert_eq!(opened.anchor, first_anchor);
        assert_eq!(svc.view_model().unwrap().anchor, first_anchor);
        let stored = svc.load_saved_progress().unwrap().unwrap();
        assert_eq!(stored.anchor, first_anchor);
        svc.shutdown().unwrap();
    }
}

#[test]
fn local_txt_without_headings_uses_single_fallback_chapter() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("无标题行.txt");
    fs::write(&path, "只有普通正文，没有章节标题行。\n第二段正文。\n").unwrap();
    let source = LocalBookSource::open(&path, &LocalOpenOptions::default()).unwrap();
    assert_eq!(source.chapter_count(), 1, "0 章 TXT 兜底为单章");
    assert_eq!(source.chapter_title(0).as_deref(), Some("正文"));
    assert!(source.chapter_text(0).unwrap().contains("第二段正文"));
    assert!(matches!(
        source.chapter_text(1),
        Err(ReaderError::ChapterOutOfRange { idx: 1, count: 1 })
    ));

    let storage = Storage::open_in_memory().unwrap();
    let book_id = source.register_in_storage(&storage, 2000).unwrap();
    let chapters = storage.list_chapters(book_id).unwrap();
    assert_eq!(chapters.len(), 1);
    assert_eq!(chapters[0].title, "正文");

    let mut svc = ReadingService::new(
        &font_bytes(),
        Box::new(source),
        ReaderConfig::new(book_id, "无标题行"),
        Box::new(MemoryProgressStore::new()),
    )
    .unwrap();
    let opened = svc.open_chapter(0, 0).unwrap();
    assert_eq!(opened.title, "正文");
    assert_eq!(opened.page_count, 1);
    let rendered = svc.render_page(0).unwrap();
    assert_eq!(rendered.frame.width, 1080);
}

#[test]
fn long_book_200k_chars_chapter_switches_keep_cache_bounded() {
    let book = MemoryBook::long("二十万字长文", 40, 5000);
    let total_chars: usize = (0..book.chapter_count())
        .map(|i| {
            xy_reader::chapter_doc_from_text(
                &book.chapter_title(i).unwrap(),
                &book.chapter_text(i).unwrap(),
            )
            .char_len()
        })
        .sum();
    assert!(
        total_chars >= 200_000,
        "样本应不少于 20 万字，实际 {total_chars}"
    );

    // 12 MiB 容量 ≈ 1 页 1080×2400 RGBA（10.37 MB），用于验证跨章切页时 LRU 有界
    let capacity = 12 * 1024 * 1024;
    let mut svc = ReadingService::new(
        &font_bytes(),
        Box::new(book),
        ReaderConfig::new(5, "二十万字长文")
            .with_cache_capacity_bytes(capacity)
            .with_progress_debounce(Duration::from_millis(0)),
        Box::new(MemoryProgressStore::new()),
    )
    .unwrap();

    let mut pages_seen = 0usize;
    for idx in 0..40 {
        // 连续切章，每章布局并光栅第 1 页
        let opened = svc.open_chapter(idx, 0).unwrap();
        assert!(opened.page_count >= 1);
        let page = svc.render_page(0).unwrap();
        assert_eq!(page.chapter_idx, idx);
        pages_seen += 1;
        assert!(
            svc.cache_len() <= 1,
            "容量 12MiB 时最多缓存 1 页，实际 {}",
            svc.cache_len()
        );
        assert!(svc.cache_used_bytes() <= capacity);
    }
    assert_eq!(pages_seen, 40);
    assert_eq!(svc.view_model().unwrap().chapter_idx, 39);
    // 进度 0ms 窗口：tick 立即写库（覆盖当前章），再退出不残留 pending
    let _ = svc.tick_progress().unwrap();
    assert!(!svc.has_pending_progress());
    let _ = svc.shutdown().unwrap();
}

#[test]
fn view_model_fixture_is_stable_json_dto() {
    let vm = sample_view_model();
    assert_eq!(vm, ReaderViewModel::fixture());
    let json = serde_json::to_string(&vm).unwrap();
    let back: ReaderViewModel = serde_json::from_str(&json).unwrap();
    assert_eq!(back, vm);
    assert_eq!(back.page_indicator, "2 / 4");
    assert_eq!(back.chapter_indicator, "第 2 / 3 章");
    assert!(back.can_prev_page && back.can_next_page);
    assert!(back.can_prev_chapter && back.can_next_chapter);
    assert_eq!(back.anchor, Anchor::new(1, 600));
}

#[test]
fn theme_switch_uses_cache_key_and_returns_new_pixels() {
    let book = MemoryBook::new(
        "主题",
        vec![MemoryChapter::new("第一章", "主题切换测试。".repeat(120))],
    );
    let mut svc = ReadingService::new(
        &font_bytes(),
        Box::new(book),
        ReaderConfig::new(2, "主题").with_theme(RenderTheme::paper()),
        Box::new(MemoryProgressStore::new()),
    )
    .unwrap();
    svc.open_chapter(0, 0).unwrap();
    let paper = svc.render_page(0).unwrap();
    assert!(!paper.cached);
    svc.set_theme(RenderTheme::dark());
    let dark = svc.render_page(0).unwrap();
    assert!(!dark.cached, "不同主题应使用不同缓存键");
    assert_ne!(paper.frame.rgba, dark.frame.rgba);
    assert_eq!(dark.frame.rgba[0..4], [0x12, 0x14, 0x17, 0xFF]);
}

// 保留静态断言：ShareStore 实现 trait 对象安全
#[test]
fn progress_store_is_object_safe() {
    static COUNT: AtomicUsize = AtomicUsize::new(0);
    COUNT.fetch_add(0, Ordering::Relaxed);
    let mut s: Box<dyn ProgressStore> = Box::new(MemoryProgressStore::new());
    s.save_progress(&Progress {
        book_id: 1,
        anchor: Anchor::new(0, 0),
        chapter_title: None,
        percent: 0.0,
        updated_at: 1,
        device_id: None,
    })
    .unwrap();
    assert_eq!(s.load_progress(1).unwrap().unwrap().book_id, 1);
}

#[test]
fn drop_fallback_flushes_pending_progress() {
    let book = MemoryBook::new(
        "Drop flush",
        vec![MemoryChapter::new("第一章", "正文。".repeat(30))],
    );
    let store = SharedStore::new();
    {
        let mut svc = ReadingService::new(
            &font_bytes(),
            Box::new(book),
            ReaderConfig::new(4, "Drop flush"),
            Box::new(store.clone()),
        )
        .unwrap();
        svc.open_chapter(0, 7).unwrap();
        assert!(svc.has_pending_progress());
        assert_eq!(store.inner().save_calls(), 0);
        // 不调用 shutdown，直接离开作用域，由 Drop 兜底 flush
    }
    assert_eq!(store.inner().save_calls(), 1);
    assert_eq!(store.inner().get(4).unwrap().anchor, Anchor::new(0, 7));
}
