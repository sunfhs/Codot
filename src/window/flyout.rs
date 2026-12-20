//! Native, UI-thread-only quota popup. Never hold STATE across Win32 calls.
use super::*;
use crate::panel_state::Service::*;
use std::cell::Cell;
use windows::core::w;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT, VK_SHIFT,
};

#[link(name = "dwmapi.dll", kind = "raw-dylib")]
extern "system" {
    fn DwmSetWindowAttribute(hwnd: HWND, attr: u32, value: *const i32, size: u32) -> i32;
}

const WIDTH: i32 = 360;
const EXTRA_WIDTH: i32 = 104;
const LIST_WIDTH: i32 = WIDTH + EXTRA_WIDTH;
const ITEM: i32 = 104;
fn panel_width() -> i32 {
    let u = ui();
    if u.settings || u.extras.is_some() {
        WIDTH
    } else {
        LIST_WIDTH
    }
}
fn local_stamp(t: Option<SystemTime>, l: LanguageId) -> String {
    t.and_then(native_interop::system_time_to_local)
        .and_then(|t| stamp(t, l))
        .unwrap_or_else(|| "—".into())
}
fn stamp(t: SYSTEMTIME, l: LanguageId) -> Option<String> {
    let i = usize::from(t.wDayOfWeek);
    let (m, d, h, min) = (t.wMonth, t.wDay, t.wHour, t.wMinute);
    let weekday = ["日", "一", "二", "三", "四", "五", "六"].get(i)?;
    Some(match l {
        LanguageId::SimplifiedChinese => format!("{m}月{d}日 周{weekday} {h:02}:{min:02}"),
        LanguageId::Japanese => {
            let day = ["日", "月", "火", "水", "木", "金", "土"][i];
            format!("{m}月{d}日 ({day}) {h:02}:{min:02}")
        }
        _ => {
            let day = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"][i];
            format!("{m:02}/{d:02} {day} {h:02}:{min:02}")
        }
    })
}
fn sample_label(it: &Item, data: &crate::models::UsageData, l: LanguageId) -> String {
    let source = match it.key {
        Codex => l.text("当前账号", "Current account", "現在のアカウント"),
        Claude if data.observed_at.is_some() => l.text(
            "Claude 桌面快照",
            "Claude Desktop snapshot",
            "Claude デスクトップ記録",
        ),
        Claude => "Claude Code",
        Antigravity => l.text(
            "Antigravity 本机",
            "Antigravity local",
            "Antigravity ローカル",
        ),
    };
    let cache = l.text("缓存", "Cached", "キャッシュ");
    let suffix = if it.stale || it.error.is_some() || data.cached == [true, true] {
        format!("  ·  {cache}")
    } else if let Some(i) = data.cached.iter().position(|&b| b) {
        let tag = ["5h", "7d"][i];
        format!("  ·  {tag} {cache} {}", local_stamp(data.sampled[i], l))
    } else {
        String::new()
    };
    format!("{source}  ·  {}{suffix}", local_stamp(it.time, l))
}
const SETTINGS_H: i32 = 388;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Action {
    More,
    Prev,
    Next,
    Hover(Service),
    Position(bool),
    Pin(Service),
    Handle(Service),
    Refresh,
    Settings,
    Back,
    Switch(Service),
    Command(u16),
    None,
}
use Action::{Back, Command, Handle, More, Next, Pin, Prev, Refresh, Settings, Switch};
#[derive(Clone, Copy)]
struct Local {
    popup: HWND,
    anchor: HWND,
    settings: bool,
    extras: Option<usize>,
    hover: Action,
    focus: Action,
    pressed: Action,
    target: Option<usize>,
    dismissed: u32,
    mouse_y: i32,
    moved: bool,
}
thread_local! {
    static UI:Cell<Local>=const { Cell::new(Local{
        popup:HWND(std::ptr::null_mut()),anchor:HWND(std::ptr::null_mut()),settings:false,extras:None,hover:Action::None,
        focus:Action::None,pressed:Action::None,target:Option::None,dismissed:0,mouse_y:0,moved:false
    }) };
}
fn ui() -> Local {
    UI.with(Cell::get)
}
fn change(f: impl FnOnce(&mut Local)) {
    UI.with(|cell| {
        let mut v = cell.get();
        f(&mut v);
        cell.set(v)
    })
}
fn px(n: i32) -> i32 {
    (n * CURRENT_DPI.load(Ordering::Relaxed) as i32 + 48) / 96
}
fn logical(n: i32) -> i32 {
    n * 96 / (CURRENT_DPI.load(Ordering::Relaxed) as i32).max(1)
}
fn rect(x: i32, y: i32, w: i32, h: i32) -> RECT {
    RECT {
        left: px(x),
        top: px(y),
        right: px(x + w),
        bottom: px(y + h),
    }
}
pub(super) fn name(k: Service) -> &'static str {
    match k {
        Codex => "GPT",
        Claude => "Claude",
        Antigravity => "Antigravity",
    }
}
fn accent(k: Service, dark: bool) -> u32 {
    match k {
        Codex => {
            if dark {
                0x34d399
            } else {
                0x0f8f70
            }
        }
        Claude => {
            if dark {
                0xf09a7a
            } else {
                0xa94f32
            }
        }
        Antigravity => {
            if dark {
                0x8ab4f8
            } else {
                0x1967d2
            }
        }
    }
}
struct Item {
    key: Service,
    data: Option<crate::models::UsageData>,
    error: Option<poller::PollError>,
    time: Option<SystemTime>,
    busy: bool,
    stale: bool,
}
struct View {
    prefs: Preferences,
    items: Vec<Item>,
    dark: bool,
    lang: LanguageId,
    interval: u32,
    alert: u8,
    left: bool,
}
fn view() -> View {
    let guard = lock_state();
    let s = guard.as_ref().unwrap();
    let items = s
        .prefs
        .active()
        .into_iter()
        .filter_map(|key| {
            let p = s.monitor.services.get(key.poll_index())?;
            Some(Item {
                key,
                data: p.data.clone(),
                error: p.error,
                time: p
                    .data
                    .as_ref()
                    .and_then(|d| d.observed_at)
                    .or(p.history.last_success),
                busy: p.busy(),
                stale: p.stale(SystemTime::now()),
            })
        })
        .collect();
    View {
        prefs: s.prefs.clone(),
        items,
        dark: s.appearance.palette == Palette::HighContrastDark || s.is_dark,
        lang: s.language,
        interval: s.poll_interval_ms,
        alert: s.alert_threshold_percent,
        left: s.anchor_left,
    }
}
fn extra_rows(v: &View) -> Vec<(Service, &str, &crate::models::UsageSection, bool)> {
    v.items
        .iter()
        .filter(|i| i.key != Antigravity)
        .filter_map(|i| i.data.as_ref().map(|d| (i, d)))
        .flat_map(|(i, d)| {
            d.additional
                .iter()
                .map(move |(name, row)| (i.key, name.as_str(), row, i.stale))
        })
        .collect()
}
fn detail_rows(
    k: Service,
    d: &crate::models::UsageData,
) -> Vec<(&str, &crate::models::UsageSection, bool)> {
    if k != Antigravity {
        return vec![("5h", &d.session, false), ("7d", &d.weekly, true)];
    }
    let mut rows = Vec::with_capacity(4);
    if d.has_short_window() {
        rows.push(("Gemini · 5h", &d.session, false));
    }
    if d.weekly.percentage.is_some() {
        rows.push(("Gemini · 7d", &d.weekly, true));
    }
    for (name, section) in &d.additional {
        rows.push((name.as_str(), section, name.ends_with("7d")));
    }
    rows
}
fn item_height(it: &Item) -> i32 {
    if it.key != Antigravity {
        return ITEM;
    }
    let count = it.data.as_ref().map_or(0, |d| detail_rows(it.key, d).len());
    42 + 20 * count.max(1) as i32 + if it.data.is_some() { 22 } else { 0 }
}
fn top(v: &View, i: usize) -> i32 {
    4 + v.items.iter().take(i).map(item_height).sum::<i32>()
}
fn row_index(v: &View, y: i32) -> usize {
    (0..v.items.len())
        .find(|i| y < top(v, i + 1))
        .unwrap_or(v.items.len())
}
fn height(v: &View) -> i32 {
    if ui().extras.is_some() {
        280
    } else if ui().settings {
        SETTINGS_H
    } else {
        52 + top(v, v.items.len())
    }
}
fn actions(v: &View) -> Vec<Action> {
    let mut a = vec![];
    if ui().extras.is_some() {
        return vec![Back, Prev, Next];
    }
    if ui().settings {
        a.push(Back);
        for k in v.prefs.panel.rows {
            if k != v.prefs.panel.pinned {
                a.push(Switch(k))
            }
        }
        a.extend((10..14).map(Command));
        a.extend((80..84).map(Command));
        a.extend([Action::Position(true), Action::Position(false)]);
    } else {
        for item in &v.items {
            a.push(Handle(item.key));
            a.push(Pin(item.key))
        }
        if !extra_rows(v).is_empty() {
            a.push(More)
        }
        a.extend([Refresh, Settings]);
    }
    a
}
fn hit(v: &View, x: i32, y: i32) -> Action {
    if !(0..panel_width()).contains(&x) || y < 0 || y >= height(v) {
        return Action::None;
    }
    if ui().extras.is_some() {
        return match (x, y) {
            (0..=52, 0..=44) => Back,
            (255..=306, 235..) => Prev,
            (307.., 235..) => Next,
            _ => Action::None,
        };
    }
    if ui().settings {
        if y < 44 && x < 52 {
            return Back;
        }
        if (48..192).contains(&y) {
            let k = v.prefs.panel.rows[((y - 48) / 48) as usize];
            if k != v.prefs.panel.pinned {
                return Switch(k);
            }
        }
        if (16..344).contains(&x) {
            if (346..376).contains(&y) {
                return Action::Position(x < 180);
            }
            for (top, first) in [(220, 10), (286, 80)] {
                if (top..top + 30).contains(&y) {
                    return Command(first + ((x - 16) / 82) as u16);
                }
            }
        }
    } else {
        if y >= height(v) - 48 {
            return match x - EXTRA_WIDTH {
                168..=271 if !extra_rows(v).is_empty() => More,
                272..=311 => Refresh,
                312..=359 => Settings,
                _ => Action::None,
            };
        }
        if y >= 4 {
            if let Some(i) = v.items.get(row_index(&v, y)) {
                if x < 32 {
                    return Handle(i.key);
                }
                if x >= 264 + EXTRA_WIDTH && y - top(v, row_index(v, y)) < 36 {
                    return Pin(i.key);
                }
                return Action::Hover(i.key);
            }
        }
    }
    Action::None
}
fn sync(host: HWND, edit: impl FnOnce(&mut Preferences) -> bool) {
    let changed = {
        let mut s = lock_state();
        let Some(s) = s.as_mut() else { return };
        let old = s.prefs.polling();
        if !edit(&mut s.prefs) {
            return;
        }
        s.show_claude_code = s.prefs.panel.pinned == Claude;
        s.show_codex = s.prefs.panel.pinned == Codex;
        s.show_antigravity = s.prefs.panel.pinned == Antigravity;
        let new = s.prefs.polling();
        s.monitor.configure(new, Instant::now());
        s.data = Some(s.monitor.cached());
        refresh_usage_texts(s);
        old != new
    };
    save_state_settings();
    render_layered();
    sync_tray_icons(host);
    if changed {
        request_poll(SendHwnd::from_hwnd(host), false)
    }
    refresh();
}
pub(super) fn select_from_menu(host: HWND, k: Service) {
    sync(host, |p| {
        if !p.mask()[k.poll_index()] {
            p.switch(k);
        }
        p.select(k)
    })
}
fn perform(a: Action) {
    let u = ui();
    match a {
        Pin(k) => sync(u.anchor, |p| p.select(k)),
        Switch(k) => sync(u.anchor, |p| p.switch(k)),
        Prev | Next => {
            let max = extra_rows(&view()).len().saturating_sub(1) / 4;
            change(|v| {
                v.extras = v.extras.map(|page| {
                    if a == Next {
                        (page + 1).min(max)
                    } else {
                        page.saturating_sub(1)
                    }
                })
            });
        }
        Settings | Back | More => {
            change(|v| {
                v.extras = (a == More).then_some(0);
                v.settings = a == Settings;
                v.hover = Action::None;
                v.focus = Action::None;
            });
            unsafe {
                place(u.popup, &view());
            }
        }
        Action::Position(left) => {
            {
                let mut guard = lock_state();
                if let Some(s) = guard.as_mut() {
                    s.anchor_left = left;
                    s.tray_offset = 0;
                }
            }
            save_state_settings();
            position_at_taskbar();
            render_layered();
            unsafe {
                place(u.popup, &view());
            }
        }
        Refresh => request_poll(SendHwnd::from_hwnd(u.anchor), true),
        Command(n) => unsafe {
            SendMessageW(u.anchor, WM_COMMAND, WPARAM(n as usize), LPARAM(0));
        },
        _ => {}
    }
    refresh()
}
pub(super) fn refresh() {
    unsafe {
        let h = ui().popup;
        if !h.0.is_null() && IsWindowVisible(h).as_bool() {
            let mut bounds = RECT::default();
            if GetWindowRect(h, &mut bounds).is_ok() {
                let v = view();
                if bounds.bottom - bounds.top != px(height(&v))
                    || bounds.right - bounds.left != px(panel_width())
                {
                    place(h, &v);
                }
            }
            let _ = InvalidateRect(h, Option::None, false);
        }
    }
}
fn cancel() {
    let down = ui().pressed != Action::None;
    change(|v| {
        v.target = Option::None;
        v.pressed = Action::None;
        v.moved = false;
    });
    if down {
        unsafe {
            let _ = ReleaseCapture();
        }
    }
}
pub(super) fn close() {
    finish_rename(false);
    let h = ui().popup;
    if !h.0.is_null() {
        cancel();
        unsafe {
            let _ = ShowWindow(h, SW_HIDE);
        }
    }
}
unsafe fn place(h: HWND, v: &View) {
    let mut r = RECT::default();
    let _ = GetWindowRect(ui().anchor, &mut r);
    let mon = MonitorFromRect(&r, MONITOR_DEFAULTTONEAREST);
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    if !GetMonitorInfoW(mon, &mut info).as_bool() {
        return;
    }
    let b = info.rcWork;
    let gap = px(12);
    let width = px(panel_width());
    let height = px(height(v));
    let x = r
        .right
        .min(b.right - gap)
        .saturating_sub(width)
        .max(b.left + gap);
    let y = if r.top < b.top {
        b.top + gap
    } else {
        (b.bottom - height - gap).max(b.top + gap)
    };
    let _ = SetWindowPos(h, HWND_TOPMOST, x, y, width, height, SWP_NOACTIVATE);
    let dark = i32::from(v.dark);
    let _ = DwmSetWindowAttribute(h, 20, &dark, 4);
    let _ = DwmSetWindowAttribute(h, 33, &2, 4);
}
pub(super) fn toggle(anchor: HWND) {
    unsafe {
        let mut h = ui().popup;
        if !h.0.is_null() && IsWindowVisible(h).as_bool() {
            close();
            return;
        }
        let last = ui().dismissed;
        if last != 0 && (GetMessageTime() as u32).wrapping_sub(last) < 180 {
            change(|u| u.dismissed = 0);
            return;
        }
        if h.0.is_null() {
            let class = w!("CodotFlyout");
            let instance = HINSTANCE(GetModuleHandleW(PCWSTR::null()).unwrap_or_default().0);
            let wc = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                hInstance: instance,
                lpfnWndProc: Some(proc),
                lpszClassName: class,
                hCursor: LoadCursorW(HINSTANCE::default(), IDC_ARROW).unwrap_or_default(),
                ..Default::default()
            };
            RegisterClassExW(&wc);
            let Ok(window) = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                class,
                w!("Codot"),
                WS_POPUP | WS_CLIPCHILDREN,
                0,
                0,
                0,
                0,
                HWND::default(),
                HMENU::default(),
                instance,
                Option::None,
            ) else {
                return;
            };
            h = window;
        }
        change(|u| {
            u.popup = h;
            u.anchor = anchor;
            u.settings = false;
            u.extras = None;
            u.hover = Action::None;
            u.focus = Action::None;
            u.dismissed = 0;
        });
        if check_account_changes() {
            render_layered();
            request_poll(SendHwnd::from_hwnd(anchor), false);
        }
        let v = view();
        place(h, &v);
        let _ = ShowWindow(h, SW_SHOW);
        let _ = SetForegroundWindow(h);
        refresh();
        if v.items.iter().any(|item| item.stale && !item.busy) {
            request_poll(SendHwnd::from_hwnd(anchor), false);
        }
    }
}

