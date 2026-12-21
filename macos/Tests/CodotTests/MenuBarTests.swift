import AppKit
let savedLanguage = LanguageMode.current
let savedOverride = ProcessInfo.processInfo.environment["CODEX_VISUAL_LANGUAGE"]
unsetenv("CODEX_VISUAL_LANGUAGE")
precondition(LanguageMode.fromLocale("ja-JP") == .japanese)
precondition(LanguageMode.fromLocale("zh-Hans") == .chinese)
precondition(LanguageMode.fromLocale("en-US") == .english)
for (mode, refresh) in [(LanguageMode.chinese, "立即刷新"), (.japanese, "今すぐ更新"), (.english, "Refresh Now")] {
    LanguageMode.current = mode
    precondition(LanguageMode.current == mode, "The language selection must persist")
    precondition(AppStrings.refreshNow == refresh, "The menu must use the selected language")
    precondition(AppStrings.dateLocale.language.languageCode?.identifier == (mode == .japanese ? "ja" : mode == .chinese ? "zh" : "en"), "Date formatting must follow the selected language")
}
LanguageMode.current = savedLanguage
if let savedOverride { setenv("CODEX_VISUAL_LANGUAGE", savedOverride, 1) }
func testTwoRowsFitStandardMenuBarHeight() {
    let image = QuotaStatusImage.make(
        fiveHour: 55, weekly: 93,
        fiveHourReset: .distantFuture, weeklyReset: .distantFuture
    )
    precondition(image.size.height == 22, "Two rows must fit 22 points without scaling")
}

func testReturnedFiveHourWindowIsVisibleForAnyPlan() {
    let window = QuotaWindow(usedPercent: 45, windowMinutes: 300,
                             resetAfterSeconds: nil, resetAt: Date.distantFuture.timeIntervalSince1970)
    let event = RateLimitEvent(type: "codex.rate_limits", planType: "pro",
        rateLimits: RateLimits(limitID: "codex", allowed: true, limitReached: false,
                               primary: window, secondary: nil))
    precondition(event.fiveHourQuota?.remainingPercent == 55, "Do not hide returned windows by plan")
}
testTwoRowsFitStandardMenuBarHeight()
testReturnedFiveHourWindowIsVisibleForAnyPlan()
let shortOnly: [String: Any] = ["result": ["rateLimitsByLimitId": ["codex": [
    "primary": ["usedPercent": 45, "windowDurationMins": 300, "resetsAt": 4102444800],
    "secondary": NSNull()
]]]]
precondition(CodexAppServerExchange.decodeSnapshot(from: shortOnly)?.event.rateLimits.fiveHour?.remainingPercent == 55,
             "A missing weekly window must not discard the current account reading")
let empty: [String: Any] = ["result": ["rateLimitsByLimitId": ["codex": [
    "primary": NSNull(), "secondary": NSNull()
]]]]
precondition(CodexAppServerExchange.decodeSnapshot(from: empty) != nil,
             "Missing windows must not fall back to another session")
