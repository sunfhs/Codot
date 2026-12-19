import Foundation

// Desktop records utilization, not reset times. Only the current organization is eligible.
struct ClaudeDesktop {
    private struct Profile: Decodable, Equatable {
        let lastActiveOrgUuid: String
        let lastKnownAccountUuid: String
    }
    private struct History: Decodable {
        struct Sample: Decodable {
            let t: Double
            let org: String?
            let u: [String: Double]
        }
        let version: Int
        let samples: [Sample]
    }

    static let directory = FileManager.default.homeDirectoryForCurrentUser
        .appendingPathComponent("Library/Application Support/Claude")
    static let freshness: TimeInterval = 600
    static let retention: TimeInterval = 86400

    static func read(from folder: URL = directory, now: Date = Date()) throws -> QuotaSnapshot {
        let decoder = JSONDecoder()
        func profile() throws -> Profile {
            let data = try Data(contentsOf: folder.appendingPathComponent("config.json"))
            return try decoder.decode(Profile.self, from: data)
        }
        do {
            let current = try profile()
            let data = try Data(contentsOf: folder.appendingPathComponent("plan-usage-history.json"))
            let history = try decoder.decode(History.self, from: data)
            guard history.version == 2, !current.lastKnownAccountUuid.isEmpty, !current.lastActiveOrgUuid.isEmpty,
                  let sample = history.samples.filter({ $0.org == current.lastActiveOrgUuid }).max(by: { $0.t < $1.t }),
                  try profile() == current else { throw ServiceError.noDesktop }
            let date = Date(timeIntervalSince1970: sample.t / 1000)
            guard (0..<retention).contains(now.timeIntervalSince(date)) else { throw ServiceError.noDesktop }
            let keys = ["fh": "five_hour", "sd": "seven_day", "so": "seven_day_opus",
                        "sn": "seven_day_sonnet", "oa": "seven_day_oauth_apps", "cw": "seven_day_cowork"]
            var fields: [String: Any] = [:]
            for (key, name) in keys {
                if let value = sample.u[key] { fields[name] = ["utilization": value] }
            }
            guard let parsed = ClaudeProvider.parse(fields) else { throw ServiceError.noDesktop }
            return QuotaSnapshot(event: parsed.event, logDate: date, readDate: now, source: .claudeDesktop,
                                 additional: parsed.additional)
        } catch { throw ServiceError.noDesktop }
    }
}
