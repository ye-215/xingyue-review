#[cfg(test)]
mod tests {
    use crate::BookGroupStore;
    use crate::{BookStore, ChapterStore, ReadingProgressStore};
    use xy_reader_model::{
        new_entity_id, Book, Chapter, ReadingAnchor, ReadingProgress, SaveProgressOutcome,
    };

    use crate::SqliteReaderStore;

    fn test_book() -> Book {
        Book::new(
            "测试书",
            "作者",
            "fixture",
            "测试源",
            "book://1",
            "toc://1",
            100,
        )
    }

    #[test]
    fn migration_is_idempotent() {
        let store = SqliteReaderStore::open_in_memory().unwrap();
        assert_eq!(store.schema_version().unwrap(), 11);
    }

    #[test]
    fn delete_book_cascades_chapters_and_progress() {
        let store = SqliteReaderStore::open_in_memory().unwrap();
        let book = test_book();
        store.upsert_book(&book).unwrap();
        let chapter = Chapter {
            id: new_entity_id(),
            book_id: book.id.clone(),
            chapter_index: 0,
            url: "u1".into(),
            title: "第一章".into(),
            is_volume: false,
            base_url: None,
        };
        store
            .replace_chapters(&book.id, &[chapter.clone()])
            .unwrap();
        let progress = ReadingProgress {
            book_id: book.id.clone(),
            anchor: ReadingAnchor::from_chapter(&chapter, 2),
            chapter_title: chapter.title.clone(),
            device_id: "d".into(),
            updated_at: 10,
        };
        assert_eq!(
            store.save_progress_if_newer(&progress).unwrap(),
            SaveProgressOutcome::Saved
        );

        assert!(store.delete_book(&book.id).unwrap());
        assert!(store.get_book(&book.id).unwrap().is_none());
        assert!(store.list_chapters(&book.id).unwrap().is_empty());
        assert!(store.get_progress(&book.id).unwrap().is_none());
    }

