use crate::scan::Entry;
use crate::ui::UIState;
use ratatui::Frame;
use std::path::PathBuf;

pub struct Tui {
    pub entries: Vec<Entry>,
    pub selected_index: usize,
    pub expanded_dirs: Vec<PathBuf>,
    pub total_size: u64,
    pub is_scanning: bool,
    pub is_complete: bool,
    pub ui_state: UIState,
}

impl Tui {
    pub fn new(_target: PathBuf) -> Self {
        Self {
            entries: Vec::new(),
            selected_index: 0,
            expanded_dirs: Vec::new(),
            total_size: 0,
            is_scanning: true,
            is_complete: false,
            ui_state: UIState::new(),
        }
    }

    pub fn is_complete(&self) -> bool {
        self.is_complete
    }

    pub fn move_selection(&mut self, delta: isize) {
        let max = self.visible_entries().saturating_sub(1);
        let new_index = (self.selected_index as isize + delta).clamp(0, max as isize);
        self.selected_index = new_index as usize;
    }

    pub fn goto_top(&mut self) {
        self.selected_index = 0;
    }

    pub fn goto_bottom(&mut self) {
        self.selected_index = self.visible_entries().saturating_sub(1);
    }

    pub fn expand_selection(&mut self) {
        let visible = self.get_visible_entries();
        if self.selected_index < visible.len() {
            let entry = &visible[self.selected_index];
            if entry.is_dir {
                if self.expanded_dirs.contains(&entry.path) {
                    self.expanded_dirs.retain(|p| p != &entry.path);
                } else {
                    self.expanded_dirs.push(entry.path.clone());
                }
            }
        }
    }

    pub fn collapse_selection(&mut self) {
        if !self.expanded_dirs.is_empty() {
            self.expanded_dirs.pop();
        }
    }

    pub fn visible_entries(&self) -> usize {
        let total = self.entries.len();
        let visible = total.saturating_sub(self.ui_state.scroll_offset);
        visible.min(20).max(1)
    }

    pub fn get_visible_entries(&self) -> Vec<Entry> {
        let start = self.ui_state.scroll_offset;
        let end = (start + self.visible_entries()).min(self.entries.len());
        if start >= self.entries.len() {
            return Vec::new();
        }
        self.entries[start..end].to_vec()
    }

    pub fn finish_scan(&mut self, entries: Vec<Entry>, total_size: u64) {
        self.entries = entries;
        self.total_size = total_size;
        self.is_scanning = false;
        self.is_complete = true;
        self.ui_state.progress = 100.0;
    }

    pub fn render(&mut self, frame: &mut Frame) {
        crate::ui::render_tui(frame, self);
    }
}

impl UIState {
    pub fn new() -> Self {
        Self {
            scroll_offset: 0,
            progress: 0.0,
        }
    }
}