fn rgb(n: u32) -> Color {
    Color::new((n >> 16) as u8, (n >> 8) as u8, n as u8)
}
struct Canvas {
    dc: HDC,
    fonts: [HFONT; 5],
    fg: u32,
    muted: u32,
    quiet: u32,
    track: u32,
    hover: u32,
    bg: u32,
    layer: u32,
    warning: u32,
    critical: u32,
}
impl Drop for Canvas {
    fn drop(&mut self) {
        for f in self.fonts {
            unsafe {
                let _ = DeleteObject(f);
            }
        }
    }
}
impl Canvas {
    unsafe fn new(dc: HDC, dark: bool) -> Self {
        let c = |a, b| if dark { a } else { b };
        let fonts = [(12, 400), (13, 600), (14, 600), (16, 400), (11, 600)].map(|(n, b)| {
            let face = if n == 16 {
                w!("Segoe Fluent Icons")
            } else {
                w!("Segoe UI Variable Text")
            };
            CreateFontW(
                -px(n),
                0,
                0,
                0,
                b,
                0,
                0,
                0,
                DEFAULT_CHARSET.0 as u32,
                OUT_TT_PRECIS.0 as u32,
                CLIP_DEFAULT_PRECIS.0 as u32,
                CLEARTYPE_QUALITY.0 as u32,
                0,
                face,
            )
        });
        let _ = SetBkMode(dc, TRANSPARENT);
        Self {
            dc,
            fonts,
            fg: c(0xffffff, 0x1b1b1b),
            muted: c(0xcccccc, 0x545454),
            quiet: c(0xb5b5b5, 0x656565),
            track: c(0x515151, 0xdedede),
            hover: c(0x393939, 0xe8e8e8),
            bg: c(0x2c2c2c, 0xf9f9f9),
            layer: c(0x202020, 0xefefef),
            warning: c(0xfce100, 0x9d5d00),
            critical: c(0xff99a4, 0xc42b1c),
        }
    }
    fn fill(&self, x: i32, y: i32, w: i32, h: i32, n: u32, r: i32) {
        if w > 0 {
            draw_rounded_rect(self.dc, &rect(x, y, w, h), &rgb(n), px(r).max(1))
        }
    }
    fn text(
        &self,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        t: &str,
        font: usize,
        n: u32,
        align: DRAW_TEXT_FORMAT,
    ) {
        unsafe {
            if t.is_empty() {
                return;
            }
            let mut wide: Vec<_> = t.encode_utf16().collect();
            let old = SelectObject(self.dc, self.fonts[font]);
            let _ = SetTextColor(self.dc, COLORREF(rgb(n).to_colorref()));
            let _ = DrawTextW(
                self.dc,
                &mut wide,
                &mut rect(x, y, w, h),
                align | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
            );
            let _ = SelectObject(self.dc, old);
        }
    }
    fn highlight(&self, a: Action, x: i32, y: i32, w: i32, h: i32) {
        let u = ui();
        if u.hover == a || u.focus == a {
            self.fill(x, y, w, h, self.hover, 5)
        }
        if u.focus == a {
            unsafe {
                let _ = DrawFocusRect(self.dc, &rect(x, y, w, h));
            }
        }
    }
    fn badge(&self, k: Service, y: i32, dark: bool) {
        if matches!(k, Claude | Codex)
            && provider_icons::draw_badge(self.dc, px(30), px(y), px(17), k == Claude)
        {
            return;
        }
        let color = accent(k, dark);
        self.fill(30, y, 17, 17, color, 4);
        self.text(
            30,
            y - 1,
            17,
            18,
            match k {
                Claude => "C",
                Codex => "G",
                Antigravity => "A",
            },
            4,
            if dark { 0x202020 } else { 0xffffff },
            DT_CENTER,
        )
    }
    fn more(&self, v: &View, page: usize) {
        let rows = extra_rows(v);
        let pages = rows.len().div_ceil(4).max(1);
        let page = page.min(pages - 1);
        self.highlight(Back, 8, 6, 34, 32);
        self.text(8, 6, 34, 32, "\u{e72b}", 3, self.fg, DT_CENTER);
        self.text(
            52,
            0,
            280,
            44,
            &format!(
                "{} · {}",
                v.lang.text("其他额度", "Other limits", "その他の利用枠"),
                quota_label(v.lang, v.prefs.show_used)
            ),
            2,
            self.fg,
            DT_LEFT,
        );
        for (i, &(k, label, section, stale)) in rows.iter().skip(page * 4).take(4).enumerate() {
            let y = 46 + 46 * i as i32;
            self.badge(k, y + 10, v.dark);
            let expired = section.resets_at.is_some_and(|t| t <= SystemTime::now());
            let pct = section
                .percentage
                .filter(|p| !expired && p.is_finite())
                .map(|p| poller::display_percent(poller::quota_percent(p, v.prefs.show_used)));
            self.text(56, y, 216, 20, label, 1, self.fg, DT_LEFT);
            self.text(
                56,
                y + 20,
                200,
                18,
                &local_stamp(section.resets_at, v.lang),
                0,
                self.quiet,
                DT_LEFT,
            );
            let value = pct
                .map(|n| format!("{n}%{}", if stale { " *" } else { "" }))
                .unwrap_or_else(|| "—".into());
            self.text(270, y, 70, 34, &value, 2, accent(k, v.dark), DT_RIGHT);
        }
        self.fill(0, 236, 360, 44, self.layer, 1);
        self.text(
            18,
            236,
            190,
            44,
            &format!("{} / {}", page + 1, pages),
            0,
            self.muted,
            DT_LEFT,
        );
        for (a, x, label) in [(Prev, 265, "‹"), (Next, 312, "›")] {
            self.highlight(a, x, 241, 34, 32);
            self.text(x, 241, 34, 32, label, 2, self.fg, DT_CENTER);
        }
    }
    fn settings(&self, v: &View) {
        let l = v.lang;
        self.highlight(Back, 8, 6, 34, 32);
        self.text(8, 6, 34, 32, "\u{e72b}", 3, self.fg, DT_CENTER);
        self.text(
            52,
            0,
            280,
            44,
            l.text("设置", "Settings", "設定"),
            2,
            self.fg,
            DT_LEFT,
        );
        for (i, &k) in v.prefs.panel.rows.iter().enumerate() {
            let y = 48 + 48 * i as i32;
            let pin = k == v.prefs.panel.pinned;
            let on = v.prefs.mask()[k.poll_index()];
            let supported = !pin;
            if supported {
                self.highlight(Switch(k), 6, y, 348, 46)
            }
            self.badge(k, y + 13, v.dark);
            self.text(
                56,
                y + 3,
                230,
                20,
                v.prefs.alias(k, name(k)),
                1,
                self.fg,
                DT_LEFT,
            );
            let note = if pin {
                l.text(
                    "常驻中 · 先切换到其他服务",
                    "Pinned · switch provider first",
                    "固定中 · 先に切り替えてください",
                )
            } else {
                match k {
                    Codex => l.text(
                        "本机 Codex 登录",
                        "Local Codex login",
                        "ローカルの Codex セッション",
                    ),
                    Claude => l.text(
                        "Claude Code 后台 · 自动续期",
                        "Claude Code · auto-renew",
                        "Claude Code · 自動更新",
                    ),
                    Antigravity => l.text(
                        "本机客户端 · Gemini 与 Claude/GPT",
                        "Local Antigravity service",
                        "ローカル · Gemini と Claude/GPT",
                    ),
                }
            };
            self.text(56, y + 22, 232, 20, note, 0, self.quiet, DT_LEFT);
            let track = if on { accent(k, v.dark) } else { self.track };
            self.fill(300, y + 13, 40, 20, track, 10);
            self.fill(
                if on { 322 } else { 304 },
                y + 16,
                14,
                14,
                if supported {
                    if v.dark {
                        0x222222
                    } else {
                        0xffffff
                    }
                } else {
                    self.quiet
                },
                7,
            );
        }
        for (top, first, label, values, sel) in [
            (
                220,
                10,
                l.text("刷新间隔", "Refresh interval", "更新間隔"),
                ["1 min", "5 min", "15 min", "1 h"],
                [60000, 300000, 900000, 3600000]
                    .iter()
                    .position(|n| *n == v.interval),
            ),
            (
                286,
                80,
                l.text("低额度提醒", "Low quota alerts", "残量通知"),
                [l.text("关闭", "Off", "オフ"), "10%", "20%", "30%"],
                Some((v.alert / 10) as usize),
            ),
        ] {
            self.text(16, top - 26, 300, 22, label, 1, self.fg, DT_LEFT);
            self.fill(16, top, 328, 30, self.layer, 6);
            for (i, val) in values.iter().enumerate() {
                let x = 16 + 82 * i as i32;
                if Some(i) == sel {
                    self.fill(x + 2, top + 2, 78, 26, self.track, 5)
                }
                self.highlight(Command(first + i as u16), x + 2, top + 2, 78, 26);
                self.text(x, top, 82, 30, val, 0, self.fg, DT_CENTER);
            }
        }
        self.text(
            16,
            320,
            320,
            22,
            l.text("任务栏位置", "Taskbar position", "タスクバーの位置"),
            1,
            self.fg,
            DT_LEFT,
        );
        self.fill(16, 346, 328, 30, self.layer, 6);
        for (left, x, label) in [
            (true, 16, l.text("左侧", "Left", "左側")),
            (false, 180, l.text("右侧", "Right", "右側")),
        ] {
            if v.left == left {
                self.fill(x + 2, 348, 160, 26, self.track, 5);
            }
            self.highlight(Action::Position(left), x + 2, 348, 160, 26);
            self.text(x, 346, 164, 30, label, 0, self.fg, DT_CENTER);
        }
    }
    fn list(&self, v: &View) {
        let l = v.lang;
        let u = ui();
        let now = SystemTime::now();
        let mut valid = 0;
        for (i, it) in v.items.iter().enumerate() {
            let k = it.key;
            let y = top(v, i);
            let color = accent(k, v.dark);
            let pinned = v.prefs.panel.pinned == k;
            let over = matches!(u.hover,Pin(a)|Handle(a)|Action::Hover(a) if a==k)
                || matches!(u.focus,Pin(a)|Handle(a) if a==k);
            if i > 0 {
                self.fill(
                    52,
                    y,
                    LIST_WIDTH - 64,
                    1,
                    if v.dark { 0x3e3e3e } else { 0xe5e5e5 },
                    0,
                )
            }
            if over || u.pressed == Handle(k) {
                self.fill(
                    6,
                    y + 2,
                    LIST_WIDTH - 12,
                    item_height(it) - 4,
                    self.hover,
                    5,
                )
            }
            if pinned {
                self.fill(3, y + 10, 3, 16, color, 2)
            }
            if over {
                self.highlight(Handle(k), 6, y + 5, 22, 26);
                for col in 0..2 {
                    for row in 0..3 {
                        self.fill(
                            13 + 5 * col,
                            y + 12 + 5 * row,
                            2,
                            2,
                            if over { self.fg } else { self.quiet },
                            1,
                        )
                    }
                }
            }
            self.badge(k, y + 10, v.dark);
            self.text(
                52,
                y + 6,
                176,
                24,
                v.prefs.alias(k, name(k)),
                2,
                self.fg,
                DT_LEFT,
            );
            self.highlight(Pin(k), 266 + EXTRA_WIDTH, y + 4, 82, 28);
            if pinned {
                self.text(
                    262 + EXTRA_WIDTH,
                    y + 4,
                    54,
                    28,
                    l.text("任务栏", "Pinned", "固定"),
                    0,
                    color,
                    DT_RIGHT,
                )
            }
            if pinned || over {
                self.text(
                    316 + EXTRA_WIDTH,
                    y + 4,
                    30,
                    28,
                    if pinned { "\u{e840}" } else { "\u{e718}" },
                    3,
                    if pinned { color } else { self.quiet },
                    DT_CENTER,
                );
            }
            let status = match it.error {
                Some(_) if it.data.is_some() && k != Codex => l.text("快照", "Saved", "記録"),
                Some(_) if k == Antigravity => l.text(
                    "请启动 Antigravity 并登录",
                    "Open Antigravity and sign in",
                    "Antigravity にログインしてください",
                ),
                Some(poller::PollError::RequestFailed) if k == Claude => l.text(
                    "请打开 Claude 桌面版用量页",
                    "Open Claude usage",
                    "Claude 使用状況を開く",
                ),
                Some(poller::PollError::NoCredentials) if k == Claude => l.text(
                    "在 Claude Code 中登录后自动更新",
                    "Sign in to Claude Code",
                    "Claude Code にログインしてください",
                ),
                Some(poller::PollError::NoCredentials) => l.text(
                    "请登录 Codex",
                    "Sign in to Codex",
                    "Codex にログインしてください",
                ),
                Some(poller::PollError::TokenExpired) if k == Claude => l.text(
                    "续期将重试，持续失败请重新登录 Claude Code",
                    "Retrying renewal. Sign in again if needed.",
                    "自動更新を再試行します",
                ),
                Some(poller::PollError::TokenExpired | poller::PollError::AuthRequired) => l.text(
                    "授权失效，请重新登录",
                    "Sign in again",
                    "再ログインが必要です",
                ),
                Some(poller::PollError::RateLimited(_)) => {
                    l.text("限流中", "Rate limited", "利用制限中")
                }
                Some(poller::PollError::NetworkUnavailable) => {
                    l.text("离线", "Offline", "オフライン")
                }
                Some(_) => l.text("读取失败", "Unavailable", "取得失敗"),
                None if it.stale && it.data.is_some() => l.text("缓存", "Cached", "キャッシュ"),
                None if it.busy || it.data.is_none() => l.text("正在读取…", "Checking…", "取得中…"),
                None => "",
            };
            if let Some(data) = &it.data {
                let mut expired = false;
                let bar_x = if k == Antigravity { 166 } else { 86 };
                let bar_w = 240 - bar_x;
                for (j, (title, section, weekly)) in detail_rows(k, data).into_iter().enumerate() {
                    let yy = y + 32 + j as i32 * 20;
                    let reset = section.resets_at;
                    let elapsed = if k == Antigravity {
                        reset.is_some_and(|t| t <= now)
                    } else {
                        data.window_expired(usize::from(weekly), now)
                    };
                    let used = section.percentage.filter(|p| !elapsed && p.is_finite());
                    expired |= elapsed;
                    let time = if elapsed {
                        l.text("待刷新", "Wait", "待機中").to_owned()
                    } else {
                        local_stamp(reset, l)
                    };
                    let remaining =
                        used.map(|p| poller::display_percent(poller::remaining_percentage(p)));
                    let shown = used.map(|p| poller::quota_percent(p, v.prefs.show_used));
                    let fill = match remaining {
                        Some(0..=5) => self.critical,
                        Some(6..=20) => self.warning,
                        _ => color,
                    };
                    self.text(52, yy, bar_x - 56, 20, title, 0, self.muted, DT_LEFT);
                    self.fill(bar_x, yy + 8, bar_w, 4, self.track, 2);
                    if let Some(n) = shown {
                        self.fill(
                            bar_x,
                            yy + 8,
                            (bar_w as f64 * n / 100.).round() as i32,
                            4,
                            if it.stale { self.quiet } else { fill },
                            2,
                        )
                    }
                    self.text(
                        244,
                        yy,
                        46,
                        20,
                        &shown
                            .map(|n| format!("{}%", poller::display_percent(n)))
                            .unwrap_or_else(|| "—".into()),
                        1,
                        if it.stale {
                            self.quiet
                        } else if remaining.is_some_and(|n| n <= 20) {
                            fill
                        } else {
                            self.fg
                        },
                        DT_RIGHT,
                    );
                    self.text(
                        294,
                        yy,
                        LIST_WIDTH - 310,
                        20,
                        &time,
                        0,
                        self.muted,
                        DT_RIGHT,
                    );
                }
                if !expired && !it.stale && it.error.is_none() && !data.cached.contains(&true) {
                    valid += 1
                }
                self.text(234, y + 5, 130, 26, status, 0, self.quiet, DT_LEFT);
                self.text(
                    52,
                    y + item_height(it) - 28,
                    LIST_WIDTH - 68,
                    20,
                    &sample_label(it, data, l),
                    0,
                    self.quiet,
                    DT_LEFT,
                );
            } else {
                let short = match it.error {
                    Some(poller::PollError::NoCredentials) => {
                        l.text("未登录", "Sign in", "未ログイン")
                    }
                    Some(poller::PollError::AuthRequired | poller::PollError::TokenExpired) => {
                        l.text("授权失效", "Expired", "期限切れ")
                    }
                    _ => "",
                };
                self.text(234, y + 6, 130, 24, short, 0, self.warning, DT_LEFT);
                self.text(52, y + 34, 292, 26, status, 0, self.muted, DT_LEFT);
            }
        }
        if let Some(n) = u.target {
            let pos = if v.items.get(n).is_some_and(|it| it.key != v.items[0].key) {
                n + 1
            } else {
                n
            };
            self.fill(12, top(v, pos), LIST_WIDTH - 24, 2, self.fg, 1);
        }
        let y = height(v) - 48;
        self.fill(0, y, LIST_WIDTH, 48, self.layer, 0);
        let msg = if v.items.iter().any(|p| p.busy) {
            l.text("正在刷新…", "Refreshing…", "更新中…").into()
        } else if valid == v.items.len() && !v.items.is_empty() {
            let t = v
                .items
                .iter()
                .map(|i| i.time)
                .min()
                .flatten()
                .and_then(native_interop::system_time_to_local);
            let time = t
                .map(|t| format!("{:02}:{:02}", t.wHour, t.wMinute))
                .unwrap_or_else(|| "—".into());
            format!(
                "{}  ·  {time}",
                l.text("最早采样", "Oldest sample", "最古の取得")
            )
        } else {
            format!(
                "{}/{} {}",
                valid,
                v.items.len(),
                l.text("已更新", "updated", "更新済み")
            )
        };
        let count = extra_rows(v).len();
        let msg = if let Some(item) = v
            .items
            .iter()
            .find(|it| it.error == Some(poller::PollError::NoCredentials))
        {
            format!(
                "{msg}  ·  {} {}",
                v.prefs.alias(item.key, name(item.key)),
                l.text("未登录", "signed out", "未ログイン")
            )
        } else {
            msg
        };
        self.text(
            16,
            y,
            EXTRA_WIDTH + if count > 0 { 150 } else { 250 },
            48,
            &format!("{} · {msg}", quota_label(l, v.prefs.show_used)),
            0,
            self.muted,
            DT_LEFT,
        );
        if count > 0 {
            self.highlight(More, 168 + EXTRA_WIDTH, y + 7, 100, 34);
            self.text(
                168 + EXTRA_WIDTH,
                y + 7,
                100,
                34,
                &format!("{} · {count}", l.text("其他额度", "More", "その他")),
                0,
                self.fg,
                DT_CENTER,
            );
        }
        for (x, a, icon) in [(276, Refresh, "\u{e72c}"), (314, Settings, "\u{e713}")] {
            let x = x + EXTRA_WIDTH;
            self.highlight(a, x, y + 7, 34, 34);
            self.text(x, y + 7, 34, 34, icon, 3, self.fg, DT_CENTER);
        }
    }
}
unsafe fn paint_popup(h: HWND) {
    let mut ps = PAINTSTRUCT::default();
    let dc = BeginPaint(h, &mut ps);
    let mut r = RECT::default();
    let _ = GetClientRect(h, &mut r);
    let mem = CreateCompatibleDC(dc);
    let bmp = CreateCompatibleBitmap(dc, r.right, r.bottom);
    let old = SelectObject(mem, bmp);
    let v = view();
    let c = Canvas::new(mem, v.dark);
    c.fill(0, 0, panel_width(), height(&v), c.bg, 0);
    if let Some(page) = ui().extras {
        c.more(&v, page)
    } else if ui().settings {
        c.settings(&v)
    } else {
        c.list(&v)
    }
    let _ = BitBlt(dc, 0, 0, r.right, r.bottom, mem, 0, 0, SRCCOPY);
    drop(c);
    let _ = SelectObject(mem, old);
    let _ = DeleteObject(bmp);
    let _ = DeleteDC(mem);
    let _ = EndPaint(h, &ps);
}
fn reorder(k: Service, n: usize) {
    sync(ui().anchor, |p| p.reorder(k, n));
    change(|u| u.focus = Handle(k))
}
thread_local! {static RENAME:Cell<Option<(HWND,Service)>>=const{Cell::new(None)};}
unsafe fn start_rename(h: HWND, k: Service, y: i32) {
    use windows::Win32::UI::{
        Controls::{EM_LIMITTEXT, EM_SETSEL},
        Input::KeyboardAndMouse::SetFocus,
    };
    finish_rename(false);
    let v = view();
    let text = native_interop::wide_str(v.prefs.alias(k, name(k)));
    let Ok(edit) = CreateWindowExW(
        WS_EX_CLIENTEDGE,
        w!("EDIT"),
        PCWSTR(text.as_ptr()),
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(ES_AUTOHSCROLL as u32),
        px(48),
        px(y + 5),
        px(214),
        px(26),
        h,
        HMENU::default(),
        HINSTANCE(GetModuleHandleW(PCWSTR::null()).unwrap_or_default().0),
        None,
    ) else {
        return;
    };
    RENAME.with(|r| r.set(Some((edit, k))));
    SendMessageW(
        edit,
        WM_SETFONT,
        WPARAM(GetStockObject(DEFAULT_GUI_FONT).0 as usize),
        LPARAM(1),
    );
    SendMessageW(edit, EM_LIMITTEXT, WPARAM(18), LPARAM(0));
    let _ = SetFocus(edit);
    SendMessageW(edit, EM_SETSEL, WPARAM(0), LPARAM(-1));
}
fn finish_rename(save: bool) {
    let Some((edit, key)) = RENAME.with(|r| r.take()) else {
        return;
    };
    unsafe {
        let mut buf = [0; 40];
        let n = GetWindowTextW(edit, &mut buf);
        let _ = DestroyWindow(edit);
        if save {
            let alias = String::from_utf16_lossy(&buf[..n as usize]);
            sync(ui().anchor, |p| p.rename(key, &alias));
        }
    }
}
pub(super) unsafe fn editor_key(msg: &MSG) -> bool {
    if msg.message != WM_KEYDOWN
        || !matches!(msg.wParam.0, 13 | 27)
        || !RENAME.with(|r| r.get().is_some_and(|(e, _)| e == msg.hwnd))
    {
        return false;
    }
    finish_rename(msg.wParam.0 == 13);
    let _ = windows::Win32::UI::Input::KeyboardAndMouse::SetFocus(ui().popup);
    true
}
unsafe fn context(h: HWND, y: i32) {
    let v = view();
    if ui().settings || ui().extras.is_some() || y < 4 {
        return;
    }
    let i = row_index(&v, y);
    let Some(it) = v.items.get(i) else { return };
    let k = it.key;
    let l = v.lang;
    let pinned = k == v.prefs.panel.pinned;
    let Ok(m) = CreatePopupMenu() else { return };
    for (id, label, ok) in [
        (
            1,
            l.text("在任务栏显示", "Pin to taskbar", "タスクバーに固定"),
            !pinned,
        ),
        (2, l.text("上移", "Move up", "上へ"), i > 0),
        (
            3,
            l.text("下移", "Move down", "下へ"),
            i + 1 < v.items.len(),
        ),
        (5, l.text("重命名…", "Rename…", "名前を変更…"), true),
        (4, l.text("停用", "Disable", "無効"), !pinned),
    ] {
        let text = native_interop::wide_str(label);
        let _ = AppendMenuW(
            m,
            if ok { MF_STRING } else { MF_GRAYED },
            id,
            PCWSTR(text.as_ptr()),
        );
    }
    let mut pt = POINT::default();
    let _ = GetCursorPos(&mut pt);
    let id = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON, pt.x, pt.y, 0, h, None).0;
    let _ = DestroyMenu(m);
    match id {
        1 => perform(Pin(k)),
        2 => reorder(k, i.saturating_sub(1)),
        3 => reorder(k, i + 1),
        4 => perform(Switch(k)),
        5 => start_rename(h, k, top(&v, i)),
        _ => {}
    }
}
unsafe extern "system" fn proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let x = logical(lp.0 as i16 as i32);
    let y = logical((lp.0 >> 16) as i16 as i32);
    let u = ui();
    match msg {
        WM_ERASEBKGND => return LRESULT(1),
        WM_PAINT => paint_popup(h),
        WM_CLOSE => close(),
        WM_ACTIVATE if (wp.0 & 65535) == 0 => {
            if IsWindowVisible(h).as_bool() {
                change(|t| t.dismissed = GetMessageTime() as u32);
                close()
            }
        }
        WM_LBUTTONDOWN => {
            finish_rename(true);
            let a = hit(&view(), x, y);
            change(|t| {
                t.pressed = a;
                t.focus = Action::None;
                t.mouse_y = y;
                t.moved = false;
            });
            if a != Action::None {
                SetCapture(h);
            }
            refresh()
        }
        WM_MOUSEMOVE => {
            let v = view();
            let a = hit(&v, x, y);
            if let Handle(k) = u.pressed {
                if u.moved || (y - u.mouse_y).abs() >= 4 {
                    let target = if (0..panel_width()).contains(&x) && y >= 4 && y < height(&v) - 48
                    {
                        Some(row_index(&v, y))
                    } else {
                        None
                    };
                    change(|t| {
                        t.moved = true;
                        t.target = target.filter(|&n| v.items.get(n).is_some_and(|i| i.key != k));
                    });
                    refresh()
                }
            } else if u.hover != a {
                change(|t| t.hover = a);
                let _ = TrackMouseEvent(&mut TRACKMOUSEEVENT {
                    cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: h,
                    dwHoverTime: 0,
                });
                refresh()
            }
        }
        0x02a3 => {
            change(|t| t.hover = Action::None);
            refresh()
        }
        WM_LBUTTONUP => {
            let v = view();
            let a = hit(&v, x, y);
            cancel();
            if let Handle(k) = u.pressed {
                if u.moved && (0..panel_width()).contains(&x) && y >= 4 && y < height(&v) - 48 {
                    reorder(k, row_index(&v, y))
                }
            } else if a == u.pressed {
                perform(a)
            }
            refresh()
        }
        WM_RBUTTONUP => context(h, y),
        WM_CAPTURECHANGED | WM_CANCELMODE => {
            change(|t| {
                t.pressed = Action::None;
                t.target = None;
                t.moved = false;
            });
            refresh()
        }
        WM_KEYDOWN => match wp.0 {
            27 => {
                if u.pressed != Action::None {
                    cancel();
                    refresh()
                } else if u.settings || u.extras.is_some() {
                    perform(Back)
                } else {
                    close()
                }
            }
            9 => {
                let a = actions(&view());
                let reverse = GetKeyState(VK_SHIFT.0 as i32) < 0;
                let n = a
                    .iter()
                    .position(|&a| a == u.focus)
                    .map(|n| {
                        if reverse {
                            (n + a.len() - 1) % a.len()
                        } else {
                            (n + 1) % a.len()
                        }
                    })
                    .unwrap_or(if reverse { a.len() - 1 } else { 0 });
                change(|t| t.focus = a[n]);
                refresh()
            }
            113 => {
                if let Handle(k) | Pin(k) = u.focus {
                    let v = view();
                    if let Some(i) = v.items.iter().position(|row| row.key == k) {
                        start_rename(h, k, top(&v, i));
                    }
                }
            }
            38 | 40 => {
                if let Handle(k) = u.focus {
                    let v = view();
                    if let Some(i) = v.items.iter().position(|p| p.key == k) {
                        reorder(
                            k,
                            if wp.0 == 38 {
                                i.saturating_sub(1)
                            } else {
                                i + 1
                            },
                        );
                    }
                }
            }
            13 | 32 => perform(u.focus),
            _ => {}
        },
        _ => return DefWindowProcW(h, msg, wp, lp),
    }
    LRESULT(0)
}

