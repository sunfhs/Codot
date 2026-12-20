import Foundation
import Security
import LocalAuthentication

enum Service: String, Codable, CaseIterable, Sendable {
    case gpt = "GPT", claude = "Claude", anti = "Antigravity"
}

struct PanelSettings: Codable, Equatable {
    static let key = "codot.panel.v2"
    var order = Service.allCases
    var enabled: Set<Service> = [.gpt]
    var pinned = Service.gpt
    var names: [Service: String] = [:]
    var scale = 100
    var used = false
    var dark = false

    static func load(_ defaults: UserDefaults = .standard) -> Self {
        guard let data = defaults.data(forKey: key),
              let state = try? JSONDecoder().decode(Self.self, from: data),
              state.order.count == Service.allCases.count, Set(state.order) == Set(Service.allCases),
              state.enabled.contains(state.pinned),
              (50...100).contains(state.scale), state.scale % 5 == 0 else { return Self() }
        return state
    }

    func save(_ defaults: UserDefaults = .standard) {
        defaults.set(try? JSONEncoder().encode(self), forKey: Self.key)
    }

    func name(_ service: Service) -> String { names[service] ?? service.rawValue }

    mutating func rename(_ service: Service, to text: String) {
        let name = text.trimmingCharacters(in: .whitespacesAndNewlines)
        names[service] = name.isEmpty ? nil : String(name.prefix(32))
    }

    mutating func move(_ service: Service, to index: Int) {
        guard order.indices.contains(index), let from = order.firstIndex(of: service) else { return }
        order.insert(order.remove(at: from), at: index)
    }
}

enum ServiceError: Error, Sendable, Equatable {
    case antiOffline, antiUnavailable
    case noDesktop, login, unavailable, denied, expired, missingCLI, limited(TimeInterval)
    var needsLogin: Bool {
        switch self {
        case .expired, .missingCLI, .denied: return true
        default: return false
        }
    }
    func reason(_ service: Service) -> String {
        let t = AppStrings.text
        switch self {
        case .antiOffline: return t("请打开 Antigravity，未能验证本机连接", "Open Antigravity to verify the local connection", "Antigravity を開いてローカル接続を確認")
        case .antiUnavailable: return t("请在 Antigravity 中检查额度", "Check usage in Antigravity", "Antigravity で利用状況を確認")
        case .noDesktop: return t("请在 Claude 桌面版打开用量页，或登录 Claude Code",
                                  "Open Usage in Claude Desktop or sign in to Claude Code",
                                  "Claude の使用状況を開くか Claude Code にログイン")
        case .login: return service == .claude
            ? t("请在 Claude Code 登录", "Sign in to Claude Code", "Claude Code にログインしてください")
            : t("请检查 Codex 登录", "Check Codex login", "Codex のログインを確認")
        case .denied: return t("请点「立即刷新」授权钥匙串", "Choose Refresh Now to allow Keychain access", "「今すぐ更新」でキーチェーンを許可")
        case .expired: return t("请打开 Claude Code 或在 Claude 桌面版打开用量页", "Open Claude Code or Usage in Claude Desktop", "Claude Code または Claude の使用状況を開いてください")
        case .missingCLI: return t("找不到已签名的 CLI", "Signed CLI missing", "署名済み CLI がありません")
        case .limited: return t("限流，稍后重试", "Rate limited", "レート制限")
        case .unavailable: return t("暂时无法读取额度", "Usage unavailable", "利用状況を取得できません")
        }
    }
}

struct PollState {
    var generation = 0
    var busy = false
    var next = Date.distantPast
    var blocked = Date.distantPast
    var snapshot: QuotaSnapshot?
    var failure: ServiceError?

    mutating func begin(at now: Date, manual: Bool) -> Int? {
        guard !busy, now >= blocked, manual || now >= next else { return nil }
        busy = true
        return generation
    }

    var canAuthorizeClaude: Bool {
        if case .denied = failure { return true }
        return snapshot?.source == .claudeDesktop
    }

