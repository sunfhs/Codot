use windows::{
    core::PWSTR,
    Win32::{
        Foundation::*,
        System::{Com::*, Threading::*},
        UI::{Accessibility::*, WindowsAndMessaging::*},
    },
};
unsafe extern "system" fn collect(h: HWND, ctx: LPARAM) -> BOOL {
    let (id, list) = &mut *(ctx.0 as *mut (usize, Vec<HWND>));
    if !IsWindowVisible(h).as_bool() {
        return BOOL(1);
    }
    let mut pid = 0;
    GetWindowThreadProcessId(h, Some(&mut pid));
    if let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
        let mut buf = [0; 1024];
        let mut len = 1024;
        let ok =
            QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len);
        let _ = CloseHandle(p);
        if ok.is_ok()
            && String::from_utf16_lossy(&buf[..len as usize])
                .to_lowercase()
                .ends_with(if *id == 0 {
                    "\\claude.exe"
                } else if *id == 3 {
                    "\\muse.root.exe"
                } else {
                    "\\antigravity.exe"
                })
        {
            let mut title = [0; 512];
            let n = GetWindowTextW(h, &mut title);
            let t = String::from_utf16_lossy(&title[..n as usize]);
            if (*id == 3 && t == "Muse") || (*id != 3 && n > 0) {
                list.push(h)
            }
        }
    }
    BOOL(1)
}
fn windows_for(id: usize) -> Vec<HWND> {
    let mut ctx = (id, Vec::<HWND>::new());
    unsafe {
        let _ = EnumWindows(Some(collect), LPARAM(&mut ctx as *mut _ as isize));
    }
    ctx.1
}
struct ComGuard;
impl Drop for ComGuard {
    fn drop(&mut self) {
        unsafe { CoUninitialize() }
    }
}
unsafe fn labels(h: HWND) -> windows::core::Result<Vec<String>> {
    let client: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)?;
    let root = client.ElementFromHandle(h)?;
    let cache = client.CreateCacheRequest()?;
    cache.AddProperty(UIA_NamePropertyId)?;
    cache.AddProperty(UIA_ControlTypePropertyId)?;
    cache.AddProperty(UIA_IsPasswordPropertyId)?;
    let all = root.FindAllBuildCache(
        TreeScope_Descendants,
        &client.CreateTrueCondition()?,
        &cache,
    )?;
    let mut out = vec![];
    for i in 0..all.Length()?.min(2500) {
        let Ok(el) = all.GetElement(i) else { continue };
        let Ok(kind) = el.CachedControlType() else {
            continue;
        };
        if ![
            UIA_TextControlTypeId,
            UIA_ButtonControlTypeId,
            UIA_ProgressBarControlTypeId,
            UIA_GroupControlTypeId,
            UIA_CustomControlTypeId,
        ]
        .contains(&kind)
            || el.CachedIsPassword().unwrap_or(BOOL(1)).as_bool()
        {
            continue;
        }
        let Ok(n) = el.CachedName() else { continue };
        let n = n.to_string();
        if kind == UIA_ProgressBarControlTypeId
            && matches!(
                n.as_str(),
                "5 小时限额" | "每周 · 所有模型" | "Current session" | "All models"
            )
        {
            if let Ok(p) =
                el.GetCurrentPatternAs::<IUIAutomationRangeValuePattern>(UIA_RangeValuePatternId)
            {
                if let Ok(v) = p.CurrentValue() {
                    out.push(format!("{}={}", n, v));
                }
            }
        }
        if n.len() < 180
            && [
                "用量：每周",
                "用量：5",
                " 重置",
                "天后刷新",
                "剩余每周",
                "Weekly limit resets",
                "% used",
                "% 已使用",
                "每周上限",
                "每周限额",
                "剩余每 5",
                "每周限制",
                "Weekly limit",
                "使用状況",
                "使用情况",
                "トークン",
                "使用済",
                "リセット",
                "后刷新",
                "Gemini 模型",
                "Gemini models",
                "weekly limit",
                "weekly quota",
                "weekly usage",
                "tokens left",
                "used this week",
            ]
            .iter()
            .any(|s| n.contains(s))
            || n.trim_end_matches('%').parse::<u8>().is_ok() && n.ends_with('%')
        {
            let done = n.contains("残り")
                && n.contains("トークン")
                && out.iter().any(|s| s.contains("1週間の上限"));
            out.push(n);
            if done {
                break;
            }
        }
    }
    Ok(out)
}

