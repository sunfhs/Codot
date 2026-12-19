import Foundation
import Security

struct AntigravityProvider: UsageProvider {
    private struct Hub: Decodable, Equatable {
        let pid: Int32
        let httpPort: UInt16
        let csrfToken: String

        func verified() -> Bool {
            let rule = #"anchor apple generic and identifier "language_server" and certificate leaf[subject.OU] = "EQHXZ8M8AV""#
            let attributes = [kSecGuestAttributePid as String: pid] as CFDictionary
            var code: SecCode?
            var disk: SecStaticCode?
            var requirement: SecRequirement?
            var path: CFURL?
            guard pid > 0, httpPort > 0, !csrfToken.isEmpty,
                  csrfToken.utf8.allSatisfy({ (33...126).contains($0) }),
                  SecCodeCopyGuestWithAttributes(nil, attributes, [], &code) == errSecSuccess, let code,
                  SecRequirementCreateWithString(rule as CFString, [], &requirement) == errSecSuccess, let requirement,
                  SecCodeCheckValidity(code, [], requirement) == errSecSuccess,
                  SecCodeCopyStaticCode(code, [], &disk) == errSecSuccess, let disk,
                  SecCodeCopyPath(disk, [], &path) == errSecSuccess, let path,
                  (path as URL).path == "/Applications/Antigravity.app/Contents/Resources/bin/language_server"
            else { return false }

            let task = Process()
            task.executableURL = URL(fileURLWithPath: "/usr/sbin/lsof")
            task.arguments = ["-nP", "-a", "-u", String(getuid()), "-p", String(pid), "-iTCP", "-sTCP:LISTEN", "-Fn"]
            let pipe = Pipe()
            task.standardOutput = pipe
            task.standardError = FileHandle.nullDevice
            do { try task.run() } catch { return false }
            let output = String(decoding: pipe.fileHandleForReading.readDataToEndOfFile(), as: UTF8.self)
            task.waitUntilExit()
            return task.terminationStatus == 0 && output.components(separatedBy: "\n").contains("n127.0.0.1:\(httpPort)")
        }
    }

    private static func find() -> Hub? {
        let fm = FileManager.default
        let dir = fm.homeDirectoryForCurrentUser.appendingPathComponent(".gemini/antigravity/daemon")
        let files = (try? fm.contentsOfDirectory(at: dir, includingPropertiesForKeys: nil)) ?? []
        for file in files where file.lastPathComponent.hasPrefix("hub_") && file.pathExtension == "json" {
            guard let attrs = try? fm.attributesOfItem(atPath: file.path),
                  attrs[.type] as? FileAttributeType == .typeRegular,
                  attrs[.ownerAccountID] as? UInt32 == getuid(),
                  let size = attrs[.size] as? Int, size <= 65536,
                  let data = try? Data(contentsOf: file),
                  let hub = try? JSONDecoder().decode(Hub.self, from: data), hub.verified() else { continue }
            return hub
        }
        return nil
    }

    func read(manual: Bool, authorize: Bool) async throws -> QuotaSnapshot {
        guard let hub = Self.find() else { throw ServiceError.antiOffline }
        let url = URL(string: "http://127.0.0.1:\(hub.httpPort)/exa.language_server_pb.LanguageServerService/RetrieveUserQuotaSummary")!
        var request = URLRequest(url: url)
        request.httpMethod = "POST"
        request.setValue("application/json", forHTTPHeaderField: "Content-Type")
        request.setValue("1", forHTTPHeaderField: "Connect-Protocol-Version")
        request.setValue(hub.csrfToken, forHTTPHeaderField: "X-Codeium-Csrf-Token")
        request.httpBody = Data(#"{"forceRefresh":false}"#.utf8)
        let config = URLSessionConfiguration.ephemeral
        config.connectionProxyDictionary = ["HTTPEnable": 0, "HTTPSEnable": 0, "SOCKSEnable": 0,
                                            "ProxyAutoConfigEnable": 0, "ProxyAutoDiscoveryEnable": 0]
        config.urlCredentialStorage = nil
        config.httpCookieStorage = nil
        config.urlCache = nil
        config.timeoutIntervalForResource = 6
        let session = URLSession(configuration: config, delegate: NoRedirect(), delegateQueue: nil)
        defer { session.invalidateAndCancel() }
        guard let (data, response) = try? await session.data(for: request),
              let http = response as? HTTPURLResponse, Self.find() == hub else { throw ServiceError.antiOffline }
        if http.statusCode == 429 { throw ServiceError.limited(ClaudeProvider.delay(http.value(forHTTPHeaderField: "Retry-After"))) }
        guard http.statusCode == 200, let snapshot = Self.parse(data) else { throw ServiceError.antiUnavailable }
        return snapshot
    }

    static func parse(_ data: Data) -> QuotaSnapshot? {
        guard let json = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
              let groups = (json["response"] as? [String: Any] ?? json)["groups"] as? [[String: Any]] else { return nil }
        let formatter = ISO8601DateFormatter()
        let fractional = ISO8601DateFormatter()
        fractional.formatOptions.insert(.withFractionalSeconds)
        var windows: [String: QuotaWindow] = [:]
        for group in groups {
            for bucket in group["buckets"] as? [[String: Any]] ?? [] {
                guard bucket["disabled"] as? Bool != true,
                      let id = bucket["bucketId"] as? String,
                      let value = bucket["remainingFraction"] as? NSNumber,
                      CFGetTypeID(value) != CFBooleanGetTypeID(), (0...1).contains(value.doubleValue) else { continue }
                var key = id.lowercased().replacingOccurrences(of: "_", with: "-")
                if key == "weekly", (group["displayName"] as? String)?.localizedCaseInsensitiveContains("Gemini") == true {
                    key = "gemini-weekly"
                }
                guard ["gemini-weekly", "gemini-5h", "3p-weekly", "3p-5h"].contains(key) else { continue }
                let raw = (bucket["resetTime"] ?? bucket["resetsAt"]) as? String ?? ""
                let date = formatter.date(from: raw) ?? fractional.date(from: raw)
                windows[key] = QuotaWindow(usedPercent: 100 - 100 * value.doubleValue,
                                           windowMinutes: key.hasSuffix("5h") ? 300 : 10080,
                                           resetAfterSeconds: nil, resetAt: date?.timeIntervalSince1970)
            }
        }
        guard !windows.isEmpty else { return nil }
        let limits = RateLimits(limitID: "antigravity", allowed: true, limitReached: false,
                                primary: windows["gemini-5h"], secondary: windows["gemini-weekly"])
        var extra: [String: QuotaWindow] = [:]
        extra["Claude/GPT · 5h"] = windows["3p-5h"]
        extra["Claude/GPT · 7d"] = windows["3p-weekly"]
        return QuotaSnapshot(event: RateLimitEvent(type: "antigravity", planType: nil, rateLimits: limits),
                             logDate: Date(), readDate: Date(), source: .antigravity, additional: extra)
    }
}
