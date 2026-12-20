//! Only use the running desktop client's own loopback quota service.
//! No port probing, cloud credentials, proxies, redirects or CLI launch.
use crate::models::UsageData;
use serde::Deserialize;
use std::{path::Path, time::Duration};
use windows::{
    core::PWSTR,
    Win32::{Foundation::CloseHandle, NetworkManagement::IpHelper::*, System::Threading::*},
};
#[derive(Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct Hub {
    pid: u32,
    #[serde(default)]
    https_port: u16,
    #[serde(default)]
    http_port: u16,
    csrf_token: String,
}
impl Hub {
    fn port(&self) -> u16 {
        if self.https_port != 0 {
            self.https_port
        } else {
            self.http_port
        }
    }
}
fn owned(h: &Hub, expected: &Path) -> bool {
    unsafe {
        let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, h.pid) else {
            return false;
        };
        let mut buf = [0u16; 2048];
        let mut n = 2048;
        let ok = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut n);
        let _ = CloseHandle(p);
        if ok.is_err()
            || !String::from_utf16_lossy(&buf[..n as usize])
                .eq_ignore_ascii_case(&expected.to_string_lossy())
        {
            return false;
        }
        let mut bytes = 0;
        let _ = GetExtendedTcpTable(None, &mut bytes, false, 2, TCP_TABLE_OWNER_PID_LISTENER, 0);
        if !(4..=4_194_304).contains(&bytes) {
            return false;
        }
        let mut list = vec![0u32; (bytes as usize).div_ceil(4)];
        if GetExtendedTcpTable(
            Some(list.as_mut_ptr().cast()),
            &mut bytes,
            false,
            2,
            TCP_TABLE_OWNER_PID_LISTENER,
            0,
        ) != 0
        {
            return false;
        }
        list[1..]
            .chunks_exact(6)
            .take(list[0] as usize)
            .any(|r| r[5] == h.pid && u16::from_be(r[2] as u16) == h.port() && r[1] == 0x0100007f)
    }
}
fn find() -> Option<Hub> {
    let expected =
        dirs::data_local_dir()?.join(r"Programs\antigravity\resources\bin\language_server.exe");
    if !crate::claude_auth::verified(&expected, "Google LLC") {
        return None;
    }
    let dir = dirs::home_dir()?.join(".gemini/antigravity/daemon");
    let mut files = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .filter(|e| {
            e.file_name().to_string_lossy().starts_with("hub_")
                && e.path().extension().is_some_and(|x| x == "json")
        })
        .collect::<Vec<_>>();
    files.sort_by_key(|e| std::cmp::Reverse(e.metadata().ok().and_then(|m| m.modified().ok())));
    files.iter().find_map(|e| {
        if !e.file_type().ok()?.is_file() || e.metadata().ok()?.len() > 65536 {
            return None;
        }
        let h: Hub = serde_json::from_slice(&std::fs::read(e.path()).ok()?).ok()?;
        (h.port() > 0
            && !h.csrf_token.is_empty()
            && h.csrf_token.bytes().all(|b| b.is_ascii_graphic())
            && owned(&h, &expected))
        .then_some(h)
    })
}
fn parse(v: &serde_json::Value) -> Option<UsageData> {
    let body = v.get("response").unwrap_or(v);
    let mut data = UsageData::default();
    let mut third_party = [None, None];
    for group in body["groups"].as_array()? {
        let gemini = group["displayName"]
            .as_str()
            .is_some_and(|n| n.to_ascii_lowercase().contains("gemini"));
        for b in group["buckets"].as_array().into_iter().flatten() {
            if b["disabled"] == true {
                continue;
            }
            let key = b["bucketId"]
                .as_str()
                .unwrap_or_default()
                .to_ascii_lowercase()
                .replace('_', "-");
            let fraction = b["remainingFraction"]
                .as_f64()
                .filter(|v| (0.0..=1.0).contains(v));
            let reset = crate::poller::parse_iso8601(
                b["resetTime"].as_str().or_else(|| b["resetsAt"].as_str()),
            );
            if fraction.is_none() {
                continue;
            }
            let row = crate::models::UsageSection {
                percentage: fraction.map(|v| 100. - 100. * v),
                resets_at: reset,
            };
            match key.as_str() {
                "gemini-5h" => data.session = row,
                "gemini-weekly" => data.weekly = row,
                "3p-5h" => third_party[0] = Some(row),
                "3p-weekly" => third_party[1] = Some(row),
                "5h" if gemini => data.session = row,
                "weekly" if gemini => data.weekly = row,
                _ => {}
            }
        }
    }
    for (label, section) in ["Claude/GPT · 5h", "Claude/GPT · 7d"]
        .into_iter()
        .zip(third_party)
    {
        if let Some(row) = section {
            data.additional.push((label.into(), row));
        }
    }
    (data.session.percentage.is_some()
        || data.weekly.percentage.is_some()
        || !data.additional.is_empty())
    .then_some(data)
}
pub fn read() -> Option<UsageData> {
    let h = find()?;
    let mut builder = ureq::AgentBuilder::new()
        .try_proxy_from_env(false)
        .redirects(0)
        .timeout(Duration::from_secs(6));
    let scheme = if h.https_port != 0 {
        // Older desktop versions use a self-signed loopback certificate.
        let tls = native_tls::TlsConnector::builder()
            .danger_accept_invalid_certs(true)
            .danger_accept_invalid_hostnames(true)
            .build()
            .ok()?;
        builder = builder.tls_connector(std::sync::Arc::new(tls));
        "https"
    } else {
        "http"
    };
    let client = builder.build();
    let req = client.post(&format!("{scheme}://127.0.0.1:{}/exa.language_server_pb.LanguageServerService/RetrieveUserQuotaSummary", h.port()))
        .set("Connect-Protocol-Version","1")
        .set("X-Codeium-Csrf-Token",&h.csrf_token);
    let resp = req
        .send_json(serde_json::json!({"forceRefresh":false}))
        .ok()?;
    let obj: serde_json::Value = resp.into_json().ok()?;
    if find().as_ref() != Some(&h) {
        return None;
    }
    parse(&obj)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore]
    fn live_hub() {
        println!("hub: running={}", find().is_some());
        let v = read();
        let data = v.expect("local quota");
        println!(
            "Gemini used 5h={:?} 7d={:?}, extra={:?}",
            data.session.percentage,
            data.weekly.percentage,
            data.additional
                .iter()
                .map(|(k, r)| (k, r.percentage))
                .collect::<Vec<_>>()
        );
    }
    /// Manual integration check: start with the desktop client closed,
    /// start it after sample 1, leave it running through sample 3. No input is sent to the client by this test.
    #[test]
    #[ignore]
    fn live_restart_cycle() {
        use crate::provider_poll::{run_job, Monitor};
        use std::time::{Instant, SystemTime};
        let start = Instant::now();
        let mut monitor = Monitor::new([false, false, true], start);
        let mut states = Vec::new();
        for step in 1..=3 {
            let job = loop {
                let now = Instant::now();
                if let Some(j) = monitor.plan(now).pop() {
                    break j;
                }
                std::thread::sleep(Duration::from_millis(monitor.delay_ms(now, 60000) as u64));
            };
            assert!(start.elapsed() >= Duration::from_secs((step - 1) * 60));
            let attempt = run_job(&job);
            monitor.finish(
                &job,
                attempt,
                Instant::now(),
                SystemTime::now(),
                60000,
                false,
            );
            let data = monitor.services[2].data.as_ref();
            println!(
                "sample {step} after {:?}: online={} additional={}",
                start.elapsed(),
                data.is_some(),
                data.map_or(0, |d| d.additional.len())
            );
            states.push(data.is_some());
        }
        assert_eq!(states, [false, true, true]);
    }

    #[test]
    fn third_party_never_fills_gemini() {
        let mut v = serde_json::json!({"response":{"groups":[{"buckets":[{"bucketId":"3p-weekly","remainingFraction":0.01},{"bucketId":"gemini-weekly","remainingFraction":0.86}]}]}});
        assert_eq!(parse(&v).unwrap().weekly.percentage, Some(14.));
        v["response"]["groups"][0]["buckets"][1]["remainingFraction"] = serde_json::Value::Null;
        let only_extra = parse(&v).unwrap();
        assert!(only_extra.weekly.percentage.is_none());
        assert_eq!(only_extra.additional[0].1.percentage, Some(99.));
    }
    #[test]
    fn free_and_missing_windows_are_not_synthesized() {
        let v = serde_json::json!({"groups":[{"displayName":"Gemini Models","buckets":[
            {"bucketId":"weekly","remainingFraction":0.8},
            {"bucketId":"gemini-5h","resetTime":"2030-12-19T23:35:40Z"},
            {"bucketId":"3p-weekly","remainingFraction":-1},
            {"bucketId":"3p-5h","remainingFraction":1.5}
        ]}]});
        let d = parse(&v).unwrap();
        assert!(!d.has_short_window());
        assert_eq!(d.weekly.percentage, Some(20.));
        assert!(d.weekly.resets_at.is_none() && d.additional.is_empty());
    }

    #[test]
    fn membership_buckets_are_independent() {
        let v = serde_json::json!({"groups":[{"buckets":[
            {"bucketId":"3p-weekly","remainingFraction":0.0},
            {"bucketId":"gemini-weekly","remainingFraction":1.0},
            {"bucketId":"3p-5h","remainingFraction":0.25},
            {"bucketId":"gemini-5h","remainingFraction":0.42,"resetTime":"2030-12-19T23:35:40Z"},
            {"bucketId":"gemini-5h","remainingFraction":0,"disabled":true},
            {"bucketId":"unknown","remainingFraction":0.55}
        ]}]});
        let d = parse(&v).unwrap();
        assert_eq!(d.session.percentage, Some(58.));
        assert!(d.session.resets_at.is_some());
        assert_eq!(d.weekly.percentage, Some(0.));
        assert_eq!(d.additional[0].1.percentage, Some(75.));
        assert!(d.additional[0].1.resets_at.is_none());
        assert_eq!(d.additional[1].1.percentage, Some(100.));
    }
}