let expired = QuotaWindow(usedPercent: 45, windowMinutes: 300, resetAfterSeconds: nil, resetAt: 1)
precondition(expired.remainingPercent == 55, "An old reset time must never fabricate 100 percent")
let snapshot = CodexAppServerExchange.decodeSnapshot(from: shortOnly)!
precondition(QuotaStatusImage.currentWindow(snapshot.event.fiveHourQuota, snapshot: snapshot)?.remainingPercent == 55)
precondition(QuotaStatusImage.currentWindow(snapshot.event.fiveHourQuota, snapshot: snapshot.historicalCopy) == nil)
precondition(QuotaStatusImage.currentWindow(expired, snapshot: snapshot) == nil)
precondition(QuotaStatusImage.currentWindow(nil, snapshot: snapshot) == nil)
precondition(QuotaStatusImage.resetText(for: nil, weekly: false) == "--")
precondition(QuotaStatusImage.resetText(for: expired.resetDate, weekly: true) == "--")
let originalZone = ProcessInfo.processInfo.environment["TZ"]
setenv("TZ", "Asia/Tokyo", 1)
NSTimeZone.resetSystemTimeZone()
let reset = Date(timeIntervalSince1970: 4102444800)
precondition(QuotaStatusImage.resetText(for: reset, weekly: false) == "09:00")
precondition(QuotaStatusImage.resetText(for: reset, weekly: true) == "01/01")
setenv("TZ", "America/Los_Angeles", 1)
NSTimeZone.resetSystemTimeZone()
precondition(QuotaStatusImage.resetText(for: reset, weekly: false) == "16:00")
precondition(QuotaStatusImage.resetText(for: reset, weekly: true) == "12/31")
if let originalZone { setenv("TZ", originalZone, 1) } else { unsetenv("TZ") }
NSTimeZone.resetSystemTimeZone()

let image = QuotaStatusImage.make(fiveHour: 55, weekly: 93, fiveHourReset: reset, weeklyReset: reset)
var labelBrightness: [CGFloat] = []
for name in [NSAppearance.Name.aqua, .darkAqua] {
    NSAppearance(named: name)!.performAsCurrentDrawingAppearance {
        let bitmap = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: 332, pixelsHigh: 44,
                                      bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true,
                                      isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
        NSGraphicsContext.saveGraphicsState()
        NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: bitmap)
        NSGraphicsContext.current!.cgContext.scaleBy(x: 2, y: 2)
        image.draw(in: NSRect(origin: .zero, size: image.size))
        NSGraphicsContext.restoreGraphicsState()
        var brightness: CGFloat = 0
        var count: CGFloat = 0
        for x in 0..<40 {
            for y in 0..<bitmap.pixelsHigh {
                let color = bitmap.colorAt(x: x, y: y)!.usingColorSpace(.deviceRGB)!
                if color.alphaComponent > 0.5 {
                    brightness += color.redComponent
                    count += 1
                }
            }
        }
        precondition(count > 0, "Both row labels must be visible")
        labelBrightness.append(brightness / count)
        try! bitmap.representation(using: .png, properties: [:])!
            .write(to: URL(fileURLWithPath: ".build/menubar-tests/\(name.rawValue).png"))
        let missing = QuotaStatusImage.make(fiveHour: nil, weekly: nil, fiveHourReset: nil, weeklyReset: nil)
        precondition(missing.size == image.size)
    }
}
precondition(labelBrightness[1] > labelBrightness[0] + 0.5, "The same image must adapt its text to light and dark appearances")
print("Menu bar tests passed.")

for (raw, used) in [(0.0, 0), (0.4, 1), (30, 30), (99.6, 99), (100, 100)] {
    let window = QuotaWindow(usedPercent: raw, windowMinutes: 300, resetAfterSeconds: nil, resetAt: nil)
    var settings = PanelSettings()
    precondition(settings.percent(window) == "\(100 - used)%")
    settings.used = true
    precondition(settings.percent(window) == "\(used)%")
    precondition(settings.percent(nil) == "—" && settings.percent(expired) == "—")
}
let buckets: [String: Any] = ["result": ["rateLimitsByLimitId": [
    "codex": ["primary": ["usedPercent": 0.4, "windowDurationMins": 300],
              "secondary": ["usedPercent": 10, "windowDurationMins": 1440]],
    "model": ["primary": ["usedPercent": 80, "windowDurationMins": 10080]]]]]
