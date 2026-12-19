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
    pub balance: Option<String>,
    pub weekly_label: Option<String>,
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
