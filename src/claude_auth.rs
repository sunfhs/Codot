//! Delegate expired sessions to the desktop-bundled, signed Claude Code CLI.
//! Never supply tokens, open a login flow or take CLI output as proof of renewal.
use std::{
    fs::{self, OpenOptions},
    io::Write,
    os::windows::io::AsRawHandle,
    os::windows::{ffi::OsStrExt, fs::OpenOptionsExt, process::CommandExt},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicI64, Ordering},
        Mutex,
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use windows::{
    core::PCWSTR,
    Win32::{
        Foundation::{CloseHandle, HANDLE, HWND},
        Security::{Cryptography::*, WinTrust::*},
        Storage::FileSystem::FILE_SHARE_READ,
        System::JobObjects::*,
        System::Threading::CREATE_NO_WINDOW,
    },
};

#[derive(Default)]
struct Retry {
    failed_expiry: Option<i64>,
    failures: usize,
    next: Option<Instant>,
}

impl Retry {
    fn check(
        &mut self,
        now: Instant,
        wall_ms: i64,
        expiry: impl Fn() -> Option<i64>,
        run: impl FnOnce(),
    ) -> bool {
        let Some(old) = expiry().filter(|&t| t > 0 && t <= wall_ms) else {
            *self = Self::default();
            return false;
        };
        if self.failed_expiry != Some(old) {
            *self = Self::default();
        }
        if self.next.is_some_and(|until| now < until) {
            return false;
        }
        run();
        if expiry().is_some_and(|t| t > wall_ms) {
            *self = Self::default();
            return true;
        }
        let mins = [5, 15, 60][self.failures.min(2)];
        self.failed_expiry = Some(old);
        self.failures = self.failures.saturating_add(1);
        self.next = Some(now + Duration::from_secs(mins * 60));
        false
    }
}

// Unix milliseconds, serviced by the existing five-second UI freshness timer.
// The UI never opens the credential file or waits for the CLI.
static NEXT_CHECK: AtomicI64 = AtomicI64::new(0);

pub fn credentials_changed() {
    NEXT_CHECK.store(0, Ordering::Release);
}

fn claim_due(deadline: &AtomicI64, now: i64) -> bool {
    deadline
        .fetch_update(Ordering::AcqRel, Ordering::Acquire, |due| {
            (due <= now).then_some(now.saturating_add(60_000))
        })
        .is_ok()
}

pub fn tick() {
    let Ok(now) = SystemTime::now().duration_since(UNIX_EPOCH) else {
        return;
    };
    if claim_due(&NEXT_CHECK, now.as_millis() as i64) {
        let _ = std::thread::Builder::new()
            .name("claude-expiry".into())
            .spawn(renew_if_needed);
    }
}

fn next_check(now: i64, expiry: Option<i64>, cooldown: Option<Duration>) -> i64 {
    match expiry {
        Some(t) if t > now => t,
        Some(t) if t > 0 => {
            now.saturating_add(cooldown.unwrap_or(Duration::from_secs(60)).as_millis() as i64)
        }
        _ => i64::MAX, // file watcher re-arms on login
    }
}

