mod support;

use std::fs;
use std::sync::Arc;

use support::*;
use tempfile::tempdir;
use xy_reader_app::ReaderSliceHost;
use xy_reader_app::ReaderStatus;
use xy_reader_app::{AddBookmarkCommand, TxtTocRuleInput, LOCAL_TXT_SOURCE_KEY};
use xy_reader_store::{BookStore, ChapterStore, LocalBookStore, ReadingProgressStore};

fn open_host(dir: &tempfile::TempDir, source: &Arc<FixtureSource>) -> ReaderSliceHost {
    ReaderSliceHost::open_in_memory(dir.path().join("cache"), source.clone(), "local-device")
        .unwrap()
}

#[test]
fn import_txt_applies_enabled_toc_rule_and_reads_chapters() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host = open_host(&dir, &source);
    let txt = dir.path().join("旧城夜灯.txt");
    fs::write(
        &txt,
        "#1 开端\n夜色落在旧城屋檐上。\n#2 灯下\n风从长街吹过。\n",
    )
    .unwrap();

    // 没有规则时内置规则匹配不到标题，应回退全文单章。
    let fallback = host
        .import_mut()
        .import_txt(txt.to_str().unwrap(), 1_000)
        .unwrap();
    assert_eq!(fallback.chapter_count, 1);
    assert_eq!(fallback.rule_name, "全文单章");

    // 启用自定义 TXT 目录规则后，重新导入使用规则分章，且不新增第二本书。
    host.rules_mut()
        .save_txt(
            TxtTocRuleInput {
                id: None,
                name: "井号标题".into(),
                chapter_rule: r"^#\d+\s+.*$".into(),
                volume_rule: String::new(),
                example: String::new(),
                is_enabled: true,
                sort_order: 1,
            },
            1_100,
        )
        .unwrap();
    let imported = host
        .import_mut()
        .import_txt(txt.to_str().unwrap(), 1_200)
        .unwrap();
    assert!(!imported.created);
    assert_eq!(imported.chapter_count, 2);
    assert_eq!(imported.rule_name, "井号标题");
    assert_eq!(imported.encoding, "UTF-8");
    assert_eq!(imported.book_name, "旧城夜灯");

    let shelf = host.bookshelf_mut().load().clone();
    let books = match shelf {
        xy_reader_app::BookshelfState::Ready(books) => books,
        _ => panic!("bookshelf should be ready"),
    };
    assert_eq!(books.len(), 1);
    let book = host.store().get_book(&books[0].id).unwrap().unwrap();
    assert_eq!(book.source_key, LOCAL_TXT_SOURCE_KEY);
    assert_eq!(book.book_type, "local");
    assert_eq!(book.total_chapter_count, 2);
    let chapters = host.store().list_chapters(&book.id).unwrap();
    assert_eq!(chapters[0].title, "#1 开端");
    assert_eq!(chapters[1].title, "#2 灯下");
    let file = host.store().get_local_book_file(&book.id).unwrap().unwrap();
    assert_eq!(file.file_path, txt.to_str().unwrap());

    assert_eq!(
        host.reader_mut().open_at(&book.id, 1, 0),
        ReaderStatus::Ready
    );
    let snapshot = host.reader().snapshot();
    assert_eq!(snapshot.chapter_title.as_deref(), Some("#2 灯下"));
    assert!(snapshot.page_text.contains("风从长街吹过"));
    assert_eq!(
        host.import().snapshot().message.as_deref(),
        Some("已导入《旧城夜灯》：2 章 · UTF-8 · 井号标题")
    );
}