#[cfg(test)]
mod layout_tests {
    use super::*;
    #[test]
    fn panel_local_dates_and_sources() {
        let t = SYSTEMTIME {
            wMonth: 12,
            wDay: 20,
            wDayOfWeek: 0,
            wHour: 6,
            wMinute: 5,
            ..Default::default()
        };
        let l = LanguageId::SimplifiedChinese;
        assert_eq!(stamp(t, l).as_deref(), Some("12月20日 周日 06:05"));
        assert_eq!(
            stamp(t, LanguageId::English).as_deref(),
            Some("12/20 Sun 06:05")
        );
        assert_eq!(
            stamp(t, LanguageId::Japanese).as_deref(),
            Some("12月20日 (日) 06:05")
        );
        assert_eq!(local_stamp(None, l), "—");
        let mut it = Item {
            key: Claude,
            data: None,
            time: None,
            busy: false,
            error: None,
            stale: false,
        };
        let mut d = crate::models::UsageData::default();
        assert_eq!(sample_label(&it, &d, l), "Claude Code  ·  —");
        it.key = Codex;
        assert_eq!(sample_label(&it, &d, l), "当前账号  ·  —");
        it.key = Antigravity;
        assert_eq!(sample_label(&it, &d, l), "Antigravity 本机  ·  —");
        it.key = Claude;
        d.observed_at = Some(SystemTime::now());
        it.time = d.observed_at;
        d.cached[0] = true;
        let label = sample_label(&it, &d, l);
        assert!(label.contains("Claude 桌面快照") && label.contains("5h 缓存 —"));
        it.stale = true;
        assert!(sample_label(&it, &d, l).ends_with("缓存"));
    }