pub fn renew_if_needed() -> bool {
    static STATE: Mutex<Retry> = Mutex::new(Retry {
        failed_expiry: None,
        failures: 0,
        next: None,
    });
    let Ok(mut retry) = STATE.try_lock() else {
        return false;
    };
    let Ok(wall) = SystemTime::now().duration_since(UNIX_EPOCH) else {
        return false;
    };
    let before = crate::poller::claude_expiry();
    let wall_ms = wall.as_millis() as i64;
    if before.is_none_or(|t| t <= 0 || t > wall_ms) {
        *retry = Retry::default();
        NEXT_CHECK.store(next_check(wall_ms, before, None), Ordering::Release);
        return false;
    }
    let attempt = if retry.failed_expiry == before {
        retry.failures
    } else {
        0
    };
    let started = Instant::now();
    let mut runs = 0;
    let mut route = "none";
    let mut outcome = None;
    let renewed = retry.check(
        Instant::now(),
        wall.as_millis() as i64,
        crate::poller::claude_expiry,
        || {
            let cli = bundled_cli(attempt);
            let result = cli.as_ref().and_then(|(_, path)| {
                // A follow-up status check restored the expired session in
                // two live incidents. Bound the retry and stop on logout or rotation.
                let mut result = None;
                for pass in 0..2 {
                    if crate::poller::claude_expiry() != before {
                        break;
                    }
                    runs += 1;
                    result = status(path, &mut route);
                    if result != Some(true) {
                        break;
                    }
                    for _ in 0..if pass == 0 { 16 } else { 6 } {
                        if crate::poller::claude_expiry() != before {
                            return result;
                        }
                        std::thread::sleep(Duration::from_millis(500));
                    }
                }
                result
            });
            outcome = Some((cli.map(|(version, _)| version), result));
        },
    );
    let after = crate::poller::claude_expiry();
    let current_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or(wall)
        .as_millis() as i64;
    let cooldown = retry
        .next
        .map(|until| until.saturating_duration_since(Instant::now()));
    NEXT_CHECK.store(next_check(current_ms, after, cooldown), Ordering::Release);
    // Keep only the last attempt. No paths, command output or account data.
    if let (Some((version, result)), Some(dir)) = (outcome, dirs::config_dir()) {
        let report = serde_json::json!({
            "attempt_unix": wall.as_secs(), "cli_version": version,
            "command_ok": result, "expiry_advanced": renewed,
            "launcher": route, "status_runs": runs, "attempt_number": attempt + 1, "elapsed_ms": started.elapsed().as_millis(),
            "codot_version": env!("CARGO_PKG_VERSION"),
            "before_expiry_ms": before, "after_expiry_ms": after
        });
        let _ = fs::write(
            dir.join("Codot/claude-renewal.json"),
            report.to_string(),
        );
    }
    renewed
}

fn dirs_in(path: &Path) -> impl Iterator<Item = PathBuf> {
    fs::read_dir(path)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.path())
}

fn choose_cli(
    mut candidates: Vec<(Vec<u32>, PathBuf)>,
    attempt: usize,
) -> Option<(Vec<u32>, PathBuf)> {
    candidates.sort();
    candidates.dedup_by(|a, b| a.0 == b.0);
    // Prefer the verified working build over 2.1.353. For newer releases
    // try the current build first. Alternate only after the normal backoff.
    let last = candidates.len().checked_sub(1)?;
    if candidates[last].0 == [2, 1, 353] && last > 0 && candidates[last - 1].0 == [2, 1, 352] {
        candidates.swap(last, last - 1);
    }
    Some(candidates.swap_remove(last - (attempt % 2).min(last)))
}

fn bundled_cli(attempt: usize) -> Option<(Vec<u32>, PathBuf)> {
    let root = dirs::data_local_dir()?.join("Claude-Data");
    let mut candidates = Vec::new();
    for profile in dirs_in(&root) {
        for version in dirs_in(&profile.join("claude-code")) {
            let Some(parts) = version.file_name().and_then(|s| s.to_str()).and_then(|s| {
                s.split('.')
                    .map(str::parse::<u32>)
                    .collect::<Result<Vec<_>, _>>()
                    .ok()
            }) else {
                continue;
            };
            if parts.len() != 3 {
                continue;
            }
            for folder in dirs_in(&version) {
                let file = folder.join("claude.exe");
                if file.is_file() {
                    candidates.push((parts.clone(), file));
                }
            }
        }
    }
    choose_cli(candidates, attempt)
}

// Constant script. Only the verified executable path crosses the process
// boundary. Wait for our job assignment before starting the CLI.
const STATUS_PS: &str = r#"if ([Console]::ReadLine() -ne 'go') {exit 2}; & $env:CODOT_VERIFIED_CLI auth status --text *> $null; exit $LASTEXITCODE"#;

struct ChildJob(HANDLE);
impl Drop for ChildJob {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}
fn shell_path() -> Option<PathBuf> {
    let custom = fs::read_to_string(dirs::config_dir()?.join("Codot/pwsh-path.txt"))
        .ok()
        .map(|s| PathBuf::from(s.trim()));
    if let Some(path) = custom
        .filter(|p| p.is_absolute() && p.file_name() == Some("pwsh.exe".as_ref()) && p.is_file())
    {
        return Some(path);
    }
    Some(
        PathBuf::from(std::env::var_os("SystemRoot")?)
            .join(r"System32\WindowsPowerShell\v1.0\powershell.exe"),
    )
}

