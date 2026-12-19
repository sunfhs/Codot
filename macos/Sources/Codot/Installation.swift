import AppKit
import Security

enum Installation {
    static let identifier = "com.sunfhs.Codot"

    static func migrate(_ defaults: UserDefaults = .standard, legacy: [String: Any]? = nil) {
        let marker = "codot.migrated.v1"
        guard !defaults.bool(forKey: marker) else { return }
        let previous = legacy ?? defaults.persistentDomain(forName: "com.orangeshushu.CodexVisual") ?? [:]
        let keys = [LanguageMode.defaultsKey, RefreshMode.defaultsKey, MenuBarDisplayMode.defaultsKey,
                    PanelSettings.key] + MenuBarTextGroup.allCases.map(\.defaultsKey)
        for key in keys where defaults.object(forKey: key) == nil {
            if let value = previous[key] { defaults.set(value, forKey: key) }
        }
        defaults.set(true, forKey: marker)
    }

    // Match the running code, not just an app name or a self-declared bundle identifier.
    static func matchesRunningApp(_ app: URL) -> Bool {
        guard app.lastPathComponent == "Codot.app",
              app.resolvingSymlinksInPath().path == app.path,
              Bundle(url: app)?.bundleIdentifier == identifier,
              Bundle(url: app)?.executableURL?.path == app.appendingPathComponent("Contents/MacOS/Codot").path
        else { return false }
        var running: SecCode?
        var live: SecStaticCode?
        var installed: SecStaticCode?
        var liveInfo: CFDictionary?
        var diskInfo: CFDictionary?
        guard SecCodeCopySelf([], &running) == errSecSuccess, let running,
              SecStaticCodeCreateWithPath(app as CFURL, [], &installed) == errSecSuccess, let installed,
              SecStaticCodeCheckValidity(installed, [], nil) == errSecSuccess,
              SecCodeCopyStaticCode(running, [], &live) == errSecSuccess, let live,
              SecCodeCopySigningInformation(live, [], &liveInfo) == errSecSuccess,
              SecCodeCopySigningInformation(installed, [], &diskInfo) == errSecSuccess,
              let hash = (liveInfo as? [String: Any])?[kSecCodeInfoUnique as String] as? Data,
              let other = (diskInfo as? [String: Any])?[kSecCodeInfoUnique as String] as? Data else { return false }
        return hash == other
    }

    static func ownsAgent(_ file: URL, template: URL) -> Bool {
        guard file.lastPathComponent == identifier + ".plist",
              file.resolvingSymlinksInPath().path == file.path,
              let actual = try? Data(contentsOf: file),
              let expected = try? Data(contentsOf: template) else { return false }
        return actual == expected
    }

    static func uninstall() throws {
        let files = FileManager.default
        let app = Bundle.main.bundleURL
        let agent = files.homeDirectoryForCurrentUser.appendingPathComponent("Library/LaunchAgents/\(identifier).plist")
        guard app.path == "/Applications/Codot.app", matchesRunningApp(app),
              let template = Bundle.main.url(forResource: identifier, withExtension: "plist")
        else { throw CocoaError(.fileWriteNoPermission) }
        let hasAgent = files.fileExists(atPath: agent.path)
        guard !hasAgent || ownsAgent(agent, template: template) else { throw CocoaError(.fileWriteNoPermission) }
        var moved: NSURL?
        try files.trashItem(at: app, resultingItemURL: &moved)
        if hasAgent {
            do { try files.trashItem(at: agent, resultingItemURL: nil) }
            catch {
                if let moved { try files.moveItem(at: moved as URL, to: app) }
                throw error
            }
        }
    }
}