use crate::models::UsageData;
use std::{
    path::PathBuf,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
fn valid(v: f64) -> Option<f64> {
    (0.0..=100.).contains(&v).then_some(v)
}
fn pct(s: &str) -> Option<f64> {
    valid(s.trim().parse().ok()?)
}
pub fn history_file() -> Option<PathBuf> {
    let mut paths = std::fs::read_dir(dirs::data_local_dir()?.join("Claude-Data"))
        .ok()?
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with("claude_"))
        .map(|e| e.path().join("plan-usage-history.json"))
        .filter(|p| p.is_file());
    let p = paths.next()?;
    paths.next().is_none().then_some(p)
}
fn history(now: SystemTime) -> Option<UsageData> {
    let path = history_file()?;
    if path.metadata().ok()?.len() > 8 * 1024 * 1024 {
        return None;
    }
    let v: serde_json::Value = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
    let sample = v["samples"].as_array()?.last()?;
    let at = UNIX_EPOCH.checked_add(Duration::from_millis(sample["t"].as_u64()?))?;
    let age = now.duration_since(at).ok()?.as_secs();
    if age >= 86400 {
        return None;
    }
    let mut data = UsageData {
        observed_at: Some(at),
        ..Default::default()
    };
    if age < 18000 {
        data.session.percentage = sample["u"]["fh"].as_f64().and_then(valid)
    }
    data.weekly.percentage = sample["u"]["sd"].as_f64().and_then(valid);
    data.weekly.percentage.or(data.session.percentage)?;
    data.sampled = [
        data.session.percentage.map(|_| at),
        data.weekly.percentage.map(|_| at),
    ];
    data.cached = [true, true];
    Some(data)
}
fn reset(s: &str, now: SystemTime) -> Option<SystemTime> {
    let t = crate::native_interop::system_time_to_local(now)?;
    let stamp = s.strip_suffix(" 重置")?;
    let (h, m) = stamp.rsplit_once(':')?;
    let d = if let Some(w) = h.strip_prefix('周') {
        "日一二三四五六"
            .chars()
            .position(|c| Some(c) == w.chars().next())
            .map(|v| (v as i64 + 7 - t.wDayOfWeek as i64) % 7)?
    } else {
        0
    };
    let hour: i64 = h.get(h.len().checked_sub(2)?..)?.parse().ok()?;
    let min: i64 = m.parse().ok()?;
    if hour >= 24 || min >= 60 {
        return None;
    }
    let mut secs = d * 86400 + (hour - t.wHour as i64) * 3600 + (min - t.wMinute as i64) * 60
        - t.wSecond as i64;
    if secs <= 0 {
        secs += if stamp.starts_with('周') {
            604800
        } else {
            86400
        }
    }
    if d == 0 && !stamp.starts_with('周') && secs > 18000 {
        return None;
    }
    now.checked_sub(Duration::from_millis(t.wMilliseconds as u64))?
        .checked_add(Duration::from_secs(secs as u64))
}
fn parse(id: usize, lines: &[String], now: SystemTime) -> Option<UsageData> {
    let mut data = UsageData {
        observed_at: Some(now),
        ..Default::default()
    };
    match id {
        0 => {
            for (i, s) in lines.iter().enumerate() {
                if let Some((label, v)) = s.split_once('=') {
                    let section = match label {
                        "5 小时限额" | "Current session" => &mut data.session,
                        "每周 · 所有模型" | "All models" => &mut data.weekly,
                        _ => continue,
                    };
                    section.percentage = pct(v);
                    section.resets_at = i.checked_sub(1).and_then(|j| reset(&lines[j], now));
                } else if let Some(rest) = s.strip_prefix("用量：5 小时限额：") {
                    if let Some((v, date)) = rest.split_once("%、") {
                        data.session.percentage = pct(v);
                        data.session.resets_at = reset(date, now);
                    }
                } else if let Some(rest) = s.strip_prefix("用量：每周 · 所有模型：") {
                    if let Some((v, date)) = rest.split_once("%、") {
                        data.weekly.percentage = pct(v);
                        data.weekly.resets_at = reset(date, now)
                    }
                }
            }
            data.session.percentage.or(data.weekly.percentage)?;
            data.sampled = [
                data.session.percentage.map(|_| now),
                data.weekly.percentage.map(|_| now),
            ];
        }
        2 => {
            let group = lines
                .iter()
                .position(|s| s == "Gemini 模型" || s == "Gemini models")?;
            let after = &lines[group + 1..];
            let weekly = after
                .iter()
                .take(5)
                .position(|s| s == "剩余每周限制" || s == "Weekly limit remaining")?;
            let tail = &after[weekly + 1..];
            let remaining = tail
                .iter()
                .take(2)
                .find_map(|s| s.strip_suffix('%').and_then(pct))?;
            data.weekly.percentage = Some(100. - remaining);
            if let Some(s) = tail.first().filter(|s| s.ends_with("后刷新")) {
                let mut total = 0u64;
                for pair in s.split_whitespace().collect::<Vec<_>>().windows(2) {
                    if let Ok(n) = pair[0].parse::<u64>() {
                        let scale = if pair[1].starts_with('天') {
                            86400
                        } else if pair[1].starts_with("小时") {
                            3600
                        } else if pair[1].starts_with("分钟") {
                            60
                        } else {
                            0
                        };
                        total += n.min(10080) * scale;
                    }
                }
                if (1..=604800).contains(&total) {
                    data.weekly.resets_at = now.checked_add(Duration::from_secs(total));
                }
            }
        }
        3 => {
            let i = lines.iter().position(|s| {
                s.contains("1週間の上限")
                    || s.contains("每周上限")
                    || s.contains("Weekly limit resets")
            })?;
            let date = &lines[i];
            if let Some((m, d)) = date.split_once('月') {
                let month: u8 = m
                    .chars()
                    .rev()
                    .take_while(|c| c.is_ascii_digit())
                    .collect::<String>()
                    .chars()
                    .rev()
                    .collect::<String>()
                    .parse()
                    .ok()?;
                let day: u8 = d.split_once('日')?.0.parse().ok()?;
                if (1..=12).contains(&month) && (1..=31).contains(&day) {
                    data.weekly_label = Some(format!("{month:02}/{day:02}"));
                }
            }
            if let Some(label) = &data.weekly_label {
                // Only accept an upcoming date in this weekly window. Hide the old
                // observation at the start of that day without inventing an hour.
                let cutoff = (1..=7).find_map(|day| {
                    let future = now.checked_add(Duration::from_secs(day * 86400))?;
                    let t = crate::native_interop::system_time_to_local(future)?;
                    if *label != format!("{:02}/{:02}", t.wMonth, t.wDay) {
                        return None;
                    }
                    future.checked_sub(Duration::from_secs(
                        t.wHour as u64 * 3600 + t.wMinute as u64 * 60 + t.wSecond as u64,
                    ))
                })?;
                data.weekly.resets_at = Some(cutoff);
            }
            let s = lines.get(i + 1)?;
            let (v, kind) = s.split_once('%')?;
            if !matches!(kind.trim(), "使用済み" | "已使用" | "used") {
                return None;
            }
            data.weekly.percentage = pct(v);
            data.weekly.percentage?;
            if let Some(extra) = lines
                .get(i + 3)
                .and_then(|s| s.split_once("残り"))
                .and_then(|(_, a)| a.split_once("トークン"))
                .map(|(v, _)| v)
            {
                if extra.len() < 20
                    && extra
                        .chars()
                        .all(|c| c.is_ascii_digit() || "億万.,".contains(c))
                {
                    let amount = extra
                        .trim_end_matches(['億', '万'])
                        .replace(',', "")
                        .parse::<f64>()
                        .ok()?;
                    let used = lines
                        .get(i + 3)
                        .and_then(|v| v.split_once('%'))
                        .and_then(|(v, _)| pct(v));
                    if amount > 0. && used != Some(100.) {
                        data.balance = Some(extra.replace('億', "亿"));
                        data.balance_used = used;
                    }
                }
            }
        }
        _ => return None,
    }
    Some(data)
}
pub fn read(id: usize) -> Option<UsageData> {
    // Keep COM startup and teardown sequential on the three worker threads.
    // This mutex never guards app state or UI rendering.
    static READ: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _serial = READ.lock().ok()?;
    let now = SystemTime::now();
    let mut live = unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok().ok()?;
        let _guard = ComGuard;
        let mut value = None;
        for h in windows_for(id) {
            // Chromium enables accessibility lazily. Retry after the renderer publishes the tree.
            for delay in [0, 750, 1500] {
                if delay > 0 {
                    std::thread::sleep(Duration::from_millis(delay));
                }
                let Ok(rows) = labels(h) else { continue };
                value = parse(id, &rows, now);
                if value.is_some() || (id == 3 && delay > 0) {
                    break;
                }
            }
            if value.is_some() {
                break;
            }
        }
        value
    };
    if id == 0 && live.as_ref().is_none_or(|v| v.sampled.contains(&None)) {
        if let Some(previous) = history(now) {
            if let Some(current) = live.as_mut() {
                current.merge_desktop(&previous, now);
            } else {
                return Some(previous);
            }
        }
    }
    live
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore]
    fn live_quota_probe() {
        for id in [0, 2, 3] {
            println!("probe: {id} {:?}", read(id));
        }
    }
    #[test]
    fn weekly_not_balance() {
        let a = [
            "1週間の上限は12月19日にリセットされます",
            "100%使用済み",
            "追加のトークン",
            "0%使用済み(残り309億トークン)",
        ]
        .map(str::to_owned);
        let d = parse(3, &a, UNIX_EPOCH + Duration::from_secs(1797519600)).unwrap();
        assert_eq!(d.weekly.percentage, Some(100.));
        assert_eq!(d.balance.as_deref(), Some("309亿"));
        assert_eq!(d.balance_used, Some(0.));
        let mut zero = a.clone();
        zero[3] = "100%使用済み(残り0億トークン)".into();
        assert!(
            parse(3, &zero, UNIX_EPOCH + Duration::from_secs(1797519600))
                .unwrap()
                .balance
                .is_none()
        );
        assert!(d.session.percentage.is_none());
        assert!(parse(3, &a[2..], SystemTime::now()).is_none());
    }
    #[test]
    fn weekly_remaining() {
        let a = ["Gemini 模型", "剩余每周限制", "6 天 10 小时后刷新", "86%"].map(str::to_owned);
        let t = SystemTime::now();
        let d = parse(2, &a, t).unwrap();
        assert_eq!(d.weekly.percentage, Some(14.));
        assert_eq!(d.weekly.resets_at, Some(t + Duration::from_secs(554400)));
        assert!(parse(2, &a[..3], t).is_none());
    }
    #[test]
    fn desktop_percent() {
        let a = ["5 小时限额=6", "每周 · 所有模型=68"].map(str::to_owned);
        let d = parse(0, &a, SystemTime::now()).unwrap();
        assert_eq!(d.session.percentage, Some(6.));
        assert_eq!(d.weekly.percentage, Some(68.));
    }
}
