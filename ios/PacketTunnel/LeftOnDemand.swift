import NetworkExtension

/// On demand as an app before `services/tunnel` left it: on, with nothing saved for a run to start from.
/// The system would start the tunnel over and over, and hold the phone's traffic back meanwhile.
enum LeftOnDemand {
  static func isAll(of request: String?, in shared: URL) -> Bool {
    // Until the phone's first unlock the file is there but cannot be read.
    let standing = shared.appendingPathComponent("tunnel/standing.json")
    return request == nil && !FileManager.default.fileExists(atPath: standing.path)
  }

  /// The app turns it on again with its next start.
  @MainActor
  static func turnOff() async throws {
    let managers = try await NETunnelProviderManager.loadAllFromPreferences()
    for manager in managers where manager.isOnDemandEnabled {
      manager.isOnDemandEnabled = false
      try await manager.saveToPreferences()
    }
  }
}
