// Guard against reintroducing the previous inference and CLI fallback paths.
// This is a source regression check, not a substitute for network tests.
#[test]
fn quota_polling_is_read_only() {
    for source in [
        include_str!("../src/poller.rs"),
        include_str!("../src/desktop.rs"),
        include_str!("../src/anti_local.rs"),
        include_str!("../src/provider_poll.rs"),
    ] {
        for forbidden in [
            "Command::",
            "std::process::Command",
            "/v1/messages",
            "/v1/responses",
            "cli_refresh_",
            "daily-cloudcode-pa",
            "sandbox.googleapis.com",
            "cloudcode-pa.googleapis.com",
            "CredReadW",
            "PrintWindow(",
            "BitBlt(",
            "GetPixel(",
            "Windows.Media.Ocr",
        ] {
            assert!(
                !source.contains(forbidden),
                "unexpected poller dependency: {forbidden}"
            );
        }
    }
}

#[test]
fn renewal_uses_only_noninteractive_auth_status() {
    let code = include_str!("../src/claude_auth.rs");
    assert_eq!(code.matches("Command::new").count(), 1);
    assert!(code.contains(r#".args(["auth", "status", "--text"])"#));
    assert!(!code.contains(".arg("));
    for prohibited in [
        "auth login",
        "auth logout",
        "refresh_token",
        "access_token",
        "https://",
        "claude -p",
    ] {
        assert!(!code.contains(prohibited));
    }
}