    mutating func updateDesktop(_ sample: QuotaSnapshot?, automatic: Bool, missing: ServiceError = .noDesktop) -> Bool {
        if let sample {
            if snapshot?.source == .claudeDesktop && snapshot?.logDate == sample.logDate { return false }
            guard automatic || snapshot != nil else { return false }
            snapshot = automatic ? sample : nil
            failure = nil
        } else {
            if snapshot == nil && failure == missing { return false }
            snapshot = nil
            failure = missing
        }
        return true
    }

    mutating func invalidate() {
        generation += 1
        snapshot = nil
        failure = nil
        next = .distantPast
    }

    mutating func finish(_ result: Result<QuotaSnapshot, ServiceError>, ticket: Int, at now: Date, interval: TimeInterval) {
        busy = false
        if case .failure(.limited(let delay)) = result { blocked = now.addingTimeInterval(delay) }
        guard ticket == generation else { return }
        next = now.addingTimeInterval(interval)
        switch result {
        case .success(let value):
            snapshot = value
            failure = nil
        case .failure(let error):
            failure = error
            if case .unavailable = error, let old = snapshot, now.timeIntervalSince(old.logDate) < 600 {
                snapshot = old.historicalCopy
            } else {
                snapshot = nil
            }
        }
    }
}

protocol UsageProvider: Sendable {
    func read(manual: Bool, authorize: Bool) async throws -> QuotaSnapshot
}

extension QuotaReader: UsageProvider {
    func read(manual: Bool, authorize: Bool) async throws -> QuotaSnapshot {
        try readLatest(allowCache: !manual)
    }
}

final class NoRedirect: NSObject, URLSessionTaskDelegate {
    func urlSession(_ session: URLSession, task: URLSessionTask, willPerformHTTPRedirection response: HTTPURLResponse,
                    newRequest request: URLRequest, completionHandler: @escaping @Sendable (URLRequest?) -> Void) {
        completionHandler(nil)
    }
}

struct ClaudeProvider: UsageProvider {
    struct Grant: Equatable {
        let token: String
        let expiry: Double
        var marker: Int { token.hashValue ^ expiry.hashValue }
    }

    // Classic macOS keychain ACL prompts can ignore LAContext. Serialize the
    // process-wide interaction flag and restore it immediately after this lookup.
    private static let keychainLock = NSLock()

    static func grant(authorize: Bool = false) throws -> Grant {
        let context = LAContext()
        context.interactionNotAllowed = !authorize
        let query: [String: Any] = [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: "Claude Code-credentials",
            kSecUseAuthenticationContext as String: context,
            kSecReturnData as String: true
        ]
        var item: CFTypeRef?
        let status = try keychainLock.withLock {
            var prior = DarwinBoolean(false)
            guard SecKeychainGetUserInteractionAllowed(&prior) == errSecSuccess,
                  SecKeychainSetUserInteractionAllowed(authorize) == errSecSuccess
            else { throw ServiceError.denied }
            defer { SecKeychainSetUserInteractionAllowed(prior.boolValue) }
            return SecItemCopyMatching(query as CFDictionary, &item)
        }
        if status == errSecItemNotFound { throw ServiceError.login }
        guard status == errSecSuccess else { throw ServiceError.denied }
        guard let data = item as? Data,
              let object = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
              let oauth = object["claudeAiOauth"] as? [String: Any],
              let token = oauth["accessToken"] as? String, !token.isEmpty,
              let expiry = oauth["expiresAt"] as? Double, expiry > 0 else { throw ServiceError.login }
        return Grant(token: token, expiry: expiry)
    }

    func read(manual: Bool, authorize: Bool) async throws -> QuotaSnapshot {
        do { return try await online(authorize: authorize) }
        catch let error as ServiceError where error == .denied || error == .expired {
            guard let sample = try? ClaudeDesktop.read() else { throw error }
            return sample
        }
    }

