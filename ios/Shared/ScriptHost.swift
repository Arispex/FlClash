import WebKit
import os

/// Runs module scripts in a web view, whose process does not count toward the packet tunnel's 50 MiB.
/// The page asks for everything under `swiftflclash://`, which `ios/Core/web_script.rs` answers.
@MainActor
final class ScriptHost: NSObject, WKURLSchemeHandler, WKNavigationDelegate {
    private static let shared = ScriptHost()
    private static let scheme = "swiftflclash"
    /// A page that takes longer leaves its scripts to the Core's own engine.
    private static let patience: TimeInterval = 3
    /// Scripts reach the network through the Core alone.
    private static let policy =
        "default-src 'none'; script-src \(scheme): 'unsafe-inline' 'unsafe-eval'; "
        + "worker-src \(scheme):; connect-src \(scheme):"

    private let log = Logger(subsystem: Bundle.main.bundleIdentifier ?? "app", category: "scripts")
    private var web: WKWebView?
    private var ready = false
    private var waiting: [UInt64] = []
    private var open: [ObjectIdentifier: any WKURLSchemeTask] = [:]

    /// Before the Core loads a profile: a script keeps what its engine needs from then on.
    nonisolated static func install() {
        flc_script_host(
            { run in DispatchQueue.main.async { ScriptHost.shared.start(run) } },
            { run in DispatchQueue.main.async { ScriptHost.shared.stop(run) } })
    }

    private func start(_ run: UInt64) {
        if web == nil { load() }
        if ready { tell("start", run) } else { waiting.append(run) }
    }

    private func stop(_ run: UInt64) {
        if let at = waiting.firstIndex(of: run) { waiting.remove(at: at) } else if ready { tell("stop", run) }
    }

    private func tell(_ order: String, _ run: UInt64) {
        web?.evaluateJavaScript("\(order)('\(run)')")
    }

    private func load() {
        let configuration = WKWebViewConfiguration()
        configuration.websiteDataStore = .nonPersistent()
        configuration.setURLSchemeHandler(self, forURLScheme: Self.scheme)
        if #available(iOS 17.0, macOS 14.0, *) { configuration.preferences.inactiveSchedulingPolicy = .none }
        let view = WKWebView(frame: .zero, configuration: configuration)
        view.navigationDelegate = self
        view.load(URLRequest(url: URL(string: "\(Self.scheme)://scripts/")!))
        web = view
        DispatchQueue.main.asyncAfter(deadline: .now() + Self.patience) { [weak self, weak view] in
            guard let self, let view, !ready else { return }
            lose(view, "the page did not load")
        }
    }

    private func lose(_ view: WKWebView, _ reason: String) {
        guard view === web else { return }
        log.error("scripts stopped: \(reason, privacy: .public)")
        web = nil
        ready = false
        waiting = []
        open = [:]
        flc_script_lost()
    }

    func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) {
        ready = true
        waiting.forEach { tell("start", $0) }
        waiting = []
    }

    func webView(_ webView: WKWebView, didFail navigation: WKNavigation!, withError error: any Error) {
        lose(webView, error.localizedDescription)
    }

    func webView(_ webView: WKWebView, didFailProvisionalNavigation navigation: WKNavigation!, withError error: any Error) {
        lose(webView, error.localizedDescription)
    }

    func webViewWebContentProcessDidTerminate(_ webView: WKWebView) {
        lose(webView, "the web process ended")
    }

    func webView(_ webView: WKWebView, start task: any WKURLSchemeTask) {
        open[ObjectIdentifier(task)] = task
        let path = task.request.url?.path.split(separator: "/") ?? []
        let context = Unmanaged.passRetained(Asked(task)).toOpaque()
        Self.body(of: task.request).withUnsafeBytes { data in
            flc_script_call(
                path.first.map(String.init) ?? "", path.count > 1 ? UInt64(path[1]) ?? 0 : 0,
                data.bindMemory(to: UInt8.self).baseAddress, data.count, context,
                Self.answered)
        }
    }

    private static func body(of request: URLRequest) -> Data {
        if let data = request.httpBody { return data }
        guard let stream = request.httpBodyStream else { return Data() }
        stream.open()
        defer { stream.close() }
        var data = Data()
        var buffer = [UInt8](repeating: 0, count: 64 << 10)
        while case let count = stream.read(&buffer, maxLength: buffer.count), count > 0 {
            data.append(contentsOf: buffer[..<count])
        }
        return data
    }

    /// Outside the main actor, as the Core also answers from its own threads.
    private nonisolated static let answered: FlcScriptAnswer = { context, status, head, headCount, body, bodyCount in
        let asked = Unmanaged<Asked>.fromOpaque(context!).takeRetainedValue()
        nonisolated(unsafe) let head = UnsafeBufferPointer(start: head, count: headCount)
        nonisolated(unsafe) let body = UnsafeBufferPointer(start: body, count: bodyCount)
        if Thread.isMainThread {
            MainActor.assumeIsolated { shared.answer(asked.task, status, head, body) }
            return
        }
        let (kept, rest) = (Data(buffer: head), Data(buffer: body))
        DispatchQueue.main.async {
            kept.withUnsafeBytes { head in
                rest.withUnsafeBytes { body in
                    shared.answer(asked.task, status, head.bindMemory(to: UInt8.self), body.bindMemory(to: UInt8.self))
                }
            }
        }
    }

    func webView(_ webView: WKWebView, stop task: any WKURLSchemeTask) {
        open[ObjectIdentifier(task)] = nil
    }

    /// WebKit throws at an answer to a task it has stopped.
    private func answer(
        _ task: any WKURLSchemeTask, _ status: UInt16, _ head: UnsafeBufferPointer<UInt8>,
        _ body: UnsafeBufferPointer<UInt8>
    ) {
        guard open.removeValue(forKey: ObjectIdentifier(task)) != nil, let url = task.request.url else { return }
        let headers = [
            "Content-Type": url.path == "/" ? "text/html; charset=utf-8" : "text/javascript; charset=utf-8",
            "Content-Security-Policy": Self.policy,
            "Cache-Control": "no-store",
            "X-Head": String(head.count),
        ]
        task.didReceive(
            HTTPURLResponse(url: url, statusCode: Int(status), httpVersion: "HTTP/1.1", headerFields: headers)!)
        for part in [head, body] where !part.isEmpty { task.didReceive(Data(buffer: part)) }
        task.didFinish()
    }
}

private final class Asked: @unchecked Sendable {
    let task: any WKURLSchemeTask
    init(_ task: any WKURLSchemeTask) { self.task = task }
}