fn status(exe: &Path, route: &mut &'static str) -> Option<bool> {
    let _guard = OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ.0)
        .open(&exe)
        .ok()?;
    if !verified(exe, "Anthropic, PBC") {
        return None;
    }
    let shell = shell_path().and_then(|p| {
        let lock = OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ.0)
            .open(&p)
            .ok()?;
        verified(&p, "Microsoft Corporation").then_some((p, lock))
    });
    let mut job = None;
    let mut command = Command::new(shell.as_ref().map_or(exe, |(p, _)| p.as_path()));
    if let Some((p, _)) = &shell {
        *route = if p.file_name() == Some("pwsh.exe".as_ref()) {
            "pwsh"
        } else {
            "powershell"
        };
        unsafe {
            let handle = ChildJob(CreateJobObjectW(None, PCWSTR::null()).ok()?);
            let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            SetInformationJobObject(
                handle.0,
                JobObjectExtendedLimitInformation,
                std::ptr::addr_of!(limits).cast(),
                std::mem::size_of_val(&limits) as u32,
            )
            .ok()?;
            job = Some(handle);
        }
        command
            .args([
                "-NoLogo",
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                STATUS_PS,
            ])
            .env("CODOT_VERIFIED_CLI", exe)
            .stdin(Stdio::piped());
    } else {
        *route = "direct";
        command
            .args(["auth", "status", "--text"])
            .stdin(Stdio::null());
    }
    let working_dir = dirs::config_dir()?.join("Codot");
    fs::create_dir_all(&working_dir).ok()?;
    let mut child = command
        .current_dir(working_dir)
        .env("DISABLE_AUTOUPDATER", "1")
        .env_remove("ANTHROPIC_API_KEY")
        .env_remove("ANTHROPIC_AUTH_TOKEN")
        .env_remove("CLAUDE_CODE_OAUTH_TOKEN")
        .creation_flags(CREATE_NO_WINDOW.0)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    if let Some(handle) = job.as_ref() {
        let assigned =
            unsafe { AssignProcessToJobObject(handle.0, HANDLE(child.as_raw_handle())).is_ok() };
        if !assigned
            || !child
                .stdin
                .take()
                .is_some_and(|mut s| s.write_all(b"go\r\n").is_ok())
        {
            let _ = child.kill();
            let _ = child.wait();
            return None;
        }
    }
    // Match a redirected CLI invocation. Drain directly into a sink, never log it.
    if let Some(mut out) = child.stdout.take() {
        let _ = std::thread::Builder::new()
            .name("auth-discard".into())
            .spawn(move || {
                let _ = std::io::copy(&mut out, &mut std::io::sink());
            });
    }
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(exit)) => return Some(exit.success()),
            Ok(None) if start.elapsed() < Duration::from_secs(30) => {
                std::thread::sleep(Duration::from_millis(150))
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
}

