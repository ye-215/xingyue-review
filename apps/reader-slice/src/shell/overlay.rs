//! 全局浮层栈（XY-ARCH-008 §2/§4；XY-DESIGN-006 §4.7）。
//!
//! 阅读页与全局确认框的唯一浮层事实源；窗口布尔值仅由 Binder 从此栈投影。

/// 浮层变体；声明顺序不代表关闭顺序，关闭优先级见 `OverlayStack::dismiss_top`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub(crate) enum Overlay {
    Confirm,
    ReaderCache,
    ReaderLog,
    BookSwitchTopMenu,
    BookSwitchOptions,
    BookSwitchGroups,
    BookSwitchMain,
    ReaderSettings,
    ReaderMargin,
    ReaderDictionary,
    ReaderMoreMenu,
    ReaderToc,
}

impl Overlay {
    /// 越小越先关闭（XY-DESIGN-006 §4.7 原文顺序）。
    pub(crate) fn dismiss_priority(self) -> u8 {
        match self {
            Self::Confirm => 0,
            Self::ReaderCache | Self::ReaderLog => 1,
            Self::BookSwitchTopMenu => 2,
            Self::BookSwitchOptions => 3,
            Self::BookSwitchGroups => 4,
            Self::BookSwitchMain => 5,
            Self::ReaderSettings | Self::ReaderMargin => 6,
            Self::ReaderDictionary => 7,
            Self::ReaderMoreMenu => 8,
            Self::ReaderToc => 9,
        }
    }
}

#[derive(Debug, Default)]
pub(crate) struct OverlayStack {
    stack: Vec<Overlay>,
}

impl OverlayStack {
    /// 压入浮层；已存在时先移除再压到顶部，避免重复。
    pub(crate) fn push(&mut self, overlay: Overlay) {
        self.stack.retain(|item| *item != overlay);
        self.stack.push(overlay);
    }

    #[allow(dead_code)]
    pub(crate) fn pop(&mut self) -> Option<Overlay> {
        self.stack.pop()
    }

    /// 关闭当前最上层（按规范关闭顺序，而不是压栈顺序）。
    pub(crate) fn dismiss_top(&mut self) -> Option<Overlay> {
        let top = self
            .stack
            .iter()
            .copied()
            .min_by_key(|overlay| overlay.dismiss_priority())?;
        self.remove(top);
        Some(top)
    }

    #[allow(dead_code)]
    pub(crate) fn current(&self) -> Option<Overlay> {
        self.stack.last().copied()
    }

    pub(crate) fn contains(&self, overlay: Overlay) -> bool {
        self.stack.contains(&overlay)
    }

    pub(crate) fn remove(&mut self, overlay: Overlay) -> bool {
        let before = self.stack.len();
        self.stack.retain(|item| *item != overlay);
        before != self.stack.len()
    }

    /// 移除换源主弹层及其所属子层（离开阅读页/关闭换源时）。
    pub(crate) fn remove_book_switch_family(&mut self) {
        self.stack.retain(|overlay| {
            !matches!(
                overlay,
                Overlay::BookSwitchMain
                    | Overlay::BookSwitchTopMenu
                    | Overlay::BookSwitchOptions
                    | Overlay::BookSwitchGroups
            )
        });
    }

    pub(crate) fn clear(&mut self) {
        self.stack.clear();
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.stack.is_empty()
    }

    #[allow(dead_code)]
    pub(crate) fn snapshot(&self) -> Vec<Overlay> {
        self.stack.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closes_top_overlay_first() {
        let mut stack = OverlayStack::default();
        stack.push(Overlay::ReaderMoreMenu);
        stack.push(Overlay::BookSwitchMain);
        assert_eq!(stack.current(), Some(Overlay::BookSwitchMain));
        assert_eq!(stack.pop(), Some(Overlay::BookSwitchMain));
        assert_eq!(stack.current(), Some(Overlay::ReaderMoreMenu));
        assert!(!stack.is_empty());
    }

    #[test]
    fn dismiss_priority_matches_design_order() {
        let mut stack = OverlayStack::default();
        stack.push(Overlay::ReaderToc);
        stack.push(Overlay::ReaderSettings);
        stack.push(Overlay::BookSwitchMain);
        stack.push(Overlay::BookSwitchTopMenu);
        stack.push(Overlay::ReaderCache);
        stack.push(Overlay::ReaderDictionary);
        assert_eq!(stack.dismiss_top(), Some(Overlay::ReaderCache));
        assert_eq!(stack.dismiss_top(), Some(Overlay::BookSwitchTopMenu));
        assert_eq!(stack.dismiss_top(), Some(Overlay::BookSwitchMain));
        assert_eq!(stack.dismiss_top(), Some(Overlay::ReaderSettings));
        assert_eq!(stack.dismiss_top(), Some(Overlay::ReaderDictionary));
        assert_eq!(stack.dismiss_top(), Some(Overlay::ReaderToc));
        assert_eq!(stack.dismiss_top(), None);
    }

    #[test]
    fn reader_dictionary_sits_between_settings_and_more() {
        assert_eq!(Overlay::ReaderDictionary.dismiss_priority(), 7);
        let mut stack = OverlayStack::default();
        stack.push(Overlay::ReaderMoreMenu);
        stack.push(Overlay::ReaderDictionary);
        stack.push(Overlay::ReaderSettings);
        assert_eq!(stack.dismiss_top(), Some(Overlay::ReaderSettings));
        assert_eq!(stack.dismiss_top(), Some(Overlay::ReaderDictionary));
        assert_eq!(stack.dismiss_top(), Some(Overlay::ReaderMoreMenu));
    }

    #[test]
    fn confirm_is_highest_priority() {
        let mut stack = OverlayStack::default();
        stack.push(Overlay::ReaderSettings);
        stack.push(Overlay::Confirm);
        assert_eq!(stack.dismiss_top(), Some(Overlay::Confirm));
        assert_eq!(stack.current(), Some(Overlay::ReaderSettings));
    }

    #[test]
    fn pushing_existing_overlay_does_not_duplicate() {
        let mut stack = OverlayStack::default();
        stack.push(Overlay::ReaderSettings);
        stack.push(Overlay::ReaderToc);
        stack.push(Overlay::ReaderSettings);
        assert_eq!(
            stack.snapshot(),
            vec![Overlay::ReaderToc, Overlay::ReaderSettings]
        );
    }
}
