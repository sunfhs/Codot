use crate::native_interop::Color;

pub const SIZE: i32 = 16;
pub const RIGHT_MARGIN: i32 = 5;

pub fn codex_color(is_dark: bool) -> Color {
    Color::from_hex(if is_dark { "#34D399" } else { "#0F8F70" })
}

// Reuse the original project artwork. Each icon handle lives for the process lifetime.
pub fn draw_badge(
    dc: windows::Win32::Graphics::Gdi::HDC,
    x: i32,
    y: i32,
    size: i32,
    claude: bool,
) -> bool {
    use std::sync::OnceLock;
    use windows::Win32::Graphics::Gdi::HBRUSH;
    use windows::Win32::UI::WindowsAndMessaging::*;
    static GPT: OnceLock<isize> = OnceLock::new();
    static CLAUDE: OnceLock<isize> = OnceLock::new();
    let (cache, bytes): (_, &[u8]) = if claude {
        (&CLAUDE, include_bytes!("icons/providers/claude.png"))
    } else {
        (&GPT, include_bytes!("icons/providers/openai.png"))
    };
    let ptr = *cache.get_or_init(|| unsafe {
        CreateIconFromResourceEx(bytes, true, 0x30000, 64, 64, LR_DEFAULTCOLOR)
            .map(|i| i.0 as isize)
            .unwrap_or_default()
    });
    ptr != 0
        && unsafe {
            DrawIconEx(
                dc,
                x,
                y,
                HICON(ptr as *mut _),
                size,
                size,
                0,
                HBRUSH::default(),
                DI_NORMAL,
            )
            .is_ok()
        }
}
