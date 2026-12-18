//! Only use the running desktop client's own loopback quota service.
//! No port probing, cloud credentials, proxies, redirects or CLI launch.
use crate::models::UsageData;
use serde::Deserialize;
use std::{path::Path, time::Duration};
use windows::{
    core::PWSTR,
    Win32::{Foundation::CloseHandle, NetworkManagement::IpHelper::*, System::Threading::*},
};
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Hub {
    pid: u32,
    https_port: u16,
    csrf_token: String,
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
        list[1..].chunks_exact(6).take(list[0] as usize).any(|r| {
            r[5] == h.pid
                && u16::from_be(r[2] as u16) == h.https_port
                && matches!(r[1], 0x0100007f | 0)
        })
    }
}
fn find() -> Option<Hub> {
    let expected =
        dirs::data_local_dir()?.join(r"Programs\antigravity\resources\bin\language_server.exe");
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
        (h.https_port > 0 && !h.csrf_token.is_empty() && owned(&h, &expected)).then_some(h)
    })
}
fn parse(v: &serde_json::Value) -> Option<UsageData> {
    let body = v.get("response").unwrap_or(v);
    let mut data = UsageData::default();
    for group in body["groups"].as_array()? {
        for b in group["buckets"].as_array().into_iter().flatten() {
            if b["disabled"] == true {
                continue;
            }
            let key = b["bucketId"]
                .as_str()
                .unwrap_or_default()
                .to_ascii_lowercase()
                .replace('_', "-");
            let gemini = group["displayName"]
                .as_str()
                .is_some_and(|n| n.to_lowercase().contains("gemini"));
            if key != "gemini-weekly" && !(gemini && (key == "weekly" || b["cadence"] == "weekly"))
            {
                continue;
            }
            let Some(f) = b["remainingFraction"]
                .as_f64()
                .filter(|v| (0.0..=1.).contains(v))
            else {
                continue;
            };
            data.weekly.percentage = Some(100. - 100. * f);
            data.weekly.resets_at = crate::poller::parse_iso8601(
                b["resetTime"].as_str().or_else(|| b["resetsAt"].as_str()),
            );
            return Some(data);
        }
    }
    None
}
pub fn read() -> Option<UsageData> {
    let h = find()?;
    // Self-signed local service. The host is constant, and the desktop binary must own the port.
    let tls = native_tls::TlsConnector::builder()
        .danger_accept_invalid_certs(true)
        .danger_accept_invalid_hostnames(true)
        .build()
        .ok()?;
    let client = ureq::AgentBuilder::new()
        .try_proxy_from_env(false)
        .redirects(0)
        .timeout(Duration::from_secs(6))
        .tls_connector(std::sync::Arc::new(tls))
        .build();
    let req=client.post(&format!("https://127.0.0.1:{}/exa.language_server_pb.LanguageServerService/RetrieveUserQuotaSummary",h.https_port))
 .set("Connect-Protocol-Version","1").set("X-Codeium-Csrf-Token",&h.csrf_token);
    let resp = req
        .send_json(serde_json::json!({"forceRefresh":false}))
        .ok()?;
    let obj: serde_json::Value = resp.into_json().ok()?;
    #[cfg(test)]
    if parse(&obj).is_none() {
        println!(
            "hub: keys {:?}",
            obj.as_object().map(|v| v.keys().collect::<Vec<_>>())
        );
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
        println!("hub: {:?}", v.map(|d| d.weekly));
    }
    #[test]
    fn only_gemini_weekly() {
        let mut v = serde_json::json!({"response":{"groups":[{"buckets":[{"bucketId":"3p-weekly","remainingFraction":0.01},{"bucketId":"gemini-weekly","remainingFraction":0.86}]}]}});
        assert_eq!(parse(&v).unwrap().weekly.percentage, Some(14.));
        v["response"]["groups"][0]["buckets"][1]["remainingFraction"] = serde_json::Value::Null;
        assert!(parse(&v).is_none());
    }
}