pub(crate) fn verified(path: &Path, publisher: &str) -> bool {
    let wide: Vec<_> = path.as_os_str().encode_wide().chain([0]).collect();
    let mut file = WINTRUST_FILE_INFO {
        cbStruct: std::mem::size_of::<WINTRUST_FILE_INFO>() as u32,
        pcwszFilePath: PCWSTR(wide.as_ptr()),
        ..Default::default()
    };
    let mut policy = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    let mut data = WINTRUST_DATA {
        cbStruct: std::mem::size_of::<WINTRUST_DATA>() as u32,
        dwUIChoice: WTD_UI_NONE,
        dwUnionChoice: WTD_CHOICE_FILE,
        Anonymous: WINTRUST_DATA_0 { pFile: &mut file },
        dwStateAction: WTD_STATEACTION_VERIFY,
        dwProvFlags: WTD_CACHE_ONLY_URL_RETRIEVAL,
        ..Default::default()
    };
    // The signer and certificate pointers belong to WinTrust until STATEACTION_CLOSE.
    unsafe {
        let ptr = std::ptr::addr_of_mut!(data).cast();
        let ok = WinVerifyTrust(HWND::default(), &mut policy, ptr) == 0
            && (|| {
                let provider = WTHelperProvDataFromStateData(data.hWVTStateData);
                if provider.is_null() {
                    return false;
                }
                let Some(signer) = WTHelperGetProvSignerFromChain(provider, 0, false, 0).as_ref()
                else {
                    return false;
                };
                if signer.csCertChain == 0 || signer.pasCertChain.is_null() {
                    return false;
                }
                let cert = (*signer.pasCertChain).pCert;
                if cert.is_null() {
                    return false;
                }
                let mut name = [0u16; 128];
                let len = CertGetNameStringW(
                    cert,
                    CERT_NAME_ATTR_TYPE,
                    0,
                    Some(szOID_ORGANIZATION_NAME.as_ptr().cast()),
                    Some(&mut name),
                ) as usize;
                len > 1
                    && len <= name.len()
                    && String::from_utf16_lossy(&name[..len - 1]) == publisher
            })();
        data.dwStateAction = WTD_STATEACTION_CLOSE;
        let _ = WinVerifyTrust(
            HWND::default(),
            &mut policy,
            std::ptr::addr_of_mut!(data).cast(),
        );
        ok
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn expiry_wakeup_does_not_depend_on_usage_rate_limit() {
        let deadline = AtomicI64::new(next_check(1, Some(5000), None));
        assert!(!claim_due(&deadline, 4999));
        assert!(claim_due(&deadline, 5000));
        assert!(!claim_due(&deadline, 5001));
        assert!(claim_due(&deadline, 100000)); // wake after sleep
        assert_eq!(
            next_check(5000, Some(5000), Some(Duration::from_secs(300))),
            305000
        );
        assert_eq!(next_check(5000, None, None), i64::MAX);
        assert_eq!(next_check(5000, Some(86000), None), 86000);
    }
    #[test]
    fn prefer_working_version_then_rotate_after_backoff() {
        let pick = |versions: &[u32], attempt| {
            choose_cli(
                versions
                    .iter()
                    .map(|v| (vec![2, 1, *v], PathBuf::new()))
                    .collect(),
                attempt,
            )
            .map(|pair| pair.0[2])
        };
        assert_eq!(pick(&[], 0), None);
        assert_eq!(pick(&[353, 352], 0), Some(352));
        assert_eq!(pick(&[353, 352], 1), Some(353));
        assert_eq!(pick(&[354, 354, 353], 0), Some(354));
        assert_eq!(pick(&[354], 1), Some(354));
    }
    #[test]
    fn only_expired_sessions_run_and_success_requires_new_expiry() {
        let mut r = Retry::default();
        let now = Instant::now();
        for e in [None, Some(0), Some(200)] {
            assert!(!r.check(now, 100, || e, || panic!("not expired")));
        }
        let t = std::cell::Cell::new(Some(90));
        assert!(r.check(now, 100, || t.get(), || t.set(Some(200))));
        assert!(!r.check(now, 100, || t.get(), || panic!("already renewed")));
    }
    #[test]
    fn failed_attempts_back_off_and_allow_recovery() {
        let mut r = Retry::default();
        let mut now = Instant::now();
        for minutes in [5, 15, 60, 60] {
            assert!(!r.check(now, 100, || Some(90), || {}));
            now += Duration::from_secs(minutes * 60);
            assert!(!r.check(
                now - Duration::from_secs(1),
                100,
                || Some(90),
                || panic!("cooldown")
            ));
        }
        let t = std::cell::Cell::new(Some(90));
        assert!(r.check(now, 100, || t.get(), || t.set(Some(300))));
    }
    #[test]
    #[ignore]
    fn local_status_only() {
        assert!(!verified(
            &std::env::current_exe().unwrap(),
            "Anthropic, PBC"
        ));
        let mut route = "none";
        assert_eq!(status(&bundled_cli(0).unwrap().1, &mut route), Some(true));
        assert!(matches!(route, "pwsh" | "powershell"));
        println!("launcher={route}");
    }
}