    #[test]
    fn migration_0011_renames_reserved_and_invalid_group_names_keep_membership() {
        use rusqlite::{params, Connection};

        let path = std::env::temp_dir().join(format!(
            "xy-migration-0011-{}.db",
            xy_reader_model::new_entity_id()
        ));
        {
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(
                "CREATE TABLE schema_migrations (
                    version INTEGER PRIMARY KEY,
                    name TEXT NOT NULL,
                    applied_at INTEGER NOT NULL
                );",
            )
            .unwrap();
            for &(version, name, sql) in crate::database::migrations::MIGRATIONS {
                if version <= 10 {
                    conn.execute_batch(sql).unwrap();
                    conn.execute(
                        "INSERT INTO schema_migrations(version, name, applied_at) VALUES (?1, ?2, 1)",
                        params![version, name],
                    )
                    .unwrap();
                }
            }
            for (id, name) in [
                ("legacy-all", "全部"),
                ("legacy-default", " 默认 "),
                ("legacy-blank", "   "),
                ("legacy-long", "超过十二个字符的旧分组名称"),
                ("legacy-good", "旧收藏"),
            ] {
                conn.execute(
                    "INSERT INTO book_groups(id, name, sort_order, is_builtin, created_at, updated_at)
                     VALUES (?1, ?2, 0, 0, 1, 1)",
                    params![id, name],
                )
                .unwrap();
            }
            conn.execute(
                "INSERT INTO books(id, name, author, source_key, source_name, book_url, toc_url,
                    total_chapter_count, manual_order, created_at, updated_at)
                 VALUES ('book-a', '书', '作者', 'fixture', '源', 'u', 't', 0, 0, 1, 1)",
                [],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO book_group_members(book_id, group_id, sort_order)
                 VALUES ('book-a', 'legacy-all', 0)",
                [],
            )
            .unwrap();
        }
        let store = SqliteReaderStore::open(&path).unwrap();
        assert_eq!(store.schema_version().unwrap(), 11);
        {
            let conn = store.lock().unwrap();
            let renamed: Vec<(String, String)> = conn
                .prepare("SELECT id, name FROM book_groups ORDER BY id")
                .unwrap()
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
                .unwrap()
                .map(Result::unwrap)
                .collect();
            for (id, name) in &renamed {
                assert_ne!(name, "全部");
                assert_ne!(name.trim(), "默认");
                assert!(!name.trim().is_empty());
                assert!(
                    name.chars().count() <= 12,
                    "{id} 改名后仍超过 12 字：{name}"
                );
            }
            let good_name: String = conn
                .query_row(
                    "SELECT name FROM book_groups WHERE id = 'legacy-good'",
                    [],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(good_name, "旧收藏");
            let members: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM book_group_members WHERE book_id = 'book-a' AND group_id = 'legacy-all'",
                    [],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(members, 1, "迁移仅改名，不删除成员关系");
        }
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn daily_stats_follow_local_date_and_rebuild_replaces_legacy_utc_rows() {
        use std::sync::Arc;

        use crate::{ReaderSettingsStore, ReadingSessionStore};
        use xy_reader_model::reader::ReadingSession;
        use xy_reader_model::{FixedOffsetLocalDateProvider, LocalDateProvider};

        let store = SqliteReaderStore::open_in_memory_with_local_date_provider(Arc::new(
            FixedOffsetLocalDateProvider::new(480),
        ))
        .unwrap();
        let book = test_book();
        store.upsert_book(&book).unwrap();
        let session = ReadingSession {
            id: "s-midnight".into(),
            device_id: "d".into(),
            book_id: Some(book.id.clone()),
            book_key: book.id.clone(),
            book_name: book.name.clone(),
            book_author: book.author.clone(),
            chapter_index: Some(0),
            // 2026-12-25T15:50Z～15:55Z：UTC 当天 25 日，但东八区本地 23:50～23:55 仍是 25 日。
            start_at: 1_798_213_800_000,
            end_at: 1_798_214_100_000,
            word_count: 42,
            created_at: 1_798_214_100_000,
        };
        store.insert_session(&session).unwrap();
        let local = store.load_daily_totals("d", "2026-12-25").unwrap();
        assert_eq!(local.read_ms, 300_000);
        assert_eq!(local.read_words, 42);
        assert_eq!(local.book_count, 1);
        let utc_day = store.load_daily_totals("d", "2026-12-26").unwrap();
        assert_eq!(utc_day.read_ms, 0);

        // 跨 UTC 日界但东八区同属 26 日：16:05Z 起算为本地 12-26 00:05。
        let second = ReadingSession {
            id: "s-next".into(),
            device_id: "d".into(),
            book_id: Some(book.id.clone()),
            book_key: book.id.clone(),
            book_name: book.name.clone(),
            book_author: book.author.clone(),
            chapter_index: Some(0),
            start_at: 1_798_214_700_000,
            end_at: 1_798_214_760_000,
            word_count: 7,
            created_at: 1_798_214_760_000,
        };
        store.insert_session(&second).unwrap();
        assert_eq!(
            store
                .load_daily_totals("d", "2026-12-26")
                .unwrap()
                .read_words,
            7
        );

        // 旧版本按 UTC 写入的日汇总（26 日）在建标记后重算时应被替换为本地日期口径（第二段归 26 日）。
        {
            let conn = store.lock().unwrap();
            conn.execute("DELETE FROM reading_daily_stats", []).unwrap();
            conn.execute(
                "INSERT INTO reading_daily_stats (
                    device_id, book_key, stat_date, read_ms, read_words,
                    first_read_at, last_read_at, updated_at
                 ) VALUES (?1, ?2, '2026-12-25', 0, 999, 0, 0, 0)",
                rusqlite::params!["d", book.id],
            )
            .unwrap();
        }
        let provider = FixedOffsetLocalDateProvider::new(480);
        assert_eq!(provider.local_date(session.start_at), "2026-12-25");
        store.rebuild_all_summaries().unwrap();
        let local = store.load_daily_totals("d", "2026-12-25").unwrap();
        assert_eq!(local.read_ms, 300_000);
        assert_eq!(local.read_words, 42);
        assert_eq!(local.book_count, 1);
        let next = store.load_daily_totals("d", "2026-12-26").unwrap();
        assert_eq!(next.read_ms, 60_000);
        assert_eq!(next.read_words, 7);
        assert_eq!(next.book_count, 1);
        // 重新打开持久化存储时标记缺失场景由 Host 负责；这里校验设置键可读写。
        store
            .set_setting("stats.local_date_offset_min", "null", 1)
            .unwrap();
        assert_eq!(
            store
                .get_setting("stats.local_date_offset_min")
                .unwrap()
                .as_deref(),
            Some("null")
        );
    }

    #[test]
    fn file_database_group_queries_do_not_write_on_read_pool() {
        let path = std::env::temp_dir().join(format!(
            "xingyue-read-pool-groups-{}-{}.slite",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let store = SqliteReaderStore::open(&path).unwrap();
        assert_eq!(store.read_pool_size(), 2);
        assert!(store.list_book_groups().is_ok());
        assert!(store.list_group_summaries().is_ok());
        drop(store);
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(path.with_extension("slite-wal"));
        let _ = std::fs::remove_file(path.with_extension("slite-shm"));
    }

    #[test]
    fn file_database_opens_read_pool_and_reads_see_committed_writes() {
        let path = std::env::temp_dir().join(format!(
            "xingyue-read-pool-{}-{}.slite",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let store = SqliteReaderStore::open(&path).unwrap();
        assert_eq!(store.read_pool_size(), 2);
        let book = test_book();
        store.upsert_book(&book).unwrap();
        let loaded = store.list_books().unwrap();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].id, book.id);
        drop(store);
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(path.with_extension("slite-wal"));
        let _ = std::fs::remove_file(path.with_extension("slite-shm"));
    }
}