#[test]
fn import_txt_falls_back_to_single_chapter_and_rejects_bad_inputs() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host = open_host(&dir, &source);
    let txt = dir.path().join("无标题正文.txt");
    fs::write(&txt, "这是一段没有章节标题的本地正文，仍然应当可以阅读。").unwrap();

    let imported = host
        .import_mut()
        .import_txt(txt.to_str().unwrap(), 2_000)
        .unwrap();
    assert_eq!(imported.chapter_count, 1);
    assert_eq!(imported.rule_name, "全文单章");
    let chapters = host.store().list_chapters(&imported.book_id).unwrap();
    assert_eq!(chapters[0].title, "正文");
    assert_eq!(
        host.reader_mut().open(&imported.book_id),
        ReaderStatus::Ready
    );
    assert!(host
        .reader()
        .snapshot()
        .page_text
        .contains("仍然应当可以阅读"));

    assert!(host.import_mut().import_txt("   ", 2_100).is_err());
    let bad_ext = dir.path().join("book.md");
    fs::write(&bad_ext, "# 标题").unwrap();
    assert!(host
        .import_mut()
        .import_txt(bad_ext.to_str().unwrap(), 2_200)
        .is_err());
    let missing = dir.path().join("missing.txt");
    assert!(host
        .import_mut()
        .import_txt(missing.to_str().unwrap(), 2_300)
        .is_err());
    let empty = dir.path().join("empty.txt");
    fs::write(&empty, "   \n").unwrap();
    assert!(host
        .import_mut()
        .import_txt(empty.to_str().unwrap(), 2_400)
        .is_err());
    assert!(host.import().snapshot().error.is_some());
}

#[test]
fn add_book_by_url_uses_discovery_and_is_idempotent() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host = open_host(&dir, &source);

    let added = host
        .import_mut()
        .add_by_url("fixture://yanhai", 3_000)
        .unwrap();
    assert!(added.created);
    assert_eq!(added.book_name, "烟海行舟");
    assert_eq!(added.chapter_count, 3);
    let again = host
        .import_mut()
        .add_by_url("fixture://yanhai", 3_100)
        .unwrap();
    assert!(!again.created);
    assert_eq!(again.book_id, added.book_id);

    let shelf = host.bookshelf_mut().load().clone();
    let books = match shelf {
        xy_reader_app::BookshelfState::Ready(books) => books,
        _ => panic!("bookshelf should be ready"),
    };
    assert_eq!(books.len(), 1);
    assert_eq!(books[0].name, "烟海行舟");

    assert!(host.import_mut().add_by_url("", 3_200).is_err());
    assert!(host.import_mut().add_by_url("not-a-url", 3_300).is_err());
    assert!(host
        .import_mut()
        .add_by_url("https://unknown.example/book", 3_400)
        .is_err());
}

#[test]
fn deleting_local_book_cascades_file_record_but_keeps_source_file() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host = open_host(&dir, &source);
    let txt = dir.path().join("保留原文件.txt");
    fs::write(&txt, "第一章 开始\n本地正文。").unwrap();
    let imported = host
        .import_mut()
        .import_txt(txt.to_str().unwrap(), 4_000)
        .unwrap();
    assert!(host
        .store()
        .get_local_book_file(&imported.book_id)
        .unwrap()
        .is_some());

    assert!(host.bookshelf_mut().delete_book(&imported.book_id).unwrap());
    assert!(host.store().get_book(&imported.book_id).unwrap().is_none());
    assert!(host
        .store()
        .get_local_book_file(&imported.book_id)
        .unwrap()
        .is_none());
    assert!(txt.exists());
}

#[test]
fn backup_round_trips_local_book_file_mapping() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host = open_host(&dir, &source);
    let txt = dir.path().join("备份本地书.txt");
    fs::write(&txt, "第一章 备份\n备份正文。\n第二章 恢复\n恢复正文。").unwrap();
    let imported = host
        .import_mut()
        .import_txt(txt.to_str().unwrap(), 5_000)
        .unwrap();
    let backup = host
        .maintenance_mut()
        .export_backup(5_100, "0.1.0")
        .unwrap();
    assert!(backup
        .manifest
        .datasets
        .contains(&"local_book_files".to_string()));

    assert!(host.bookshelf_mut().delete_book(&imported.book_id).unwrap());
    assert!(host
        .store()
        .get_local_book_file(&imported.book_id)
        .unwrap()
        .is_none());

    host.maintenance_mut().request_restore().unwrap();
    host.maintenance_mut().confirm_restore().unwrap();
    host.refresh_after_restore();
    assert!(host
        .store()
        .get_local_book_file(&imported.book_id)
        .unwrap()
        .is_some());
    assert_eq!(
        host.reader_mut().open_at(&imported.book_id, 1, 0),
        ReaderStatus::Ready
    );
    assert!(host.reader().snapshot().page_text.contains("恢复正文"));
}