    #[test]
    fn native_four_row_layout_draws_each_track_and_fits_labels() {
        let mut d = crate::models::UsageData::default();
        d.session.percentage = Some(50.);
        d.weekly.percentage = Some(25.);
        for title in ["Claude/GPT · 5h", "Claude/GPT · 7d"] {
            d.additional.push((title.to_owned(), d.session.clone()));
        }
        let v = View {
            prefs: Preferences::new(true, true),
            items: vec![Item {
                key: Antigravity,
                data: Some(d),
                time: None,
                busy: false,
                error: None,
                stale: false,
            }],
            dark: true,
            lang: LanguageId::English,
            interval: 60000,
            alert: 0,
            left: false,
        };
        unsafe {
            assert!(hit(&v, LIST_WIDTH - 30, 20) == Pin(Antigravity));
            assert!(hit(&v, LIST_WIDTH - 30, height(&v) - 20) == Settings);
            assert!(hit(&v, LIST_WIDTH - 64, height(&v) - 20) == Refresh);
            let screen = GetDC(HWND::default());
            let dc = CreateCompatibleDC(screen);
            let bitmap = CreateCompatibleBitmap(screen, px(LIST_WIDTH), px(height(&v)));
            let old = SelectObject(dc, bitmap);
            let canvas = Canvas::new(dc, true);
            canvas.list(&v);
            let old_font = SelectObject(dc, canvas.fonts[0]);
            for label in [
                "12月30日 周三 23:59",
                "12/30 Wed 23:59",
                "12月30日 (水) 23:59",
            ] {
                let mut size = SIZE::default();
                let wide = label.encode_utf16().collect::<Vec<_>>();
                assert!(GetTextExtentPoint32W(dc, &wide, &mut size).as_bool());
                assert!(size.cx <= px(LIST_WIDTH - 310), "{label}");
            }
            for (i, (label, _, _)) in detail_rows(Antigravity, v.items[0].data.as_ref().unwrap())
                .into_iter()
                .enumerate()
            {
                let mut size = SIZE::default();
                let wide = label.encode_utf16().collect::<Vec<_>>();
                assert!(GetTextExtentPoint32W(dc, &wide, &mut size).as_bool());
                assert!(size.cx <= px(110), "{label} requires {} pixels", size.cx);
                let y = px(4 + 32 + 20 * i as i32 + 10);
                assert_eq!(
                    GetPixel(dc, px(234), y).0,
                    rgb(canvas.track).to_colorref(),
                    "{label}"
                );
                assert_ne!(GetPixel(dc, px(170), y).0, rgb(canvas.track).to_colorref());
            }
            SelectObject(dc, old_font);
            drop(canvas);
            SelectObject(dc, old);
            let _ = DeleteObject(bitmap);
            let _ = DeleteDC(dc);
            ReleaseDC(HWND::default(), screen);
        }
    }

    #[test]
    fn weekly_height_stays_compact() {
        let mut row = Item {
            key: Antigravity,
            data: Some(Default::default()),
            time: None,
            busy: false,
            error: None,
            stale: false,
        };
        assert_eq!(item_height(&row), 84);
        let data = row.data.as_mut().unwrap();
        data.weekly.percentage = Some(30.);
        assert_eq!(detail_rows(Antigravity, data)[0].0, "Gemini · 7d");
        data.session.percentage = Some(0.);
        assert_eq!(item_height(&row), ITEM);
        let d = row.data.as_mut().unwrap();
        d.additional
            .push(("Claude/GPT · 5h".into(), Default::default()));
        d.additional
            .push(("Claude/GPT · 7d".into(), Default::default()));
        assert_eq!(item_height(&row), 144);
        assert_eq!(
            [name(Codex), name(Claude), name(Antigravity)],
            ["GPT", "Claude", "Antigravity"]
        );
        row.data = None;
        assert_eq!(item_height(&row), 62);
    }
}