    private func online(authorize: Bool) async throws -> QuotaSnapshot {
        let before: Grant
        do { before = try Self.grant(authorize: authorize) }
        catch ServiceError.login { return try ClaudeDesktop.read() }
        guard before.expiry > Date().timeIntervalSince1970 * 1000 else { throw ServiceError.expired }
        var request = URLRequest(url: URL(string: "https://api.anthropic.com/api/oauth/usage")!, timeoutInterval: 15)
        request.setValue("Bearer " + before.token, forHTTPHeaderField: "Authorization")
        request.setValue("oauth-2025-04-20", forHTTPHeaderField: "anthropic-beta")
        let config = URLSessionConfiguration.ephemeral
        config.urlCache = nil
        config.httpCookieStorage = nil
        config.urlCredentialStorage = nil
        let session = URLSession(configuration: config, delegate: NoRedirect(), delegateQueue: nil)
        defer { session.invalidateAndCancel() }
        let (data, response) = try await session.data(for: request)
        guard let http = response as? HTTPURLResponse else { throw ServiceError.unavailable }
        if http.statusCode == 429 { throw ServiceError.limited(Self.delay(http.value(forHTTPHeaderField: "Retry-After"))) }
        guard try Self.grant() == before, ![401, 403].contains(http.statusCode) else { throw ServiceError.login }
        guard http.statusCode == 200, let json = try JSONSerialization.jsonObject(with: data) as? [String: Any],
              var snapshot = Self.parse(json) else { throw ServiceError.unavailable }
        UserDefaults.standard.set(["sample_unix": snapshot.logDate.timeIntervalSince1970,
                                   "expiry_ms": before.expiry], forKey: "codot.lastClaudeOnline")
        snapshot.grantMarker = before.marker
        return snapshot
    }

    static func delay(_ header: String?, now: Date = Date()) -> TimeInterval {
        guard let header else { return 300 }
        if let n = Double(header), n.isFinite, n > 0 { return n }
        let formatter = DateFormatter()
        formatter.locale = Locale(identifier: "en_US_POSIX")
        formatter.dateFormat = "EEE, dd MMM yyyy HH:mm:ss zzz"
        guard let date = formatter.date(from: header), date > now else { return 300 }
        return date.timeIntervalSince(now)
    }

    static func parse(_ json: [String: Any]) -> QuotaSnapshot? {
        func window(_ row: [String: Any], _ minutes: Int, _ key: String) -> QuotaWindow? {
            guard let value = row[key] as? NSNumber, CFGetTypeID(value) != CFBooleanGetTypeID(),
                  (0...100).contains(value.doubleValue) else { return nil }
            let raw = (row["resets_at"] ?? row["resetsAt"]) as? String ?? ""
            let formatter = ISO8601DateFormatter()
            var date = formatter.date(from: raw)
            if date == nil {
                formatter.formatOptions.insert(.withFractionalSeconds)
                date = formatter.date(from: raw)
            }
            return QuotaWindow(usedPercent: value.doubleValue, windowMinutes: minutes,
                               resetAfterSeconds: nil, resetAt: date?.timeIntervalSince1970)
        }

        var short: QuotaWindow?
        var week: QuotaWindow?
        var extra: [String: QuotaWindow] = [:]
        for row in json["limits"] as? [[String: Any]] ?? [] {
            guard let kind = row["kind"] as? String else { continue }
            let group = row["group"] as? String
            let session = kind == "session"
            guard group == nil || group == (session ? "session" : "weekly"),
                  let value = window(row, session ? 300 : 10080, "percent") else { continue }
            if let model = (row["scope"] as? [String: Any])?["model"], !(model is NSNull) {
                let label = (model as? [String: Any])?["name"] as? String ?? model as? String ?? kind
                extra["\(label) · \(value.period)"] = value
            } else if session { short = short ?? value }
            else if ["weekly_all", "all_models", "weekly_models"].contains(kind) { week = week ?? value }
        }
        for (key, item) in json {
            guard let row = item as? [String: Any] else { continue }
            if key == "five_hour" { short = short ?? window(row, 300, "utilization") }
            if key == "seven_day" { week = week ?? window(row, 10080, "utilization") }
            if key.hasPrefix("seven_day_"), let value = window(row, 10080, "utilization") {
                let name = key.dropFirst(10).replacingOccurrences(of: "_", with: " ")
                extra["\(name) · 7d"] = value
            }
        }
        guard short != nil || week != nil else { return nil }
        let limits = RateLimits(limitID: "claude", allowed: true, limitReached: false, primary: short, secondary: week)
        return QuotaSnapshot(event: RateLimitEvent(type: "claude", planType: nil, rateLimits: limits),
                             logDate: Date(), readDate: Date(), source: .claude, additional: extra)
    }
}

