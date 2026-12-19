//! UI-independent state for the Windows quota flyout. The order of rows
//! must never become the index of a provider in Monitor::services.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Service {
    Codex,
    Claude,
    Antigravity,
    Muse,
}
use Service::*;

pub const DEFAULT_ORDER: [Service; 4] = [Codex, Claude, Antigravity, Muse];

impl Service {
    pub fn poll_index(self) -> usize {
        match self {
            Claude => 0,
            Codex => 1,
            Antigravity => 2,
            Muse => 3,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Panel {
    pub rows: [Service; 4],
    pub pinned: Service,
}
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct Preferences {
    pub panel: Panel,
    #[serde(default = "full_size")]
    pub scale: u32,
    #[serde(default)]
    pub aliases: [String; 4],
    pub codex: bool,
    pub claude: bool,
    #[serde(default)]
    pub antigravity: bool,
    #[serde(default)]
    pub muse: bool,
}
fn full_size() -> u32 {
    100
}
impl Preferences {
    pub fn alias<'a>(&'a self, k: Service, fallback: &'a str) -> &'a str {
        let value = self.aliases[k.poll_index()].trim();
        if value.is_empty() {
            fallback
        } else {
            value
        }
    }
    pub fn rename(&mut self, k: Service, text: &str) -> bool {
        let value = text
            .trim()
            .chars()
            .filter(|c| !c.is_control())
            .take(18)
            .collect::<String>();
        let target = &mut self.aliases[k.poll_index()];
        if *target == value {
            return false;
        }
        *target = value;
        true
    }
    pub fn new(claude: bool, codex: bool) -> Self {
        let mut prefs = Self {
            scale: 100,
            aliases: Default::default(),
            panel: Panel {
                rows: DEFAULT_ORDER,
                pinned: Codex,
            },
            claude,
            codex,
            antigravity: false,
            muse: false,
        };
        prefs.normalize();
        prefs
    }
    pub fn normalize(&mut self) {
        self.scale = self.scale.clamp(50, 100);
        if !self.mask().contains(&true) {
            self.codex = true;
        }
        self.panel = Panel::restore(&self.panel.rows, Some(self.panel.pinned), self.mask());
    }
    pub fn mask(&self) -> [bool; 4] {
        [self.claude, self.codex, self.antigravity, self.muse]
    }
    pub fn polling(&self) -> [bool; 4] {
        self.mask()
    }
    pub fn active(&self) -> Vec<Service> {
        self.panel
            .rows
            .iter()
            .copied()
            .filter(|k| self.mask()[k.poll_index()])
            .collect()
    }
    pub fn switch(&mut self, k: Service) -> bool {
        if k == self.panel.pinned {
            return false;
        }
        match k {
            Claude => self.claude = !self.claude,
            Codex => self.codex = !self.codex,
            Muse => self.muse = !self.muse,
            Antigravity => self.antigravity = !self.antigravity,
        }
        true
    }
    pub fn select(&mut self, k: Service) -> bool {
        self.panel.pin(k, self.mask())
    }
    pub fn reorder(&mut self, k: Service, n: usize) -> bool {
        let mut visible = self.active();
        let Some(from) = visible.iter().position(|s| *s == k) else {
            return false;
        };
        if n >= visible.len() || n == from {
            return false;
        }
        let mask = self.mask();
        visible.remove(from);
        visible.insert(n, k);
        let mut next = visible.into_iter();
        for row in &mut self.panel.rows {
            if mask[row.poll_index()] {
                *row = next.next().unwrap();
            }
        }
        true
    }
}
impl Panel {
    /// enabled uses the logical service order (Muse at 3), not the display order.
    pub fn restore(saved: &[Service], pin: Option<Service>, enabled: [bool; 4]) -> Self {
        let mut rows = DEFAULT_ORDER;
        let mut next = 0;
        for &item in saved.iter().chain(DEFAULT_ORDER.iter()) {
            if !rows[..next].contains(&item) {
                rows[next] = item;
                next += 1;
            }
        }
        let pinned = pin
            .into_iter()
            .chain(DEFAULT_ORDER)
            .find(|s| enabled[s.poll_index()])
            .unwrap_or(Codex);
        Self { rows, pinned }
    }

    /// Only call on drop. Cancellation discards the visual preview.
    #[cfg(test)]
    pub fn move_to(&mut self, item: Service, dest: usize) -> bool {
        let Some(src) = self.rows.iter().position(|&s| s == item) else {
            return false;
        };
        if dest >= self.rows.len() || dest == src {
            return false;
        }
        if src < dest {
            self.rows[src..=dest].rotate_left(1);
        } else {
            self.rows[dest..=src].rotate_right(1);
        }
        true
    }

    pub fn pin(&mut self, item: Service, enabled: [bool; 4]) -> bool {
        if self.pinned == item || !enabled[item.poll_index()] {
            return false;
        }
        self.pinned = item;
        true
    }
}

/// None means the window is unsupported. A supported but unavailable
/// window still occupies a row so a network failure cannot change layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Window {
    Short,
    Week,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Row {
    pub window: Window,
    pub remaining: Option<u8>,
    pub reset_unix: Option<u64>,
}
pub fn display_rows(short: Option<Row>, week: Option<Row>) -> Vec<Row> {
    [short, week].into_iter().flatten().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn aliases_and_scale_follow_identity() {
        let mut p = Preferences::new(true, true);
        p.rename(Claude, "  Work  ");
        p.scale = 75;
        p.reorder(Claude, 0);
        let mut restored: Preferences =
            serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert_eq!(restored.alias(Claude, "default"), "Work");
        assert_eq!(restored.scale, 75);
        restored.rename(Claude, " ");
        assert_eq!(restored.alias(Claude, "default"), "default");
        restored.scale = 40;
        restored.normalize();
        assert_eq!(restored.scale, 50);
    }
    #[test]
    fn settings_roundtrip_keeps_hidden_slots_and_selection() {
        let mut p = Preferences::new(true, true);
        p.panel.rows = [Codex, Muse, Claude, Antigravity];
        assert!(p.select(Claude));
        assert!(p.reorder(Claude, 0));
        assert_eq!(p.panel.rows, [Claude, Muse, Codex, Antigravity]);
        assert!(!p.switch(Claude));
        assert!(p.switch(Codex));
        assert!(!p.select(Muse));
        assert!(p.switch(Antigravity));
        assert!(p.switch(Antigravity));
        let mut q: Preferences = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        q.normalize();
        assert_eq!(q.panel, p.panel);
        assert_eq!(q.active(), vec![Claude]);
        assert!(q.switch(Codex));
        assert_eq!(q.active(), vec![Claude, Codex]);
    }
    #[test]
    fn restore_repairs_missing_and_duplicate_entries() {
        let p = Panel::restore(&[Claude, Claude], None, [true; 4]);
        assert_eq!(p.rows, [Claude, Codex, Antigravity, Muse]);
        assert_eq!(p.pinned, Codex);
    }
    #[test]
    fn weekly_only_and_missing_are_distinct() {
        let week = Row {
            window: Window::Week,
            remaining: Some(0),
            reset_unix: None,
        };
        let short = Row {
            window: Window::Short,
            remaining: None,
            reset_unix: None,
        };
        assert_eq!(display_rows(None, Some(week)), vec![week]);
        assert_eq!(display_rows(Some(short), Some(week)), vec![short, week]);
        assert_eq!(display_rows(None, None), vec![]);
    }
    #[test]
    fn legacy_single_service_survives() {
        let p = Panel::restore(&[], None, [false, false, true, false]);
        assert_eq!(p.pinned, Antigravity);
    }
    #[test]
    fn pinned_identity_survives_every_move_and_reload() {
        for pin in DEFAULT_ORDER {
            for item in DEFAULT_ORDER {
                for dest in 0..4 {
                    let mut p = Panel::restore(&[], None, [true; 4]);
                    p.pin(pin, [true; 4]);
                    p.move_to(item, dest);
                    assert_eq!(p.rows[dest], item);
                    assert_eq!(p.pinned, pin);
                    assert_eq!(p, Panel::restore(&p.rows, Some(pin), [true; 4]));
                }
            }
        }
    }
    #[test]
    fn stable_order_and_invalid_actions() {
        let mut p = Panel::restore(&[], None, [true; 4]);
        assert!(p.move_to(Antigravity, 0));
        assert_eq!(p.rows, [Antigravity, Codex, Claude, Muse]);
        assert!(!p.move_to(Claude, 4));
        assert!(!p.pin(Claude, [false, true, true, true]));
        assert_eq!(p.pinned, Codex);
        assert!(p.move_to(Antigravity, 2));
        assert_eq!(p.rows, DEFAULT_ORDER);
    }
}
