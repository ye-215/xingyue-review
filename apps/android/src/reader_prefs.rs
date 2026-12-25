//! 阅读排版偏好：持久化、归一化与小屏/桌面布局参数生成。

use xy_reader::LayoutOptions;

pub(crate) const READER_PREFS_KEY: &str = "reader_prefs";

#[derive(Clone, Debug)]
pub(crate) struct ReaderPrefs {
    pub(crate) font_size: f32,
    pub(crate) line_height: f32,
    pub(crate) paragraph_spacing: f32,
    pub(crate) indent: f32,
    pub(crate) flip_mode: String,
    pub(crate) brightness: f32,
}

impl Default for ReaderPrefs {
    fn default() -> Self {
        Self {
            font_size: 44.0,
            line_height: 1.75,
            paragraph_spacing: 0.8,
            indent: 2.0,
            flip_mode: "edge".to_string(),
            brightness: 1.0,
        }
    }
}

impl ReaderPrefs {
    pub(crate) fn normalized(mut self) -> Self {
        if ![38.0, 44.0, 50.0, 58.0].contains(&self.font_size) {
            self.font_size = 44.0;
        }
        if ![1.55, 1.75, 1.95].contains(&self.line_height) {
            self.line_height = 1.75;
        }
        if ![0.4, 0.8, 1.2].contains(&self.paragraph_spacing) {
            self.paragraph_spacing = 0.8;
        }
        if ![0.0, 2.0].contains(&self.indent) {
            self.indent = 2.0;
        }
        if !["edge", "half"].contains(&self.flip_mode.as_str()) {
            self.flip_mode = "edge".to_string();
        }
        if ![0.7, 0.8, 0.9, 1.0].contains(&self.brightness) {
            self.brightness = 1.0;
        }
        self
    }

    pub(crate) fn load(storage: &xy_storage::Storage) -> Self {
        let mut prefs = Self::default();
        if let Some(raw) = storage.get_setting(READER_PREFS_KEY).ok().flatten() {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&raw) {
                if let Some(x) = v.get("font_size").and_then(|x| x.as_f64()) {
                    prefs.font_size = x as f32;
                }
                if let Some(x) = v.get("line_height").and_then(|x| x.as_f64()) {
                    prefs.line_height = x as f32;
                }
                if let Some(x) = v.get("paragraph_spacing").and_then(|x| x.as_f64()) {
                    prefs.paragraph_spacing = x as f32;
                }
                if let Some(x) = v.get("indent").and_then(|x| x.as_f64()) {
                    prefs.indent = x as f32;
                }
                if let Some(x) = v.get("flip_mode").and_then(|x| x.as_str()) {
                    prefs.flip_mode = x.to_string();
                }
                if let Some(x) = v.get("brightness").and_then(|x| x.as_f64()) {
                    prefs.brightness = x as f32;
                }
            }
        }
        prefs.normalized()
    }

    pub(crate) fn save(&self, storage: &xy_storage::Storage) -> Result<(), String> {
        let value = serde_json::json!({
            "font_size": self.font_size,
            "line_height": self.line_height,
            "paragraph_spacing": self.paragraph_spacing,
            "indent": self.indent,
            "flip_mode": self.flip_mode,
            "brightness": self.brightness,
        });
        storage
            .set_setting(READER_PREFS_KEY, &value.to_string())
            .map_err(|e| format!("保存阅读设置失败：{e}"))
    }

    pub(crate) fn layout(&self) -> LayoutOptions {
        let mut opts = LayoutOptions::default();
        opts.font_size_px = self.font_size;
        opts.line_height = self.line_height;
        opts.paragraph_spacing_em = self.paragraph_spacing;
        opts.first_line_indent_em = self.indent;
        opts
    }
}

