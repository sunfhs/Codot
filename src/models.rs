use std::time::SystemTime;

#[derive(Clone, Debug, Default)]
pub struct UsageSection {
    /// Used percent. Missing observations must never render as a full allowance.
    pub percentage: Option<f64>,
    pub resets_at: Option<SystemTime>,
}

#[derive(Clone, Debug, Default)]
pub struct UsageData {
    pub observed_at: Option<SystemTime>,
    // Per-window samples for Claude Desktop. Missing entries are not zeroes.
    pub sampled: [Option<SystemTime>; 2],
    pub cached: [bool; 2],
    pub additional: Vec<(String, UsageSection)>,
    pub session: UsageSection,
    pub weekly: UsageSection,
}

#[derive(Clone, Debug, Default)]
pub struct AppUsageData {
    pub claude_code: Option<UsageData>,
    pub codex: Option<UsageData>,
    pub antigravity: Option<UsageData>,
}

impl UsageData {
    pub fn has_short_window(&self) -> bool {
        self.session.percentage.is_some() || self.session.resets_at.is_some()
    }
    pub fn window_expired(&self, i: usize, now: SystemTime) -> bool {
        let section = if i == 0 { &self.session } else { &self.weekly };
        if let Some(t) = section.resets_at {
            return t <= now;
        }
        self.sampled[i].is_some_and(|t| {
            now.duration_since(t)
                .map_or(true, |a| a.as_secs() >= if i == 0 { 18000 } else { 86400 })
        })
    }
    /// An older local history entry may fill a gap, never roll back a newer reading.
    /// Retain the expired reset as a watermark against replay of pre-reset samples.
    pub fn merge_desktop(&mut self, old: &Self, now: SystemTime) {
        if self.observed_at.is_none() || old.observed_at.is_none() {
            return;
        }
        for i in 0..2 {
            let before = if i == 0 { &old.session } else { &old.weekly };
            let current = if i == 0 {
                &mut self.session
            } else {
                &mut self.weekly
            };
            let Some(at) = old.sampled[i] else { continue };
            if self.sampled[i].is_none_or(|new| {
                new < at || before.resets_at.is_some_and(|end| end <= now && new < end)
            }) {
                *current = before.clone();
                self.sampled[i] = Some(at);
                self.cached[i] = true;
                if old.window_expired(i, now) {
                    current.percentage = None;
                }
            } else if current.resets_at.is_none() && before.resets_at.is_some_and(|end| end > now) {
                current.resets_at = before.resets_at;
            }
        }
        self.observed_at = self
            .sampled
            .into_iter()
            .flatten()
            .max()
            .or(self.observed_at);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};
    fn t(s: u64) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(s)
    }
    fn page(time: u64, session: Option<f64>, weekly: Option<f64>) -> UsageData {
        UsageData {
            observed_at: Some(t(time)),
            sampled: [session.map(|_| t(time)), weekly.map(|_| t(time))],
            session: UsageSection {
                percentage: session,
                resets_at: session.map(|_| t(500)),
            },
            weekly: UsageSection {
                percentage: weekly,
                resets_at: weekly.map(|_| t(10000)),
            },
            ..Default::default()
        }
    }
    #[test]
    fn weekly_refresh_does_not_refresh_or_erase_session() {
        let mut old = page(100, Some(6.), Some(68.));
        for now in [110, 230, 499] {
            let mut new = page(now, None, Some(70.));
            new.merge_desktop(&old, t(now));
            assert_eq!(new.session.percentage, Some(6.));
            assert_eq!(new.session.resets_at, Some(t(500)));
            assert_eq!(new.weekly.percentage, Some(70.));
            assert_eq!(new.sampled, [Some(t(100)), Some(t(now))]);
            assert_eq!(new.cached, [true, false]);
            old = new;
        }
        let mut updated = page(499, Some(14.), None);
        updated.merge_desktop(&old, t(499));
        assert_eq!(updated.session.percentage, Some(14.));
        assert_eq!(updated.cached, [false, true]);
    }
    #[test]
    fn missing_session_expires_and_history_cannot_replay_it() {
        let old = page(100, Some(6.), Some(68.));
        let mut new = page(500, None, Some(71.));
        new.merge_desktop(&old, t(500));
        assert!(new.session.percentage.is_none());
        assert_eq!(new.weekly.percentage, Some(71.));
        let mut history = page(480, Some(7.), Some(68.));
        history.merge_desktop(&new, t(501));
        assert!(history.session.percentage.is_none());
        assert_eq!(history.weekly.percentage, Some(71.));
    }
    #[test]
    fn samples_without_reset_expire_independently() {
        let mut old = page(100, Some(0.), Some(80.));
        old.session.resets_at = None;
        old.weekly.resets_at = None;
        assert!(!old.window_expired(0, t(18099)));
        assert!(old.window_expired(0, t(18100)));
        assert!(!old.window_expired(1, t(18100)));
    }
}
