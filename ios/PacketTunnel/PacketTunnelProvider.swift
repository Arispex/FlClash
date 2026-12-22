import Foundation
import Network
import NetworkExtension
import os

final class PacketTunnelProvider: NEPacketTunnelProvider, @unchecked Sendable {
    private static let mtu = 1500
    private let log = Logger(subsystem: Bundle.main.bundleIdentifier ?? "tunnel", category: "tunnel")
    private let core = CoreSession()
    private let peak = OSAllocatedUnfairLock(initialState: UInt64(0))
    private var pressure: DispatchSourceMemoryPressure?
    private var sampler: DispatchSourceTimer?
    private var monitor: NWPathMonitor?
    private var lastPath: String?
    private var session: [String: Any] = [:]

    override func startTunnel(options: [String: NSObject]? = nil) async throws {
        do {
            try await boot()
            log.notice("tunnel up, footprint \(flc_footprint())")
        } catch {
            log.error("start failed: \(error.localizedDescription, privacy: .public)")
            await shutDown()
            throw error
        }
    }

    override func stopTunnel(with reason: NEProviderStopReason) async {
        log.notice("stopping, reason \(reason.rawValue)")
        await shutDown()
    }

    override func handleAppMessage(_ messageData: Data) async -> Data? {
        let reply: [String: Any]
        switch String(decoding: messageData, as: UTF8.self) {
        case Shared.messageSession:
            reply = session
        case Shared.messageMemory:
            reply = [
                "footprint": flc_footprint(),
                "peak": peak.withLock { $0 },
                "available": os_proc_available_memory(),
            ]
        default:
            return nil
        }
        return try? JSONSerialization.data(withJSONObject: reply)
    }

    private func boot() async throws {
        // Once the tunnel is up, the system resolver is the tunnel's own.
        let dns = Shared.systemDNS()
        startSampler()
        try core.open()
        startPressure()
        try await core.call("core.hello", [
            "protocol": ["min": 1, "max": 1],
            "client": ["name": "flclash-tunnel", "version": "1"],
        ])
        try await core.call("core.init", ["home": try Shared.home().path])
        try await core.call("network.update", ["dnsServers": dns])
        let applied = try await core.call("config.apply", ["source": ["replay": [:] as [String: Any]]], timeout: 45)
        try await core.call("engine.start")
        try await setTunnelNetworkSettings(networkSettings())
        try await startTun()
        try listen(digest: applied["digest"] as? String)
        startMonitor()
    }

    private func startTun() async throws {
        let fd = flc_utun_fd()
        guard fd >= 0 else { throw CoreError("no utun descriptor in this process") }
        // The Core closes the descriptor it adopts, and the system closes its own.
        let owned = dup(fd)
        guard owned >= 0 else { throw CoreError("dup: \(String(cString: strerror(errno)))") }
        let handle = concord_adopt_fd(owned)
        guard handle != 0 else { throw CoreError("the Core did not adopt the descriptor") }
        try await core.call("tun.start", [
            "source": ["kind": "inherited", "handle": handle],
            "mtu": Self.mtu,
            "address": ["198.18.0.1/30", "fdfe:dcba:9876::1/126"],
            "dns": ["0.0.0.0"],
        ])
    }

    private func listen(digest: String?) throws {
        var random = [UInt8](repeating: 0, count: 16)
        guard SecRandomCopyBytes(kSecRandomDefault, random.count, &random) == errSecSuccess else {
            throw CoreError("no random bytes for the session token")
        }
        let token = random.map { String(format: "%02x", $0) }.joined()
        let path = try Shared.socket().path
        let code = concord_listen(path, token)
        guard code == 0 else { throw CoreError("the Core does not listen: \(code)") }
        session = ["path": path, "token": token, "startedAt": Int(Date().timeIntervalSince1970 * 1000)]
        session["digest"] = digest
    }

    private func shutDown() async {
        monitor?.cancel()
        monitor = nil
        concord_listen_stop()
        for method in ["tun.stop", "engine.stop"] {
            do { try await core.call(method, timeout: 5) } catch {
                log.error("\(method, privacy: .public): \(error.localizedDescription, privacy: .public)")
            }
        }
        core.close()
        pressure?.cancel()
        sampler?.cancel()
    }

    private func networkSettings() -> NEPacketTunnelNetworkSettings {
        let settings = NEPacketTunnelNetworkSettings(tunnelRemoteAddress: "127.0.0.1")
        settings.mtu = NSNumber(value: Self.mtu)
        let v4 = NEIPv4Settings(addresses: ["198.18.0.1"], subnetMasks: ["255.255.255.252"])
        v4.includedRoutes = [.default()]
        settings.ipv4Settings = v4
        let v6 = NEIPv6Settings(addresses: ["fdfe:dcba:9876::1"], networkPrefixLengths: [126])
        v6.includedRoutes = [.default()]
        settings.ipv6Settings = v6
        let dns = NEDNSSettings(servers: ["198.18.0.2"])
        dns.matchDomains = [""]
        settings.dnsSettings = dns
        return settings
    }

    private func startPressure() {
        let source = DispatchSource.makeMemoryPressureSource(eventMask: [.normal, .warning, .critical], queue: .global())
        source.setEventHandler { [weak source] in
            guard let event = source?.data else { return }
            concord_memory_pressure(event.contains(.critical) ? 3 : event.contains(.warning) ? 2 : 0)
        }
        source.resume()
        pressure = source
    }

    private func startSampler() {
        let timer = DispatchSource.makeTimerSource(queue: .global())
        timer.schedule(deadline: .now(), repeating: .milliseconds(500), leeway: .milliseconds(100))
        timer.setEventHandler { [peak] in
            let now = flc_footprint()
            peak.withLock { $0 = max($0, now) }
        }
        timer.resume()
        sampler = timer
    }

    /// Only resets connections: the new network's DNS servers cannot be read inside the tunnel.
    private func startMonitor() {
        let monitor = NWPathMonitor(prohibitedInterfaceTypes: [.other, .loopback])
        monitor.pathUpdateHandler = { [weak self] path in
            guard let self, path.status == .satisfied, let name = path.availableInterfaces.first?.name else { return }
            defer { self.lastPath = name }
            guard let last = self.lastPath, last != name else { return }
            self.log.notice("network \(last, privacy: .public) -> \(name, privacy: .public)")
            Task { try? await self.core.call("network.update", ["interfaceChanged": true]) }
        }
        monitor.start(queue: DispatchQueue(label: "tunnel.path"))
        self.monitor = monitor
    }
}