let multi = CodexAppServerExchange.decodeSnapshot(from: buckets)!
precondition(multi.event.fiveHourQuota?.usedPercent == 0.4 && multi.event.fiveHourQuota?.resetDate == nil)
precondition(multi.event.rateLimits.weekly == nil && multi.additional["model · 7d"]?.remainingPercent == 20)
let claude = ClaudeProvider.parse([
    "five_hour": ["utilization": 100], "seven_day": ["utilization": 71],
    "seven_day_opus": ["utilization": 40],
    "limits": [["kind": "session", "group": "weekly", "percent": 88],
               ["kind": "session", "percent": 0.4],
               ["kind": "weekly_all", "percent": 68, "resets_at": "2099-01-01T00:00:00.123Z"]]
])!
precondition(claude.event.fiveHourQuota?.usedPercent == 0.4)
precondition(claude.event.rateLimits.weekly?.resetDate != nil && claude.event.rateLimits.weekly?.remainingPercent == 32)
precondition(claude.additional["opus · 7d"]?.remainingPercent == 60)
precondition(ClaudeProvider.parse(["seven_day": ["utilization": true]]) == nil)
precondition(ClaudeProvider.parse(["limits": [["kind": "weekly_all", "percent": 101]]]) == nil)
let usageText = ClaudeCLI.clean("Current session\u{1b}[2C0% used\nCurrent week (all models) 7% used\nCurrent week (Sonnet only) 9% used")
precondition(ClaudeCLI.parseUsage(usageText)?.event.rateLimits.weekly?.remainingPercent == 93)
precondition(ClaudeCLI.parseUsage("current session current week (all models) 12% used") == nil)
precondition(ClaudeCLI.parseUsage("current session 101% used current week (all models) 12% used") == nil)
precondition(ClaudeCLI.parseUsage("current session 55% used current week (opus) 12% used") == nil)
let cliClock = ISO8601DateFormatter().date(from: "2026-12-21T06:39:00Z")!
let liveFormat = ClaudeCLI.parseUsage("currentsession █ 12%used resets6:40pm(asia/tokyo) currentweek(allmodels) 11%used resetsdec26at10pm(asia/tokyo)", now: cliClock)
precondition(liveFormat?.event.fiveHourQuota?.resetDate == ISO8601DateFormatter().date(from: "2026-12-21T09:40:00Z"))
precondition(liveFormat?.event.rateLimits.weekly?.resetDate == ISO8601DateFormatter().date(from: "2026-12-26T13:00:00Z"))
precondition(liveFormat?.isHistorical == false)
var cliState = PollState()
cliState.snapshot = ClaudeCLI.parseUsage(usageText)
precondition(!cliState.updateDesktop(nil, automatic: true, missing: .denied))
precondition(cliState.snapshot?.event.rateLimits.weekly?.remainingPercent == 93)
precondition(!cliState.updateDesktop(nil, automatic: true, missing: .expired))
precondition(cliState.updateDesktop(nil, automatic: true, missing: .noDesktop))
precondition(cliState.snapshot == nil)
let weekOnly = ClaudeProvider.parse(["seven_day": ["utilization": 0]])!
precondition(weekOnly.event.fiveHourQuota == nil && weekOnly.event.rateLimits.weekly?.remainingPercent == 100)
let now = Date(timeIntervalSince1970: 0)
precondition(ClaudeProvider.delay("0") == 300 && ClaudeProvider.delay("72") == 72)
precondition(ClaudeProvider.delay("Thu, 01 Jan 1970 00:01:00 GMT", now: now) == 60)
var poll = PollState()
let ticket = poll.begin(at: now, manual: false)!
precondition(poll.begin(at: now, manual: true) == nil)
poll.invalidate()
poll.finish(.success(multi), ticket: ticket, at: now, interval: 15)
precondition(poll.snapshot == nil)
let current = poll.begin(at: now, manual: true)!
poll.finish(.failure(.limited(500)), ticket: current, at: now, interval: 300)
precondition(poll.begin(at: now.addingTimeInterval(499), manual: true) == nil)
precondition(poll.begin(at: now.addingTimeInterval(500), manual: true) != nil)
poll.finish(.success(multi), ticket: current, at: Date(), interval: 15)
poll.finish(.failure(.unavailable), ticket: current, at: Date(), interval: 15)
precondition(poll.snapshot?.isHistorical == true)
poll.finish(.failure(.login), ticket: current, at: Date(), interval: 15)
precondition(poll.snapshot == nil)
let suite = "codot.test." + UUID().uuidString
let testDefaults = UserDefaults(suiteName: suite)!
var panel = PanelSettings()
panel.enabled.insert(.claude)
panel.pinned = .claude
panel.move(.claude, to: 0)
panel.rename(.gpt, to: "  Work  ")
panel.scale = 65
panel.used = true
panel.save(testDefaults)
precondition(PanelSettings.load(testDefaults) == panel && panel.name(.gpt) == "Work")
panel.rename(.gpt, to: " ")
precondition(panel.name(.gpt) == "GPT" && panel.order.first == .claude && panel.pinned == .claude)
testDefaults.set(Data([0]), forKey: PanelSettings.key)
precondition(PanelSettings.load(testDefaults) == PanelSettings())
testDefaults.removePersistentDomain(forName: suite)
for scale in stride(from: 50, through: 100, by: 5) {
    for single in [true, false] {
        let sample = QuotaStatusImage.make(fiveHour: 100, weekly: 0, fiveHourReset: reset, weeklyReset: reset,
                                           used: true, scale: CGFloat(scale) / 100, dark: true, weeklyOnly: single)
        precondition(sample.size.height == 22 && sample.tiffRepresentation != nil)
    }
}
print("Provider, settings, Claude CLI, scaling and scheduling tests passed.")

