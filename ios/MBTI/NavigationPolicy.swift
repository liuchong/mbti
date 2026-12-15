import CoreGraphics
import Foundation

enum BillingAction: Equatable {
    case purchase(sku: String)
    case restore
}

enum NavigationPolicy {
    static func isLocalAppUrl(_ url: String, port: Int) -> Bool {
        guard let uri = URLComponents(string: url) else { return false }
        return uri.scheme == "http" && uri.host == "127.0.0.1" && uri.port == port
    }

    static func pathForRestore(_ url: String, port: Int) -> String? {
        guard isLocalAppUrl(url, port: port), let uri = URLComponents(string: url) else {
            return nil
        }
        let path = uri.percentEncodedPath.isEmpty ? "/" : uri.percentEncodedPath
        let query = uri.percentEncodedQuery.map { "?\($0)" } ?? ""
        let fragment = uri.percentEncodedFragment.map { "#\($0)" } ?? ""
        return path + query + fragment
    }

    static func sanitizeRestorePath(_ path: String) -> String {
        if !path.hasPrefix("/") || path.hasPrefix("//") {
            return "/"
        }
        var route = String(path.split(separator: "?", maxSplits: 1, omittingEmptySubsequences: false).first ?? Substring(path))
        route = String(route.split(separator: "#", maxSplits: 1, omittingEmptySubsequences: false).first ?? Substring(route))
        while route.hasSuffix("/") && route != "/" {
            route.removeLast()
        }
        if route.isEmpty {
            route = "/"
        }
        let allowed = [
            "/", "/auth", "/pass", "/test", "/history", "/accounts", "/types", "/compatibility",
            "/services", "/theory", "/careers", "/compare", "/circle", "/team", "/journal",
            "/pro", "/privacy", "/terms",
        ].contains(route)
            || route.hasPrefix("/report/")
            || route.hasPrefix("/type/")
            || route.hasPrefix("/compatibility/")
            || route.hasPrefix("/services/")
            || route.hasPrefix("/careers/")
            || route.hasPrefix("/compare/")
        return allowed ? path : "/"
    }

    static func parseBillingAction(_ urlString: String) -> BillingAction? {
        guard let components = URLComponents(string: urlString),
              components.scheme?.lowercased() == "mbti-billing"
        else {
            return nil
        }
        let action = (components.host ?? components.path.trimmingCharacters(in: CharacterSet(charactersIn: "/"))).lowercased()
        switch action {
        case "purchase":
            let sku = components.queryItems?.first(where: { $0.name == "sku" || $0.name == "plan" })?.value ?? ""
            if sku == "pass_30d" || sku == "pass_365d" {
                return .purchase(sku: sku)
            }
            return nil
        case "restore":
            return .restore
        default:
            return nil
        }
    }

    static func viewportTier(forWidth width: CGFloat) -> String {
        if width >= 840 {
            return "expanded"
        }
        if width >= 600 {
            return "medium"
        }
        return "compact"
    }
}