struct Renewal {
    var failures = 0
    var retry = Date.distantPast

    mutating func record(advanced: Bool, now: Date) {
        if advanced {
            failures = 0
            retry = .distantPast
        } else {
            retry = now.addingTimeInterval([300, 900, 3600][min(failures, 2)])
            failures += 1
        }
    }

    static func signedCLI() -> (URL, String)? {
        let root = FileManager.default.homeDirectoryForCurrentUser
            .appendingPathComponent("Library/Application Support/Claude/claude-code")
        let files = FileManager.default
        let rule = #"anchor apple generic and identifier "com.anthropic.claude-code" and certificate leaf[subject.OU] = "Q6L2SF6YDW""#
        var requirement: SecRequirement?
        guard SecRequirementCreateWithString(rule as CFString, [], &requirement) == errSecSuccess,
              let requirement else { return nil }
        let versions = (try? files.contentsOfDirectory(atPath: root.path)) ?? []
        for version in versions.sorted(by: { $0.compare($1, options: .numeric) == .orderedDescending }) {
            guard version.range(of: #"^\d+\.\d+\.\d+$"#, options: .regularExpression) != nil else { continue }
            let directory = root.appendingPathComponent(version)
            for build in (try? files.contentsOfDirectory(at: directory, includingPropertiesForKeys: nil)) ?? [] {
                let cli = build.appendingPathComponent("claude.app/Contents/MacOS/claude")
                var code: SecStaticCode?
                if SecStaticCodeCreateWithPath(cli as CFURL, [], &code) == errSecSuccess,
                   let code, SecStaticCodeCheckValidity(code, [], requirement) == errSecSuccess {
                    return (cli, version)
                }
            }
        }
        return nil
    }

    // Start the signed CLI with an empty terminal. Never send keystrokes or
    // prompts, and discard all output. "auth status" alone can return success
    // with an expired grant. Only the Keychain expiry establishes renewal.
    static func startClient(_ url: URL) throws {
        var master: Int32 = -1
        var slave: Int32 = -1
        var size = winsize(ws_row: 40, ws_col: 120, ws_xpixel: 0, ws_ypixel: 0)
        guard openpty(&master, &slave, nil, nil, &size) == 0 else { throw ServiceError.unavailable }
        let terminal = FileHandle(fileDescriptor: slave, closeOnDealloc: true)
        let output = FileHandle(fileDescriptor: master, closeOnDealloc: true)
        defer { try? terminal.close(); try? output.close() }
        let process = Process()
        process.executableURL = url
        process.arguments = ["--safe-mode", "--no-chrome", "--strict-mcp-config"]
        process.currentDirectoryURL = FileManager.default.homeDirectoryForCurrentUser
        process.standardInput = terminal
        process.standardOutput = terminal
        process.standardError = terminal
        output.readabilityHandler = { handle in _ = handle.availableData }
        defer { output.readabilityHandler = nil }
        let done = DispatchSemaphore(value: 0)
        process.terminationHandler = { _ in done.signal() }
        try process.run()
        if done.wait(timeout: .now() + 12) == .timedOut && process.isRunning {
            process.terminate()
            if done.wait(timeout: .now() + 2) == .timedOut && process.isRunning {
                kill(process.processIdentifier, SIGKILL)
            }
        }
    }

    static func advanced(before: Double, after: Double, now: Date) -> Bool {
        after > before && after > now.timeIntervalSince1970 * 1000
    }

    static func attempt(before: Double) throws -> Bool {
        guard let (url, version) = signedCLI() else { throw ServiceError.missingCLI }
        guard try ClaudeProvider.grant().expiry == before, before <= Date().timeIntervalSince1970 * 1000 else { return false }
        try startClient(url)
        let after = (try? ClaudeProvider.grant().expiry) ?? 0
        let renewed = advanced(before: before, after: after, now: Date())
        UserDefaults.standard.set(["attempt_unix": Date().timeIntervalSince1970, "cli_version": version,
            "before_expiry_ms": before, "after_expiry_ms": after, "expiry_advanced": renewed,
            "method": "safe-mode"] as [String: Any], forKey: "codot.lastRenewal")
        return renewed
    }
}
