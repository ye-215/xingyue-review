//! 字体导入/删除管理（XY-PLAN-015 Phase 3）。

use std::fs;
use std::path::Path;

use xy_reader_text::{inspect_font, SYSTEM_DEFAULT_FONT_ID};

use super::manager::{
    FontError, FontManager, MAX_IMPORT_FONT_BYTES, MAX_IMPORT_FONT_COUNT, MAX_IMPORT_TOTAL_BYTES,
};
use super::state::{normalize_id, now_unix_secs, write_atomic, ImportedFont};
use xy_reader_text::font_sha256;

impl FontManager {
    /// 删除内置字体（当前使用中拒绝删除）。
    pub fn delete_builtin(&mut self, logical_id: &str) -> Result<(), FontError> {
        let id = normalize_id(logical_id);
        if self.active_font == id {
            return Err(FontError::ActiveFontCannotBeDeleted(id));
        }
        let Some(record) = self.installed_builtins.remove(&id) else {
            return Err(FontError::NotInstalled(id));
        };
        let Some(spec) = self.specs.iter().find(|s| s.logical_id == id) else {
            return Ok(());
        };
        let dir = self.builtin_font_path(spec).parent().map(Path::to_path_buf);
        let old_active = self.active_font.clone();
        let old_installed = self.installed_builtins.clone();
        if let Err(err) = self.persist_state() {
            self.active_font = old_active;
            self.installed_builtins = old_installed;
            return Err(err);
        }
        if let Some(dir) = dir {
            let _ = fs::remove_dir_all(dir);
        }
        let _ = record;
        self.failed.remove(&id);
        Ok(())
    }

    /// 删除导入字体（当前使用中拒绝删除）。
    pub fn delete_imported(&mut self, logical_id: &str) -> Result<(), FontError> {
        let id = normalize_id(logical_id);
        if self.active_font == id {
            return Err(FontError::ActiveFontCannotBeDeleted(id));
        }
        let Some(index) = self.imported.iter().position(|r| r.logical_id == id) else {
            return Err(FontError::NotInstalled(id));
        };
        let record = self.imported.remove(index);
        let old_imported = {
            let mut v = self.imported.clone();
            v.insert(index, record.clone());
            v
        };
        if let Err(err) = self.persist_state() {
            self.imported = old_imported;
            return Err(err);
        }
        if let Some(dir) = self.data_dir.join(&record.relative_path).parent() {
            let _ = fs::remove_dir_all(dir);
        }
        Ok(())
    }

    /// 删除当前使用中字体前先回退系统默认，再删除；返回新的 active 字体 ID。
    pub fn remove_font(&mut self, logical_id: &str) -> Result<String, FontError> {
        let id = normalize_id(logical_id);
        if id == SYSTEM_DEFAULT_FONT_ID {
            return Err(FontError::ActiveFontCannotBeDeleted(id));
        }
        if self.active_font == id {
            self.set_active(SYSTEM_DEFAULT_FONT_ID)?;
        }
        if id.starts_with("builtin:") {
            self.delete_builtin(&id)?;
        } else if id.starts_with("imported:") {
            self.delete_imported(&id)?;
        } else {
            return Err(FontError::UnknownFont(id));
        }
        Ok(self.active_font.clone())
    }

    /// 导入本地 `.ttf/.otf` 字体：校验格式/大小/总量/字体解析，复制到私有目录并写 `fonts.json`。
    pub fn import_font(
        &mut self,
        original_filename: &str,
        bytes: &[u8],
    ) -> Result<ImportedFont, FontError> {
        let ext = Path::new(original_filename)
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_default();
        if ext != "ttf" && ext != "otf" {
            return Err(FontError::UnsupportedFormat(original_filename.to_string()));
        }
        let size_bytes = bytes.len() as u64;
        if size_bytes > MAX_IMPORT_FONT_BYTES {
            return Err(FontError::FileTooLarge(size_bytes));
        }
        let sha256 = font_sha256(bytes);
        if let Some(existing) = self.imported.iter().find(|r| r.sha256 == sha256) {
            return Ok(existing.clone());
        }
        let total: u64 = self.imported.iter().map(|r| r.size_bytes).sum();
        if self.imported.len() >= MAX_IMPORT_FONT_COUNT
            || total.saturating_add(size_bytes) > MAX_IMPORT_TOTAL_BYTES
        {
            return Err(FontError::ImportLimitExceeded);
        }
        let metadata = inspect_font(bytes).map_err(FontError::InvalidFont)?;
        let logical_id = format!("imported:{sha256}");
        let display_name = Path::new(original_filename)
            .file_stem()
            .and_then(|s| s.to_str())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(&metadata.family_name)
            .to_string();
        let relative_path = format!("fonts/imported/{sha256}/font.{ext}");
        let final_path = self.data_dir.join(&relative_path);
        write_atomic(&final_path, bytes)?;
        let record = ImportedFont {
            logical_id: logical_id.clone(),
            display_name,
            family_name: metadata.family_name,
            style: format!("Regular {}", metadata.weight),
            relative_path,
            sha256,
            size_bytes,
            imported_at_unix: now_unix_secs(),
        };
        self.imported.push(record.clone());
        if let Err(err) = self.persist_state() {
            self.imported.pop();
            let _ = fs::remove_file(&final_path);
            return Err(err);
        }
        Ok(record)
    }
}
