use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::Deserialize;

use crate::diagnose;
use crate::localization::Strings;
use crate::models::{UsageData, UsageSection};
use crate::native_interop;

const USAGE_URL: &str = "https://api.anthropic.com/api/oauth/usage";
const CODEX_USAGE_URL: &str = "https://chatgpt.com/backend-api/wham/usage";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PollError {
    AuthRequired,
    NoCredentials,
    TokenExpired,
    NetworkUnavailable,
    RateLimited(Option<u32>),
    ServerError,
    RequestFailed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UsageWindowKind {
    Session,
    Weekly,
}

impl PollError {
    pub fn category(self) -> &'static str {
        match self {
            Self::AuthRequired => "auth_required",
            Self::NoCredentials => "no_credentials",
            Self::TokenExpired => "token_expired",
            Self::NetworkUnavailable => "network_unavailable",
            Self::RateLimited(_) => "rate_limited",
            Self::ServerError => "server_error",
            Self::RequestFailed => "invalid_response",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CredentialWatchMode {
    ActiveSource,
    AllSources,
    Codex,
}

pub type CredentialWatchSnapshot = Vec<String>;

#[derive(Deserialize)]
struct UsageResponse {
    five_hour: Option<serde_json::Value>,
    seven_day: Option<serde_json::Value>,
    #[serde(flatten)]
    extra: std::collections::BTreeMap<String, serde_json::Value>,
}

#[derive(Deserialize)]
struct UsageBucket {
    utilization: f64,
    resets_at: Option<String>,
}

#[derive(Deserialize)]
struct CodexAuthFile {
    tokens: Option<CodexTokenData>,
}

#[derive(Clone, Deserialize)]
struct CodexTokenData {
    access_token: String,
    account_id: Option<String>,
}

#[derive(Deserialize)]
struct CodexUsageResponse {
    additional_rate_limits: Option<serde_json::Value>,
    rate_limit: Option<Option<Box<CodexRateLimitDetails>>>,
}

#[derive(Deserialize)]
struct CodexRateLimitDetails {
    primary_window: Option<Option<Box<CodexRateLimitWindow>>>,
    secondary_window: Option<Option<Box<CodexRateLimitWindow>>>,
}

#[derive(Deserialize)]
struct CodexRateLimitWindow {
    used_percent: f64,
    reset_at: Option<i64>,
    limit_window_seconds: Option<u64>,
}

const CODEX_SESSION_WINDOW_MAX_SECONDS: u64 = 24 * 60 * 60;

pub fn poll_provider(id: usize) -> Result<UsageData, PollError> {
    match id {
        0 => poll_claude_code(),
        1 => poll_codex(),
        2 => crate::anti_local::read()
            .or_else(|| crate::desktop::read(2))
            .ok_or(PollError::RequestFailed),
        _ => Err(PollError::RequestFailed),
    }
}

pub(crate) fn claude_expiry() -> Option<i64> {
    read_windows_credentials()?.expires_at
}

fn poll_claude_code() -> Result<UsageData, PollError> {
    // A weekly-only desktop sidebar must not short-circuit the account usage request.
    let Some(creds) = read_windows_credentials() else {
        return crate::desktop::read(0).ok_or(PollError::RequestFailed);
    };
    if is_token_expired(creds.expires_at) {
        return Err(PollError::TokenExpired);
    }
    try_usage_endpoint(&creds.access_token)?.ok_or(PollError::RequestFailed)
}

fn poll_codex() -> Result<UsageData, PollError> {
    let creds = match read_codex_credentials() {
        Some(creds) => creds,
        None => {
            diagnose::log("Codex usage poll failed: no Codex credentials found");
            return Err(PollError::NoCredentials);
        }
    };

    fetch_codex_usage(&creds.access_token, creds.account_id.as_deref())
}

fn build_agent() -> Result<ureq::Agent, PollError> {
    let tls = native_tls::TlsConnector::new().map_err(|_| PollError::RequestFailed)?;
    Ok(ureq::AgentBuilder::new()
        .redirects(0)
        .timeout(Duration::from_secs(30))
        .tls_connector(std::sync::Arc::new(tls))
        .build())
}

fn classify_http_status(status: u16) -> PollError {
    match status {
        401 | 403 => PollError::AuthRequired,
        429 => PollError::RateLimited(None),
        500..=599 => PollError::ServerError,
        _ => PollError::RequestFailed,
    }
}

fn classify_ureq_error(error: &ureq::Error) -> PollError {
    match error {
        ureq::Error::Status(429, response) => PollError::RateLimited(
            response
                .header("Retry-After")
                .and_then(|value| crate::retry_after::delay_ms(value, SystemTime::now())),
        ),
        ureq::Error::Status(status, _) => classify_http_status(*status),
        ureq::Error::Transport(_) => PollError::NetworkUnavailable,
    }
}

pub fn credential_watch_snapshot(mode: CredentialWatchMode) -> CredentialWatchSnapshot {
    if mode == CredentialWatchMode::Codex {
        return codex_auth_path()
            .map(|p| vec![windows_credential_watch_signature(&p)])
            .unwrap_or_default();
    }
    let sources = match mode {
        CredentialWatchMode::ActiveSource => read_windows_credentials()
            .map(|creds| vec![creds.source])
            .unwrap_or_else(all_known_credential_sources),
        CredentialWatchMode::AllSources => all_known_credential_sources(),
        CredentialWatchMode::Codex => unreachable!(),
    };

    let mut snapshot: CredentialWatchSnapshot = sources
        .into_iter()
        .filter_map(|source| credential_watch_signature(&source))
        .collect();
    if windows_credential_source().is_none_or(|CredentialSource::Windows(p)| !p.is_file()) {
        if let Some(p) = crate::desktop::history_file() {
            snapshot.push(windows_credential_watch_signature(&p));
        }
    }
    snapshot.sort();
    snapshot.dedup();
    snapshot
}

fn all_known_credential_sources() -> Vec<CredentialSource> {
    let mut sources = Vec::new();
    if let Some(source) = windows_credential_source() {
        sources.push(source);
    }
    sources
}

fn windows_credential_source() -> Option<CredentialSource> {
    Some(CredentialSource::Windows(windows_credentials_path_from(
        std::env::var_os("CLAUDE_CONFIG_DIR").map(PathBuf::from),
        dirs::home_dir(),
    )?))
}

fn windows_credentials_path_from(
    config_dir: Option<PathBuf>,
    home: Option<PathBuf>,
) -> Option<PathBuf> {
    let config_dir = config_dir.filter(|path| !path.as_os_str().is_empty());
    let directory = config_dir.or_else(|| home.map(|path| path.join(".claude")))?;
    Some(directory.join(".credentials.json"))
}

fn credential_watch_signature(source: &CredentialSource) -> Option<String> {
    match source {
        CredentialSource::Windows(path) => Some(windows_credential_watch_signature(path)),
    }
}

fn windows_credential_watch_signature(path: &PathBuf) -> String {
    let key = format!("win:{}", path.display());
    match std::fs::metadata(path) {
        Ok(metadata) => {
            let modified = metadata
                .modified()
                .ok()
                .and_then(|value| value.duration_since(UNIX_EPOCH).ok())
                .map(|value| value.as_nanos())
                .unwrap_or(0);
            format!("{key}|present|{}|{modified}", metadata.len())
        }
        Err(_) => format!("{key}|missing"),
    }
}

fn try_usage_endpoint(token: &str) -> Result<Option<UsageData>, PollError> {
    let agent = build_agent()?;

    let resp = match agent
        .get(USAGE_URL)
        .set("Authorization", &format!("Bearer {token}"))
        .set("anthropic-beta", "oauth-2025-04-20")
        .call()
    {
        Ok(resp) => resp,
        Err(ureq::Error::Status(code, _)) if code == 401 || code == 403 => {
            diagnose::log(format!(
                "usage endpoint returned auth error status {code}; re-login required"
            ));
            return Err(PollError::AuthRequired);
        }
        Err(error) => return Err(classify_ureq_error(&error)),
    };

    let response: UsageResponse = match resp.into_json() {
        Ok(response) => response,
        Err(_) => return Ok(None),
    };
    Ok(claude_usage_from_response(response))
}

fn claude_usage_from_response(response: UsageResponse) -> Option<UsageData> {
    let mut data = UsageData::default();
    let limits = response.extra.get("limits").and_then(|v| v.as_array());
    for (is_session, legacy, dest) in [
        (true, response.five_hour, &mut data.session),
        (false, response.seven_day, &mut data.weekly),
    ] {
        let group = if is_session { "session" } else { "weekly" };
        let bucket = limits
            .into_iter()
            .flatten()
            .find_map(|item| {
                let kind = item["kind"].as_str()?;
                if item["group"].as_str().is_some_and(|g| g != group)
                    || item["scope"]["model"].is_object()
                {
                    return None;
                }
                if !(if is_session {
                    kind == "session"
                } else {
                    matches!(kind, "weekly_all" | "all_models" | "weekly_models")
                }) {
                    return None;
                }
                let utilization = item["percent"]
                    .as_f64()
                    .filter(|v| (0.0..=100.0).contains(v))?;
                let resets_at = item["resets_at"]
                    .as_str()
                    .or_else(|| item["resetsAt"].as_str())
                    .map(str::to_owned);
                Some(UsageBucket {
                    utilization,
                    resets_at,
                })
            })
            .or_else(|| {
                serde_json::from_value::<UsageBucket>(legacy?)
                    .ok()
                    .filter(|b| (0.0..=100.0).contains(&b.utilization))
            });
        if let Some(b) = bucket {
            dest.percentage = Some(b.utilization);
            dest.resets_at = parse_iso8601(b.resets_at.as_deref());
        }
    }
    data.session.percentage.or(data.weekly.percentage)?;
    for (key, entry) in response.extra {
        let Some(model) = key.strip_prefix("seven_day_") else {
            continue;
        };
        if let Ok(bucket) = serde_json::from_value::<UsageBucket>(entry) {
            if (0.0..=100.0).contains(&bucket.utilization) {
                data.additional.push((
                    format!("{} · 7d", model.replace('_', " ")),
                    UsageSection {
                        percentage: Some(bucket.utilization),
                        resets_at: parse_iso8601(bucket.resets_at.as_deref()),
                    },
                ));
            }
        }
    }
    Some(data)
}

fn fetch_codex_usage(token: &str, account_id: Option<&str>) -> Result<UsageData, PollError> {
    let agent = build_agent()?;
    let mut request = agent
        .get(CODEX_USAGE_URL)
        .set("Authorization", &format!("Bearer {token}"))
        .set("User-Agent", "codex-cli");

    if let Some(account_id) = account_id.filter(|value| !value.is_empty()) {
        request = request.set("ChatGPT-Account-Id", account_id);
    }

    let resp = match request.call() {
        Ok(resp) => resp,
        Err(error) => {
            let classified = classify_ureq_error(&error);
            diagnose::log_error("Codex usage endpoint request failed", error);
            return Err(classified);
        }
    };

    let response: CodexUsageResponse = match resp.into_json() {
        Ok(response) => response,
        Err(error) => {
            diagnose::log_error("unable to parse Codex usage response", error);
            return Err(PollError::RequestFailed);
        }
    };

    codex_usage_from_response(response).ok_or(PollError::RequestFailed)
}

fn codex_usage_from_response(response: CodexUsageResponse) -> Option<UsageData> {
    let details = *response.rate_limit.flatten()?;
    let mut data = UsageData::default();
    let mut has_session = false;
    let mut has_weekly = false;

    let primary = details.primary_window.flatten();
    let secondary = details.secondary_window.flatten();

    for window in [primary.as_deref(), secondary.as_deref()]
        .into_iter()
        .flatten()
    {
        match codex_window_kind(window) {
            Some(UsageWindowKind::Session) if !has_session => {
                data.session = codex_section_from_window(window);
                has_session = true;
            }
            Some(UsageWindowKind::Weekly) if !has_weekly => {
                data.weekly = codex_section_from_window(window);
                has_weekly = true;
            }
            _ => {}
        }
    }

    // Older responses did not include a window duration. Preserve their
    // positional meaning while avoiding overwriting a duration-classified
    // window from the newer response shape.
    if let Some(window) = primary
        .as_deref()
        .filter(|window| window.limit_window_seconds.is_none() && !has_session)
    {
        data.session = codex_section_from_window(window);
    }
    if let Some(window) = secondary
        .as_deref()
        .filter(|window| window.limit_window_seconds.is_none() && !has_weekly)
    {
        data.weekly = codex_section_from_window(window);
    }

    if data.session.percentage.is_none() && data.weekly.percentage.is_none() {
        return None;
    }
    if let Some(serde_json::Value::Array(extra)) = response.additional_rate_limits {
        for entry in extra {
            let name = entry
                .get("limit_name")
                .or_else(|| entry.get("metered_feature"))
                .and_then(|v| v.as_str())
                .unwrap_or("Codex");
            for key in ["primary_window", "secondary_window"] {
                let Some(raw) = entry.get("rate_limit").and_then(|v| v.get(key)) else {
                    continue;
                };
                let Ok(window) = serde_json::from_value::<CodexRateLimitWindow>(raw.clone()) else {
                    continue;
                };
                if !(0.0..=100.0).contains(&window.used_percent) {
                    continue;
                }
                let label = match window.limit_window_seconds {
                    Some(n) if n > 0 && n % 86400 == 0 => format!(" · {}d", n / 86400),
                    Some(n) if n > 0 && n % 3600 == 0 => format!(" · {}h", n / 3600),
                    Some(n) if n > 0 => format!(" · {}m", n / 60),
                    _ => String::new(),
                };
                data.additional
                    .push((format!("{name}{label}"), codex_section_from_window(&window)));
            }
        }
    }
    Some(data)
}

fn codex_window_kind(window: &CodexRateLimitWindow) -> Option<UsageWindowKind> {
    window.limit_window_seconds.map(|seconds| {
        if seconds <= CODEX_SESSION_WINDOW_MAX_SECONDS {
            UsageWindowKind::Session
        } else {
            UsageWindowKind::Weekly
        }
    })
}

fn codex_section_from_window(window: &CodexRateLimitWindow) -> UsageSection {
    UsageSection {
        percentage: Some(window.used_percent),
        resets_at: unix_to_system_time(window.reset_at),
    }
}

fn unix_to_system_time(unix_secs: Option<i64>) -> Option<SystemTime> {
    let secs = unix_secs?;
    if secs < 0 {
        return None;
    }
    Some(UNIX_EPOCH + Duration::from_secs(secs as u64))
}

struct Credentials {
    access_token: String,
    expires_at: Option<i64>,
    source: CredentialSource,
}

#[derive(Clone, Debug)]
enum CredentialSource {
    Windows(PathBuf),
}

fn read_windows_credentials() -> Option<Credentials> {
    let CredentialSource::Windows(cred_path) = windows_credential_source()?;
    let content = match std::fs::read_to_string(&cred_path) {
        Ok(content) => content,
        Err(error) => {
            if diagnose::is_enabled() {
                diagnose::log_error(
                    &format!(
                        "unable to read Windows credentials at {}",
                        cred_path.display()
                    ),
                    error,
                );
            }
            return None;
        }
    };
    parse_credentials(&content, CredentialSource::Windows(cred_path))
}

fn codex_auth_path() -> Option<PathBuf> {
    if let Some(codex_home) = std::env::var_os("CODEX_HOME").map(PathBuf::from) {
        return Some(codex_home.join("auth.json"));
    }

    Some(dirs::home_dir()?.join(".codex").join("auth.json"))
}

fn read_codex_credentials() -> Option<CodexTokenData> {
    let auth_path = codex_auth_path()?;
    let content = match std::fs::read_to_string(&auth_path) {
        Ok(content) => content,
        Err(error) => {
            diagnose::log_error(
                &format!(
                    "unable to read Codex credentials at {}",
                    auth_path.display()
                ),
                error,
            );
            return None;
        }
    };

    let auth: CodexAuthFile = serde_json::from_str(&content).ok()?;
    auth.tokens.filter(|tokens| !tokens.access_token.is_empty())
}

fn parse_credentials(content: &str, source: CredentialSource) -> Option<Credentials> {
    let json: serde_json::Value = serde_json::from_str(content).ok()?;

    let oauth = json.get("claudeAiOauth")?;
    let access_token = oauth
        .get("accessToken")
        .and_then(|v| v.as_str())?
        .to_string();
    let expires_at = oauth.get("expiresAt").and_then(|v| v.as_i64());

    Some(Credentials {
        access_token,
        expires_at,
        source,
    })
}

fn is_token_expired(expires_at: Option<i64>) -> bool {
    let Some(exp) = expires_at else { return false };
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64;
    now >= exp
}

/// Parse an ISO 8601 timestamp string into a SystemTime.
pub(crate) fn parse_iso8601(s: Option<&str>) -> Option<SystemTime> {
    let s = s?;
    let (local, offset) = if let Some(utc) = s.strip_suffix('Z') {
        (utc, 0i64)
    } else if let Some(i) = s.get(11..)?.find(['+', '-']).map(|i| i + 11) {
        let (h, m) = s.get(i + 1..)?.split_once(':')?;
        let hours: i64 = h.parse().ok()?;
        let minutes: i64 = m.parse().ok()?;
        if !(0..24).contains(&hours) || !(0..60).contains(&minutes) {
            return None;
        }
        (
            &s[..i],
            (hours * 3600 + minutes * 60) * if s.as_bytes()[i] == b'-' { -1 } else { 1 },
        )
    } else {
        (s, 0)
    };
    let secs = parse_datetime_to_unix(local, "")
        .ok()?
        .checked_add_signed(-offset)?;
    UNIX_EPOCH.checked_add(Duration::from_secs(secs))
}

/// Minimal datetime parser — avoids pulling in chrono/time crates.
fn parse_datetime_to_unix(s: &str, _fmt: &str) -> Result<u64, ()> {
    // Extract date and time parts from "YYYY-MM-DDTHH:MM:SS[.frac]"
    let (date_str, time_str) = s.split_once('T').ok_or(())?;
    let date_parts: Vec<&str> = date_str.split('-').collect();
    if date_parts.len() != 3 {
        return Err(());
    }

    let year: u64 = date_parts[0].parse().map_err(|_| ())?;
    let month: u64 = date_parts[1].parse().map_err(|_| ())?;
    let day: u64 = date_parts[2].parse().map_err(|_| ())?;

    // Strip fractional seconds
    let time_base = time_str.split('.').next().unwrap_or(time_str);
    let time_parts: Vec<&str> = time_base.split(':').collect();
    if time_parts.len() != 3 {
        return Err(());
    }

    let hour: u64 = time_parts[0].parse().map_err(|_| ())?;
    let min: u64 = time_parts[1].parse().map_err(|_| ())?;
    let sec: u64 = time_parts[2].parse().map_err(|_| ())?;

    if !(1970..=9999).contains(&year)
        || !(1..=12).contains(&month)
        || day == 0
        || hour >= 24
        || min >= 60
        || sec >= 60
    {
        return Err(());
    }
    // Days from year (using a simplified calculation for dates after 1970)
    let mut days: u64 = 0;
    for y in 1970..year {
        days += if is_leap(y) { 366 } else { 365 };
    }

    let month_days = [0, 31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    if day > month_days[month as usize] + u64::from(month == 2 && is_leap(year)) {
        return Err(());
    }
    for m in 1..month {
        days += month_days[m as usize];
        if m == 2 && is_leap(year) {
            days += 1;
        }
    }
    days += day - 1;

    Ok(days * 86400 + hour * 3600 + min * 60 + sec)
}

fn is_leap(y: u64) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

/// Codex leaves absent windows as default sections. Its reported windows
/// include a reset timestamp, including windows with zero usage.
pub fn quota_percent(used: f64, show_used: bool) -> f64 {
    if show_used {
        used.clamp(0.0, 100.0)
    } else {
        remaining_percentage(used)
    }
}

/// Format a usage section for the compact taskbar display.
pub fn format_line(
    section: &UsageSection,
    strings: Strings,
    compact_display: bool,
    show_used: bool,
    window: UsageWindowKind,
) -> String {
    let Some(used) = section.percentage.filter(|v| v.is_finite()) else {
        return "--".into();
    };
    let value = quota_percent(used, show_used);
    if compact_display {
        let reset = section.resets_at.and_then(native_interop::system_time_to_local);
        return format_compact_values(value, reset, window);
    }

    let pct = format!("{}%", display_percent(value));
    let cd = format_countdown(section.resets_at, strings);
    if cd.is_empty() {
        pct
    } else {
        format!("{pct} \u{00b7} {cd}")
    }
}

pub fn display_percent(value: f64) -> u8 {
    if value <= 0.0 {
        0
    } else if value >= 100.0 {
        100
    } else {
        value.floor().max(1.0) as u8
    }
}

fn format_compact_values(
    value: f64,
    reset: Option<windows::Win32::Foundation::SYSTEMTIME>,
    window: UsageWindowKind,
) -> String {
    let value = display_percent(value);
    let Some(reset) = reset else {
        return format!("{value}%");
    };
    match window {
        UsageWindowKind::Session => {
            format!("{value}%  {:02}:{:02}", reset.wHour, reset.wMinute)
        }
        UsageWindowKind::Weekly => {
            format!("{value}%  {:02}/{:02}", reset.wMonth, reset.wDay)
        }
    }
}

pub fn remaining_percentage(used_percentage: f64) -> f64 {
    (100.0 - used_percentage).clamp(0.0, 100.0)
}

fn format_countdown(resets_at: Option<SystemTime>, strings: Strings) -> String {
    let reset = match resets_at {
        Some(t) => t,
        None => return String::new(),
    };

    let remaining = match reset.duration_since(SystemTime::now()) {
        Ok(d) => d,
        Err(_) => return strings.now.to_string(),
    };

    format_countdown_from_secs(remaining.as_secs(), strings)
}

/// Calculate how long until the display text would change
pub fn time_until_display_change(resets_at: Option<SystemTime>) -> Option<Duration> {
    let reset = resets_at?;
    let remaining = reset.duration_since(SystemTime::now()).ok()?;
    Some(time_until_display_change_from_secs(remaining.as_secs()))
}

fn format_countdown_from_secs(total_secs: u64, strings: Strings) -> String {
    let total_mins = total_secs / 60;
    let total_hours = total_secs / 3600;
    let total_days = total_secs / 86400;

    if total_days >= 1 {
        format!("{total_days}{}", strings.day_suffix)
    } else if total_hours >= 1 {
        format!("{total_hours}{}", strings.hour_suffix)
    } else if total_mins >= 1 {
        format!("{total_mins}{}", strings.minute_suffix)
    } else {
        format!("{total_secs}{}", strings.second_suffix)
    }
}

fn time_until_display_change_from_secs(total_secs: u64) -> Duration {
    let total_mins = total_secs / 60;
    let total_hours = total_secs / 3600;
    let total_days = total_secs / 86400;

    let current_bucket_start = if total_days >= 1 {
        total_days * 86400
    } else if total_hours >= 1 {
        total_hours * 3600
    } else if total_mins >= 1 {
        total_mins * 60
    } else {
        total_secs
    };

    Duration::from_secs(total_secs.saturating_sub(current_bucket_start) + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn credential_signature_detects_same_length_rewrites_within_one_second() {
        let path = std::env::temp_dir().join(format!(
            "quota-credential-signature-{}.json",
            std::process::id()
        ));
        let mut file = std::fs::File::create(&path).unwrap();
        use std::io::Write;
        file.write_all(b"fixture").unwrap();
        let time = UNIX_EPOCH + Duration::from_secs(1700000000);
        file.set_modified(time + Duration::from_millis(100))
            .unwrap();
        let before = windows_credential_watch_signature(&path);
        file.set_modified(time + Duration::from_millis(200))
            .unwrap();
        let after = windows_credential_watch_signature(&path);
        assert_ne!(before, after);
        drop(file);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn claude_credentials_path_honors_custom_config_directory() {
        assert_eq!(
            windows_credentials_path_from(
                Some(PathBuf::from(r"D:\claude-config")),
                Some(PathBuf::from(r"C:\Users\Ray")),
            ),
            Some(PathBuf::from(r"D:\claude-config\.credentials.json"))
        );
        assert_eq!(
            windows_credentials_path_from(None, Some(PathBuf::from(r"C:\Users\Ray"))),
            Some(PathBuf::from(r"C:\Users\Ray\.claude\.credentials.json"))
        );
    }

    #[test]
    fn extra_windows_are_separate_and_missing_reset_is_valid() {
        let codex=codex_usage_from_response(serde_json::from_str(r#"{"rate_limit":{"primary_window":{"used_percent":27}},"additional_rate_limits":[{"limit_name":"Spark","rate_limit":{"secondary_window":{"used_percent":14,"limit_window_seconds":604800}}}]}"#).unwrap()).unwrap();
        assert_eq!(codex.session.percentage, Some(27.0));
        assert_eq!(codex.weekly.percentage, None);
        assert_eq!(codex.additional[0].0, "Spark · 7d");
        assert_eq!(codex.additional[0].1.percentage, Some(14.0));
        let claude=claude_usage_from_response(serde_json::from_str(r#"{"seven_day":{"utilization":60},"seven_day_opus":{"utilization":40},"seven_day_sonnet":null}"#).unwrap()).unwrap();
        assert_eq!(claude.additional.len(), 1);
        assert_eq!(claude.additional[0].1.percentage, Some(40.0));
    }

    #[test]
    fn claude_account_usage_prefers_measured_plan_limits() {
        let source = serde_json::json!({"five_hour":{"utilization":100},"seven_day":{"utilization":71},"limits":[{"kind":"session","group":"weekly","percent":88},{"kind":"session","percent":6,"resets_at":"2026-12-18T08:20:00Z"},{"kind":"weekly_all","group":"weekly","percent":68}]});
        let u = claude_usage_from_response(serde_json::from_value(source).unwrap()).unwrap();
        assert_eq!(u.session.percentage, Some(6.));
        assert!(u.session.resets_at.is_some());
        assert_eq!(u.weekly.percentage, Some(68.));
        let source = serde_json::json!({"limits":[{"kind":"session","percent":0},{"kind":"weekly_all","percent":101}]});
        let u = claude_usage_from_response(serde_json::from_value(source).unwrap()).unwrap();
        assert_eq!(u.session.percentage, Some(0.));
        assert_eq!(u.weekly.percentage, None);
    }
    #[test]
    fn missing_claude_window_is_not_full() {
        let data = claude_usage_from_response(
            serde_json::from_str(r#"{"five_hour":null,"seven_day":{"utilization":0}}"#).unwrap(),
        )
        .unwrap();
        let strings = crate::localization::LanguageId::SimplifiedChinese.strings();
        assert_eq!(
            format_line(&data.session, strings, true, false, UsageWindowKind::Session),
            "--"
        );
        assert_eq!(
            format_line(&data.weekly, strings, true, false, UsageWindowKind::Weekly),
            "100%"
        );
        assert!(claude_usage_from_response(serde_json::from_str("{}").unwrap()).is_none());
    }

    #[test]
    fn claude_reset_respects_timezone() {
        let utc = parse_iso8601(Some("2026-12-18T08:20:00Z"));
        assert!(utc.is_some());
        assert_eq!(parse_iso8601(Some("2026-12-18T17:20:00.125+09:00")), utc);
        assert_eq!(parse_iso8601(Some("2026-12-18T03:20:00-05:00")), utc);
        assert_eq!(parse_iso8601(Some("2026-13-18T01:20:00Z")), None);
    }
    #[test]
    fn percentage_endpoints_are_exact() {
        assert_eq!(
            [0.0, 0.4, 99.6, 100.0].map(display_percent),
            [0, 1, 99, 100]
        );
    }

    #[test]
    fn remaining_percentage_is_clamped() {
        assert_eq!(remaining_percentage(30.0), 70.0);
        assert_eq!(remaining_percentage(-5.0), 100.0);
        assert_eq!(remaining_percentage(120.0), 0.0);
    }

    #[test]
    fn codex_weekly_only_window_is_not_misreported_as_session_usage() {
        let response: CodexUsageResponse = serde_json::from_str(
            r#"{
                "rate_limit": {
                    "primary_window": {
                        "used_percent": 21,
                        "limit_window_seconds": 604800,
                        "reset_at": 1784500338
                    },
                    "secondary_window": null
                }
            }"#,
        )
        .expect("weekly-only response should deserialize");

        let usage = codex_usage_from_response(response).expect("rate limit should be available");

        assert_eq!(usage.session.percentage, None);
        assert!(usage.session.resets_at.is_none());
        assert_eq!(usage.weekly.percentage, Some(21.0));
        assert!(usage.weekly.resets_at.is_some());
        for language in [
            crate::localization::LanguageId::SimplifiedChinese,
            crate::localization::LanguageId::English,
        ] {
            assert_eq!(
                format_line(
                    &usage.session,
                    language.strings(),
                    language == crate::localization::LanguageId::SimplifiedChinese,
                    false,
                    UsageWindowKind::Session,
                ),
                "--"
            );
        }
    }

    #[test]
    fn codex_legacy_windows_keep_positional_mapping_without_durations() {
        let response: CodexUsageResponse = serde_json::from_str(
            r#"{
                "rate_limit": {
                    "primary_window": {
                        "used_percent": 18,
                        "reset_at": 1784500338
                    },
                    "secondary_window": {
                        "used_percent": 33,
                        "reset_at": 1785000000
                    }
                }
            }"#,
        )
        .expect("legacy response should deserialize");

        let usage = codex_usage_from_response(response).expect("rate limit should be available");

        assert_eq!(usage.session.percentage, Some(18.0));
        assert_eq!(usage.weekly.percentage, Some(33.0));
    }

    #[test]
    fn codex_session_only_zero_usage_keeps_real_quota_visible() {
        let response: CodexUsageResponse = serde_json::from_str(
            r#"{
                "rate_limit": {
                    "primary_window": {
                        "used_percent": 0,
                        "limit_window_seconds": 18000,
                        "reset_at": 1784500338
                    },
                    "secondary_window": null
                }
            }"#,
        )
        .unwrap();
        let usage = codex_usage_from_response(response).unwrap();
        let strings = crate::localization::LanguageId::SimplifiedChinese.strings();
        assert!(
            format_line(&usage.session, strings, true, false, UsageWindowKind::Session)
                .starts_with("100%")
        );
        assert_eq!(
            format_line(&usage.weekly, strings, true, false, UsageWindowKind::Weekly),
            "--"
        );
    }

    #[test]
    fn rate_limit_response_preserves_valid_retry_hints() {
        for (header, expected) in [("120", Some(120_000)), ("invalid", None), ("0", None)] {
            let response: ureq::Response =
                format!("HTTP/1.1 429 Too Many Requests\r\nRetry-After: {header}\r\n\r\n")
                    .parse()
                    .unwrap();
            assert_eq!(
                classify_ureq_error(&ureq::Error::Status(429, response)),
                PollError::RateLimited(expected)
            );
        }
    }

    #[test]
    fn classifies_http_failures_for_user_visible_recovery() {
        assert_eq!(classify_http_status(401), PollError::AuthRequired);
        assert_eq!(classify_http_status(403), PollError::AuthRequired);
        assert_eq!(classify_http_status(429), PollError::RateLimited(None));
        assert_eq!(classify_http_status(500), PollError::ServerError);
        assert_eq!(classify_http_status(503), PollError::ServerError);
        assert_eq!(classify_http_status(404), PollError::RequestFailed);
        assert_eq!(
            PollError::NetworkUnavailable.category(),
            "network_unavailable"
        );
    }

    #[test]
    fn quota_direction_applies_to_text_and_bars_without_changing_source() {
        let strings = crate::localization::LanguageId::SimplifiedChinese.strings();
        for (used, left, spent) in [(0., "100%", "0%"), (30., "70%", "30%"),
                                    (99.6, "1%", "99%"), (100., "0%", "100%")] {
            let section = UsageSection { percentage: Some(used), resets_at: None };
            for (mode, expected) in [(false, left), (true, spent)] {
                assert_eq!(format_line(&section, strings, true, mode, UsageWindowKind::Weekly), expected);
                assert_eq!(quota_percent(used, mode), if mode { used } else { 100. - used });
            }
        }
        let missing = UsageSection { percentage: None, resets_at: None };
        assert_eq!(format_line(&missing, strings, true, true, UsageWindowKind::Session), "--");
    }

    #[test]
    fn compact_languages_keep_remaining_percentages() {
        use crate::localization::LanguageId;
        let section = UsageSection {
            percentage: Some(30.0),
            resets_at: None,
        };
        for language in [
            LanguageId::SimplifiedChinese,
            LanguageId::Japanese,
            LanguageId::English,
        ] {
            assert_eq!(
                format_line(
                    &section,
                    language.strings(),
                    language.compact_quota(),
                    false,
                    UsageWindowKind::Session
                ),
                "70%"
            );
        }
    }

    #[test]
    fn simplified_chinese_line_labels_remaining_usage() {
        let strings = crate::localization::LanguageId::SimplifiedChinese.strings();
        assert_eq!(strings.session_window, "5h");
        assert_eq!(strings.weekly_window, "7d");
        let section = UsageSection {
            percentage: Some(30.0),
            resets_at: None,
        };
        assert_eq!(
            format_line(&section, strings, true, false, UsageWindowKind::Session),
            "70%"
        );
        let session_reset = windows::Win32::Foundation::SYSTEMTIME {
            wHour: 18,
            wMinute: 30,
            ..Default::default()
        };
        assert_eq!(
            format_compact_values(82.0, Some(session_reset), UsageWindowKind::Session,),
            "82%  18:30"
        );
        let weekly_reset = windows::Win32::Foundation::SYSTEMTIME {
            wMonth: 7,
            wDay: 17,
            ..Default::default()
        };
        assert_eq!(
            format_compact_values(97.0, Some(weekly_reset), UsageWindowKind::Weekly,),
            "97%  07/17"
        );
    }
}
