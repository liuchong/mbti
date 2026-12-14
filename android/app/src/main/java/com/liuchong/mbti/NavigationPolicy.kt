package com.liuchong.mbti

import java.net.URI

sealed class BillingAction {
    data class Purchase(val planCode: String) : BillingAction()
    data object Restore : BillingAction()
    data object Manage : BillingAction()
}

internal object NavigationPolicy {
    fun isLocalAppUrl(url: String, port: Int): Boolean = runCatching {
        val uri = URI(url)
        uri.scheme == "http" && uri.host == "127.0.0.1" && uri.port == port
    }.getOrDefault(false)

    fun pathForRestore(url: String, port: Int): String? {
        if (!isLocalAppUrl(url, port)) return null
        val uri = URI(url)
        val query = uri.rawQuery?.let { "?$it" }.orEmpty()
        val fragment = uri.rawFragment?.let { "#$it" }.orEmpty()
        return "${uri.rawPath.ifBlank { "/" }}$query$fragment"
    }

    fun sanitizeRestorePath(path: String): String {
        if (!path.startsWith("/") || path.startsWith("//")) return "/"
        val route = path.substringBefore('?').substringBefore('#').trimEnd('/').ifEmpty { "/" }
        val allowed = route in setOf(
            "/", "/test", "/history", "/accounts", "/types", "/compatibility", "/services", "/theory",
            "/careers", "/compare", "/circle", "/team", "/journal", "/pro", "/privacy", "/terms"
        ) || route.startsWith("/report/") || route.startsWith("/type/") ||
            route.startsWith("/compatibility/") || route.startsWith("/services/") ||
            route.startsWith("/careers/") || route.startsWith("/compare/")
        return if (allowed) path else "/"
    }

    fun parseBillingAction(url: String): BillingAction? = runCatching {
        val uri = URI(url)
        if (!uri.scheme.equals("mbti-billing", ignoreCase = true)) return null
        when (uri.host?.lowercase()) {
            "purchase" -> {
                val plan = uri.rawQuery
                    ?.split('&')
                    ?.mapNotNull { pair ->
                        val idx = pair.indexOf('=')
                        if (idx <= 0) null else pair.substring(0, idx) to pair.substring(idx + 1)
                    }
                    ?.firstOrNull { it.first == "plan" }
                    ?.second
                if (plan == "pro_annual" || plan == "pro_lifetime") {
                    BillingAction.Purchase(plan)
                } else {
                    null
                }
            }
            "restore" -> BillingAction.Restore
            "manage" -> BillingAction.Manage
            else -> null
        }
    }.getOrNull()
}