#[test]
fn reimport_relocates_progress_and_bookmarks_to_new_catalog() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host = open_host(&dir, &source);
    let txt = dir.path().join("重导定位.txt");
    fs::write(&txt, "第一章 开端\n开端正文。\n第二章 灯下\n灯下正文。\n").unwrap();
    let first = host
        .import_mut()
        .import_txt(txt.to_str().unwrap(), 1_000)
        .unwrap();
    assert_eq!(first.chapter_count, 2);
    let old_chapters = host.store().list_chapters(&first.book_id).unwrap();

    assert_eq!(
        host.reader_mut().open_at(&first.book_id, 1, 2),
        ReaderStatus::Ready
    );
    host.reader_mut().save_progress(1_500).unwrap();
    host.bookmarks_mut()
        .toggle(AddBookmarkCommand {
            book_id: first.book_id.clone(),
            book_name: first.book_name.clone(),
            book_author: "本地导入".into(),
            chapter_id: Some(old_chapters[1].id.clone()),
            chapter_index: 1,
            chapter_offset: 2,
            chapter_title: "第二章 灯下".into(),
            excerpt: "灯下正文".into(),
            note: String::new(),
            now_ms: 1_500,
        })
        .unwrap();

    // 文件开头新增一章后再导入：同一本书替换目录，旧进度/书签按标题跟随到新章节。
    fs::write(
        &txt,
        "序章 前缘\n前缘正文。\n第一章 开端\n开端正文。\n第二章 灯下\n灯下正文。\n",
    )
    .unwrap();
    let second = host
        .import_mut()
        .import_txt(txt.to_str().unwrap(), 2_000)
        .unwrap();
    assert!(!second.created);
    assert_eq!(second.book_id, first.book_id);
    assert_eq!(second.chapter_count, 3);
    let chapters = host.store().list_chapters(&second.book_id).unwrap();

    let progress = host.store().get_progress(&second.book_id).unwrap().unwrap();
    assert_eq!(progress.chapter_title, "第二章 灯下");
    assert_eq!(progress.anchor.chapter_index, 2);
    assert_eq!(progress.anchor.chapter_offset, 2);
    assert_eq!(
        progress.anchor.chapter_id.as_deref(),
        Some(chapters[2].id.as_str())
    );

    let bookmarks = host.bookmarks_mut().load_all();
    assert_eq!(bookmarks.bookmarks.len(), 1);
    let bookmark = &bookmarks.bookmarks[0];
    assert_eq!(
        bookmark.chapter_id.as_deref(),
        Some(chapters[2].id.as_str())
    );
    assert_eq!(bookmark.chapter_index, 2);
    assert_eq!(bookmark.chapter_title, "第二章 灯下");
    assert_eq!(bookmark.chapter_offset, 2);

    let file = host
        .store()
        .get_local_book_file(&second.book_id)
        .unwrap()
        .unwrap();
    assert_eq!(file.file_path, txt.to_str().unwrap());
    let books = match host.bookshelf_mut().load().clone() {
        xy_reader_app::BookshelfState::Ready(books) => books,
        _ => panic!("bookshelf should be ready"),
    };
    assert_eq!(books.len(), 1);
}

#[test]
fn import_assigns_existing_literature_group_and_canonicalizes_path() {
    let dir = tempdir().unwrap();
    let source = Arc::new(FixtureSource::new());
    let mut host = open_host(&dir, &source);
    let literature = host.bookshelf_mut().create_group("文学", 800).unwrap();
    let txt = dir.path().join("文学归组.txt");
    fs::write(&txt, "第一章 初见\n正文一\n第二章 再会\n正文二\n").unwrap();
    let first = host
        .import_mut()
        .import_txt(txt.to_str().unwrap(), 900)
        .unwrap();
    assert!(first.created);
    let summaries = host.bookshelf_mut().refresh_summaries().unwrap();
    let lit = summaries
        .iter()
        .find(|item| item.id.as_deref() == Some(literature.id.as_str()))
        .unwrap();
    assert_eq!(lit.book_count, 1);
    let second_path = dir.path().join(".").join("文学归组.txt");
    let second = host
        .import_mut()
        .import_txt(second_path.to_str().unwrap(), 1_000)
        .unwrap();
    assert!(!second.created);
    assert_eq!(second.book_id, first.book_id);
    let summaries = host.bookshelf_mut().refresh_summaries().unwrap();
    let lit = summaries
        .iter()
        .find(|item| item.id.as_deref() == Some(literature.id.as_str()))
        .unwrap();
    assert_eq!(lit.book_count, 1, "重导不得重复归组或新建书");
}
