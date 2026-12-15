import UIKit
import WebKit

final class WebShellViewController: UIViewController, WKNavigationDelegate, WKDownloadDelegate {
    private let paper = UIColor(red: 247 / 255, green: 246 / 255, blue: 242 / 255, alpha: 1)
    private let ink = UIColor(red: 52 / 255, green: 50 / 255, blue: 59 / 255, alpha: 1)
    private let lastPathKey = "last_trusted_path"

    private var webView: WKWebView!
    private let status = UILabel()
    private let progress = UIActivityIndicatorView(style: .medium)
    private var serverPort = -1
    private var restorePath = "/"
    private var downloadFileName = "mbti-report"

    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = paper
        restorePath = NavigationPolicy.sanitizeRestorePath(
            UserDefaults.standard.string(forKey: lastPathKey) ?? "/"
        )
        buildContentView()
        configureWebView()
        NotificationCenter.default.addObserver(
            self,
            selector: #selector(handleWillEnterForeground),
            name: UIApplication.willEnterForegroundNotification,
            object: nil
        )
        startApplication()
    }

    deinit {
        NotificationCenter.default.removeObserver(self)
    }

    override var preferredStatusBarStyle: UIStatusBarStyle { .darkContent }

    @objc private func handleWillEnterForeground() {
        guard serverPort > 0 else { return }
        DispatchQueue.global(qos: .utility).async {
            if RustBridge.hasCloudSession() {
                RustBridge.syncNow()
            }
        }
    }

    private func buildContentView() {
        let configuration = WKWebViewConfiguration()
        configuration.applicationNameForUserAgent = "MBTIApp/1.0 (iOS)"
        configuration.defaultWebpagePreferences.allowsContentJavaScript = true
        configuration.preferences.javaScriptCanOpenWindowsAutomatically = false
        configuration.websiteDataStore = .default()
        webView = WKWebView(frame: .zero, configuration: configuration)
        webView.isOpaque = false
        webView.backgroundColor = paper
        webView.scrollView.backgroundColor = paper
        webView.isHidden = true
        webView.translatesAutoresizingMaskIntoConstraints = false

        status.text = "正在准备你的性格探索空间…"
        status.textColor = ink
        status.font = .systemFont(ofSize: 15)
        status.textAlignment = .center
        status.numberOfLines = 0
        status.translatesAutoresizingMaskIntoConstraints = false

        progress.color = ink
        progress.translatesAutoresizingMaskIntoConstraints = false
        progress.startAnimating()

        view.addSubview(webView)
        view.addSubview(progress)
        view.addSubview(status)

        NSLayoutConstraint.activate([
            webView.topAnchor.constraint(equalTo: view.safeAreaLayoutGuide.topAnchor),
            webView.leadingAnchor.constraint(equalTo: view.leadingAnchor),
            webView.trailingAnchor.constraint(equalTo: view.trailingAnchor),
            webView.bottomAnchor.constraint(equalTo: view.bottomAnchor),
            progress.centerXAnchor.constraint(equalTo: view.centerXAnchor),
            progress.centerYAnchor.constraint(equalTo: view.centerYAnchor),
            status.topAnchor.constraint(equalTo: progress.bottomAnchor, constant: 24),
            status.leadingAnchor.constraint(equalTo: view.leadingAnchor, constant: 32),
            status.trailingAnchor.constraint(equalTo: view.trailingAnchor, constant: -32),
        ])
    }

    private func configureWebView() {
        webView.navigationDelegate = self
        webView.allowsBackForwardNavigationGestures = true
        webView.scrollView.contentInsetAdjustmentBehavior = .never
        webView.scrollView.bounces = false
    }

    private func startApplication() {
        DispatchQueue.global(qos: .userInitiated).async { [weak self] in
            guard let self else { return }
            let dataDirectory = Self.applicationDataDirectory()
            let cloudUrl = Bundle.main.object(forInfoDictionaryKey: "MBTICloudBaseURL") as? String
            let port = Int(RustBridge.startServer(dataDirectory: dataDirectory.path, cloudBaseUrl: cloudUrl))
            guard port > 0, self.waitUntilHealthy(port: port) else {
                DispatchQueue.main.async { self.showError("应用服务启动失败，请完全退出后重试。") }
                return
            }
            self.serverPort = port
            if #available(iOS 16.0, *) {
                StoreKitBillingManager.shared.startObservingUpdates()
            }
            let target = "http://127.0.0.1:\(port)\(NavigationPolicy.sanitizeRestorePath(self.restorePath))"
            DispatchQueue.main.async {
                self.webView.load(URLRequest(url: URL(string: target)!))
            }
        }
    }

    private static func applicationDataDirectory() -> URL {
        var root = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
            .appendingPathComponent("mbti", isDirectory: true)
        try? FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        var values = URLResourceValues()
        values.isExcludedFromBackup = true
        try? root.setResourceValues(values)
        return root
    }

    private func waitUntilHealthy(port: Int) -> Bool {
        for _ in 0 ..< 40 {
            if let url = URL(string: "http://127.0.0.1:\(port)/health"),
               let response = try? Data(contentsOf: url),
               String(data: response, encoding: .utf8) == "ok"
            {
                return true
            }
            Thread.sleep(forTimeInterval: 0.05)
        }
        return false
    }

    private func showError(_ message: String) {
        progress.stopAnimating()
        webView.isHidden = true
        status.isHidden = false
        status.text = message
    }

    private func applyLayoutEnvironment(width: CGFloat? = nil) {
        let inset = view.safeAreaInsets.bottom
        let effectiveWidth = width ?? view.bounds.width
        let tier = NavigationPolicy.viewportTier(forWidth: effectiveWidth)
        webView.evaluateJavaScript(
            "(()=>{const d=document.documentElement;d.dataset.viewport='\(tier)';d.style.setProperty('--android-bottom-inset','\(inset)px');d.style.setProperty('--app-bottom-inset','\(inset)px');})()",
            completionHandler: nil
        )
    }

    override func viewSafeAreaInsetsDidChange() {
        super.viewSafeAreaInsetsDidChange()
        if !webView.isHidden {
            applyLayoutEnvironment()
        }
    }

    override func viewWillTransition(to size: CGSize, with coordinator: UIViewControllerTransitionCoordinator) {
        super.viewWillTransition(to: size, with: coordinator)
        coordinator.animate(alongsideTransition: nil) { [weak self] _ in
            guard let self, !self.webView.isHidden else { return }
            self.applyLayoutEnvironment(width: size.width)
        }
    }

    private func revealWebView() {
        progress.stopAnimating()
        status.isHidden = true
        webView.isHidden = false
        applyLayoutEnvironment()
    }

    private func handleBillingAction(_ action: BillingAction) {
        guard #available(iOS 16.0, *), serverPort > 0 else { return }
        let port = serverPort
        Task { @MainActor [weak self] in
            guard let self else { return }
            switch action {
            case .purchase(let sku):
                let outcome = await StoreKitBillingManager.shared.purchase(sku: sku)
                if outcome == .needLogin,
                   let authUrl = URL(string: "http://127.0.0.1:\(port)/auth?next=%2Fpro&notice=need_login")
                {
                    self.webView.load(URLRequest(url: authUrl))
                    return
                }
                let notice = switch outcome {
                case .activated: "activated"
                case .needLogin: "billing_need_login"
                case .conflict: "billing_conflict"
                case .cancelled: "billing_cancelled"
                case .pending: "billing_pending"
                case .failed: "billing_error"
                }
                if let url = URL(string: "http://127.0.0.1:\(port)/pro?notice=\(notice)") {
                    self.webView.load(URLRequest(url: url))
                }
            case .restore:
                let ok = await StoreKitBillingManager.shared.restorePurchases()
                let notice = ok ? "restored_active" : "restored_free"
                if let url = URL(string: "http://127.0.0.1:\(port)/pro?notice=\(notice)") {
                    self.webView.load(URLRequest(url: url))
                }
            }
        }
    }

    private func injectStorePricesIfNeeded(urlString: String) {
        guard #available(iOS 16.0, *),
              let url = URL(string: urlString),
              url.path == "/pro"
        else { return }
        Task { @MainActor [weak self] in
            let prices = await StoreKitBillingManager.shared.localizedPrices()
            guard let self, !prices.isEmpty else { return }
            for (sku, price) in prices {
                let safeSku = sku.replacingOccurrences(of: "'", with: "")
                let safePrice = price.replacingOccurrences(of: "\\", with: "\\\\").replacingOccurrences(of: "'", with: "\\'")
                let script = "document.querySelectorAll('[data-store-price=\"\(safeSku)\"]').forEach(el=>el.textContent='\(safePrice)');"
                _ = try? await self.webView.evaluateJavaScript(script)
            }
        }
    }

    func webView(
        _ webView: WKWebView,
        decidePolicyFor navigationAction: WKNavigationAction,
        decisionHandler: @escaping (WKNavigationActionPolicy) -> Void
    ) {
        guard let url = navigationAction.request.url else {
            decisionHandler(.cancel)
            return
        }
        if url.scheme?.lowercased() == "mbti-billing" {
            let currentUrl = webView.url?.absoluteString ?? ""
            if serverPort > 0 && NavigationPolicy.isLocalAppUrl(currentUrl, port: serverPort),
               let action = NavigationPolicy.parseBillingAction(url.absoluteString)
            {
                handleBillingAction(action)
            }
            decisionHandler(.cancel)
            return
        }
        if serverPort > 0 && NavigationPolicy.isLocalAppUrl(url.absoluteString, port: serverPort) {
            decisionHandler(.allow)
            return
        }
        if serverPort <= 0 && url.host == "127.0.0.1" {
            decisionHandler(.allow)
            return
        }
        UIApplication.shared.open(url)
        decisionHandler(.cancel)
    }

    func webView(
        _ webView: WKWebView,
        decidePolicyFor navigationResponse: WKNavigationResponse,
        decisionHandler: @escaping (WKNavigationResponsePolicy) -> Void
    ) {
        if let response = navigationResponse.response as? HTTPURLResponse {
            let disposition = response.value(forHTTPHeaderField: "Content-Disposition") ?? ""
            if disposition.lowercased().contains("attachment") {
                downloadFileName = fileName(from: disposition)
                if #available(iOS 14.5, *) {
                    decisionHandler(.download)
                    return
                }
            }
        }
        decisionHandler(.allow)
    }

    func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) {
        revealWebView()
        if serverPort > 0, let url = webView.url?.absoluteString {
            injectStorePricesIfNeeded(urlString: url)
            if let path = NavigationPolicy.pathForRestore(url, port: serverPort) {
                UserDefaults.standard.set(NavigationPolicy.sanitizeRestorePath(path), forKey: lastPathKey)
            }
        }
    }

    func webView(_ webView: WKWebView, didFail navigation: WKNavigation!, withError error: Error) {
        showError("页面暂时无法打开，请返回后重试。")
    }

    func webView(_ webView: WKWebView, didFailProvisionalNavigation navigation: WKNavigation!, withError error: Error) {
        let nsError = error as NSError
        if nsError.domain == NSURLErrorDomain && nsError.code == NSURLErrorCancelled {
            return
        }
        showError("页面暂时无法打开，请返回后重试。")
    }

    @available(iOS 14.5, *)
    func webView(_ webView: WKWebView, navigationResponse: WKNavigationResponse, didBecome download: WKDownload) {
        download.delegate = self
    }

    @available(iOS 14.5, *)
    func download(
        _ download: WKDownload,
        decideDestinationUsing response: URLResponse,
        suggestedFilename: String,
        completionHandler: @escaping (URL?) -> Void
    ) {
        let name = downloadFileName.isEmpty ? suggestedFilename : downloadFileName
        let safeName = name.replacingOccurrences(of: "[^A-Za-z0-9._-]", with: "_", options: .regularExpression)
        let target = FileManager.default.temporaryDirectory.appendingPathComponent(safeName)
        try? FileManager.default.removeItem(at: target)
        completionHandler(target)
    }

    @available(iOS 14.5, *)
    func downloadDidFinish(_ download: WKDownload) {
        let safeName = downloadFileName.replacingOccurrences(of: "[^A-Za-z0-9._-]", with: "_", options: .regularExpression)
        let file = FileManager.default.temporaryDirectory.appendingPathComponent(safeName)
        guard FileManager.default.fileExists(atPath: file.path) else { return }
        DispatchQueue.main.async {
            let activity = UIActivityViewController(activityItems: [file], applicationActivities: nil)
            activity.popoverPresentationController?.sourceView = self.view
            self.present(activity, animated: true)
        }
    }

    @available(iOS 14.5, *)
    func download(_ download: WKDownload, didFailWithError error: Error, resumeData: Data?) {
        DispatchQueue.main.async { self.showError("报告生成或分享失败，请稍后重试。") }
    }

    private func fileName(from disposition: String) -> String {
        let pattern = try? NSRegularExpression(pattern: "filename=\"?([^\";]+)\"?")
        let range = NSRange(disposition.startIndex..., in: disposition)
        if let match = pattern?.firstMatch(in: disposition, range: range),
           let nameRange = Range(match.range(at: 1), in: disposition)
        {
            return String(disposition[nameRange])
        }
        return "mbti-report"
    }
}
