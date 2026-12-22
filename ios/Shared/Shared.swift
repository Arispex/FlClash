import Foundation

enum Shared {
    static let messageSession = "session"
    static let messageMemory = "memory"

    /// The Core's home, which the app and the packet tunnel both read.
    static func home() throws -> URL {
        let home = try container().appendingPathComponent("home", isDirectory: true)
        try FileManager.default.createDirectory(at: home, withIntermediateDirectories: true)
        return home
    }

    /// Kept short: a Unix socket address holds 103 bytes.
    static func socket() throws -> URL { try container().appendingPathComponent("c.sock") }

    static func systemDNS() -> [String] {
        var buffer = [CChar](repeating: 0, count: 512)
        guard flc_system_dns(&buffer, buffer.count) > 0 else { return [] }
        return String(cString: buffer).split(separator: ",").map(String.init)
    }

    private static func container() throws -> URL {
        let group = Bundle.main.object(forInfoDictionaryKey: "AppGroup") as? String ?? ""
        guard let url = FileManager.default.containerURL(forSecurityApplicationGroupIdentifier: group) else {
            throw CoreError("App Group \(group) is unavailable")
        }
        return url
    }
}

struct CoreError: LocalizedError, CustomNSError {
    let errorDescription: String?
    init(_ message: String) { errorDescription = message }
    var errorUserInfo: [String: Any] { [NSLocalizedDescriptionKey: errorDescription ?? ""] }
}