actor FixtureReader: UsageProvider {
    let result: Result<QuotaSnapshot, ServiceError>
    private(set) var calls = 0
    init(_ result: Result<QuotaSnapshot, ServiceError>) { self.result = result }
    func read(manual: Bool, authorize: Bool) async throws -> QuotaSnapshot {
        calls += 1
        try await Task.sleep(for: .milliseconds(50))
        return try result.get()
    }
}

extension AppDelegate {
    func testPanel() {
        let original = UserDefaults.standard.data(forKey: PanelSettings.key)
        defer { UserDefaults.standard.set(original, forKey: PanelSettings.key) }
        settings = PanelSettings()
        settings.enabled = [.gpt, .claude, .anti]
        let gpt = FixtureReader(.success(multi))
        let failed = FixtureReader(.failure(.login))
        let weekly = FixtureReader(.success(weekOnly))
        providers = [.gpt: gpt, .claude: failed, .anti: weekly]
        applicationDidFinishLaunching(Notification(name: NSApplication.didFinishLaunchingNotification))
        timer?.invalidate()
        refresh(self)
        let deadline = Date().addingTimeInterval(3)
        while states.values.contains(where: { $0.busy }) && Date() < deadline {
            RunLoop.current.run(until: Date().addingTimeInterval(0.02))
        }
        precondition(states[.gpt]?.snapshot != nil && states[.claude]?.failure != nil && states[.anti]?.snapshot != nil)
        precondition(statusItem.isVisible && statusItem.menu === menu)
        for _ in 0..<3 {
            let cancel = Timer(timeInterval: 0.15, repeats: false) { [weak self] _ in
                MainActor.assumeIsolated { self?.menu.cancelTracking() }
            }
            RunLoop.main.add(cancel, forMode: .eventTracking)
            menu.popUp(positioning: nil, at: NSPoint(x: 200, y: 550), in: nil)
            precondition(!cancel.isValid)
        }
        let width = statusItem.length
        let buttons = overviewView.subviews.compactMap { $0 as? ActionButton }
        buttons[1].performClick(nil)
        precondition(settings.pinned == .claude && statusItem.length == width && statusItem.button?.accessibilityLabel()?.contains("—") == true)
        overviewView.change?(.claude, 0)
        precondition(settings.order.first == .claude && settings.pinned == .claude)
        appearanceItem.submenu!.performActionForItem(at: 1)
        precondition(settings.used)
        appearanceItem.submenu!.items.last!.submenu!.performActionForItem(at: 0)
        precondition(settings.scale == 50)
        for mode in [LanguageMode.chinese, .japanese, .english] {
            setLanguageMode(mode)
            precondition(overviewView.frame.height > 200)
            precondition(uninstallItem.title == AppStrings.uninstall && quitItem.title == AppStrings.quit)
            precondition(windowUninstallButton.title == AppStrings.uninstall)
            precondition(statusItem.button?.toolTip == nil)
            precondition(statusItem.button?.accessibilityLabel()?.hasPrefix("Codot · ") == true)
            let titles = menu.items.map(\.title).joined(separator: " ")
            for old in ["CodexVisual", "CodexQuotaBar", "额度可视化"] {
                precondition(!titles.contains(old))
            }
        }
        setLanguageMode(savedLanguage)
        for _ in 0..<10 {
            showControlWindow()
            precondition(controlWindow?.isVisible == true)
            controlWindow?.close()
        }
        for reader in [gpt, failed, weekly] {
            let checked = DispatchSemaphore(value: 0)
            Task.detached {
                let count = await reader.calls
                precondition(count == 1)
                checked.signal()
            }
            precondition(checked.wait(timeout: .now() + 2) == .success)
        }
        NSStatusBar.system.removeStatusItem(statusItem)
        print("Native panel interactions and three concurrent fixtures passed.")
    }
}
func testAntigravity() {
    let paid = #"""
    {"response":{"groups":[{"buckets":[
        {"bucketId":"3p-weekly","remainingFraction":0},
        {"bucketId":"3p-5h","remainingFraction":1}]},
        {"buckets":[{"bucketId":"gemini-weekly","remainingFraction":0.125},
        {"bucketId":"gemini-5h","remainingFraction":0.82,"resetTime":"2099-01-01T00:00:00.123Z"}]}]}}
    """#
    let sample = AntigravityProvider.parse(Data(paid.utf8))!
    precondition(!sample.isHistorical && sample.event.rateLimits.weekly?.usedPercent == 87.5)
    precondition(sample.event.rateLimits.fiveHour?.remainingPercent == 82 && sample.event.rateLimits.fiveHour?.resetDate != nil)
    precondition(sample.additional["Claude/GPT · 7d"]?.remainingPercent == 0)
    precondition(sample.additional["Claude/GPT · 5h"]?.remainingPercent == 100 && sample.additional["Claude/GPT · 5h"]?.resetDate == nil)
    let free = #"{"groups":[{"displayName":"Gemini","buckets":[{"bucketId":"weekly","remainingFraction":1}]}]}"#
    let week = AntigravityProvider.parse(Data(free.utf8))?.event.rateLimits
    precondition(week?.fiveHour == nil && week?.weekly?.remainingPercent == 100)
    for bad in ["true", "null", "-1", "1.1", #"0,"disabled":true"#] {
        precondition(AntigravityProvider.parse(Data(free.replacingOccurrences(of: "Fraction\":1", with: "Fraction\":" + bad).utf8)) == nil)
    }
    var state = PollState()
    state.snapshot = sample
    state.finish(.failure(.antiOffline), ticket: state.generation, at: Date(), interval: 60)
    precondition(state.snapshot == nil)
    print("Antigravity quota fixtures passed.")
}
testAntigravity()

if CommandLine.arguments.contains("--panel") || CommandLine.arguments.contains("--names") {
    NSApplication.shared.setActivationPolicy(.accessory)
    let view = QuotaOverviewView()
    for plan in ["plus", "pro", "free", "team", "unknown", nil] {
        var state = PollState()
        let event = RateLimitEvent(type: "codex.rate_limits", planType: plan, rateLimits: multi.event.rateLimits)
        state.snapshot = QuotaSnapshot(event: event, logDate: Date(), readDate: Date(), source: .codexAccount)
        var config = PanelSettings()
        for name in ["GPT", "主号", "Work Plus"] {
            if name != "GPT" { config.rename(.gpt, to: name) }
            view.render(config, [.gpt: state], formatter: DateFormatter())
            let header = view.subviews.compactMap { $0 as? NSTextField }.first { $0.stringValue.hasPrefix("≡") }
            precondition(header?.stringValue == "≡   " + name && header?.toolTip == header?.stringValue)
        }
    }
    print("Service names without plan suffixes passed.")
}
if CommandLine.arguments.contains("--panel") {
    AppDelegate().testPanel()
}

func testDesktopHistory() throws {
    let folder = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
    try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: false)
    defer { try? FileManager.default.removeItem(at: folder) }
    let profile = folder.appendingPathComponent("config.json")
    let history = folder.appendingPathComponent("plan-usage-history.json")
    let clock = Date()
    let ms = Int(clock.timeIntervalSince1970 * 1000)
    try Data(#"{"lastKnownAccountUuid":"account","lastActiveOrgUuid":"selected"}"#.utf8).write(to: profile)
    try Data("""
    {"version":2,"samples":[
        {"t":\(ms),"org":"another","u":{"fh":99}},
        {"t":\(ms - 1000),"org":"selected","u":{"fh":0,"sd":84,"sn":0.4}},
        {"t":\(ms - 2000),"org":"selected","u":{"fh":71}}
    ]}
    """.utf8).write(to: history)
    let fresh = try ClaudeDesktop.read(from: folder)
    precondition(fresh.isHistorical && fresh.freshDesktop)
    precondition(fresh.event.fiveHourQuota?.remainingPercent == 100 && fresh.event.fiveHourQuota?.resetDate == nil)
    precondition(fresh.event.rateLimits.weekly?.remainingPercent == 16 && fresh.additional["sonnet · 7d"]?.usedPercent == 0.4)
    precondition(QuotaStatusImage.currentWindow(fresh.event.fiveHourQuota, snapshot: fresh) != nil)
    precondition((try? ClaudeDesktop.read(from: folder, now: clock.addingTimeInterval(86400))) == nil)
    precondition((try? ClaudeDesktop.read(from: folder, now: clock.addingTimeInterval(-10))) == nil)
    try Data("""
    {"version":2,"samples":[{"t":\(ms - 700000),"org":"selected","u":{"sd":71}}]}
    """.utf8).write(to: history, options: .atomic)
    let old = try ClaudeDesktop.read(from: folder)
    var state = PollState()
    precondition(state.updateDesktop(old, automatic: true))
    precondition(!state.updateDesktop(old, automatic: true))
    precondition(state.updateDesktop(fresh, automatic: true) && state.snapshot?.freshDesktop == true)
    precondition(state.updateDesktop(nil, automatic: true) && state.snapshot == nil)
    precondition(!state.updateDesktop(fresh, automatic: false))
    precondition(state.updateDesktop(nil, automatic: true, missing: .denied) && state.canAuthorizeClaude)
    precondition(state.updateDesktop(fresh, automatic: true, missing: .denied))
    precondition(state.snapshot?.source == .claudeDesktop && state.failure == nil && state.canAuthorizeClaude)
    precondition(!state.updateDesktop(fresh, automatic: true, missing: .denied))
    precondition(state.updateDesktop(nil, automatic: true, missing: .denied) && state.snapshot == nil)
    precondition(state.updateDesktop(nil, automatic: true) && !state.canAuthorizeClaude)
    state.snapshot = claude
    precondition(state.updateDesktop(old, automatic: true, missing: .expired))
    precondition(state.snapshot?.source == .claudeDesktop && state.failure == nil)
    precondition(!state.updateDesktop(old, automatic: true, missing: .expired))
    precondition(state.updateDesktop(fresh, automatic: true, missing: .expired))
    precondition(state.updateDesktop(nil, automatic: true, missing: .expired))
    precondition(state.snapshot == nil && state.failure == .expired)
    precondition(!state.updateDesktop(nil, automatic: true, missing: .expired))
    precondition(old.event.fiveHourQuota == nil && old.event.rateLimits.weekly?.remainingPercent == 29)
    precondition(QuotaStatusImage.currentWindow(old.event.rateLimits.weekly, snapshot: old) == nil)
    try Data(#"{"lastKnownAccountUuid":"account","lastActiveOrgUuid":"different"}"#.utf8).write(to: profile)
    precondition((try? ClaudeDesktop.read(from: folder)) == nil)
    try Data("{}".utf8).write(to: profile)
    precondition((try? ClaudeDesktop.read(from: folder)) == nil)
    print("Claude Desktop history tests passed.")
}
try testDesktopHistory()

func testBrandAndOwnership() throws {
    let domain = "codot.test." + UUID().uuidString
    let prefs = UserDefaults(suiteName: domain)!
    defer { prefs.removePersistentDomain(forName: domain) }
    prefs.set("ja", forKey: LanguageMode.defaultsKey)
    Installation.migrate(prefs, legacy: ["languageMode": "en", "refreshMode": "manual",
        "menuBarTextColor.bar": "blue", "unrelated": true, PanelSettings.key: Data([1])])
    precondition(prefs.string(forKey: "languageMode") == "ja")
    precondition(prefs.string(forKey: "refreshMode") == "manual")
    precondition(prefs.string(forKey: "menuBarTextColor.bar") == "blue")
    precondition(prefs.object(forKey: "unrelated") == nil && prefs.data(forKey: PanelSettings.key) == Data([1]))
    prefs.removeObject(forKey: "refreshMode")
    Installation.migrate(prefs, legacy: ["refreshMode": "manual"])
    precondition(prefs.object(forKey: "refreshMode") == nil)

    let original = LanguageMode.current
    defer { LanguageMode.current = original }
    for language in [LanguageMode.chinese, .english, .japanese] {
        LanguageMode.current = language
        for text in [AppStrings.controlWindowTitle, AppStrings.quit, AppStrings.uninstall, AppStrings.uninstallTitle,
                     AppStrings.uninstallMessage, AppStrings.uninstallDone] {
            precondition(text.contains("Codot") && !text.contains("Codex") && !text.contains("额度可视化"))
        }
    }
    let files = FileManager.default
    let root = files.temporaryDirectory.resolvingSymlinksInPath().appendingPathComponent(UUID().uuidString)
    try files.createDirectory(at: root, withIntermediateDirectories: false)
    defer { try? files.removeItem(at: root) }
    let template = URL(fileURLWithPath: "Resources/com.sunfhs.Codot.plist")
    let agent = root.appendingPathComponent(template.lastPathComponent)
    try files.copyItem(at: template, to: agent)
    precondition(Installation.ownsAgent(agent, template: template))
    try Data("independent".utf8).write(to: agent)
    precondition(!Installation.ownsAgent(agent, template: template))
    try files.removeItem(at: agent)
    try files.createSymbolicLink(at: agent, withDestinationURL: template)
    precondition(!Installation.ownsAgent(agent, template: template))
    let app = root.appendingPathComponent("Codot.app")
    try files.copyItem(at: URL(fileURLWithPath: "build/Codot.app"), to: app)
    precondition(!Installation.matchesRunningApp(app), "Another executable must not uninstall Codot")
    for name in ["CodexVisual.app", "CodexQuotaBar.app", "Codex Visual.app"] {
        precondition(!Installation.matchesRunningApp(root.appendingPathComponent(name)))
    }
    print("Codot localization, migration and ownership checks passed.")
}
try testBrandAndOwnership()
