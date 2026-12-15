package com.liuchong.mbti

import java.net.URI
import java.net.URLDecoder
import java.nio.charset.StandardCharsets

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
            "/", "/auth", "/pass", "/test", "/history", "/accounts", "/types", "/compatibility",
            "/services", "/theory", "/careers", "/compare", "/circle", "/team", "/journal",
            "/pro", "/privacy", "/terms"
        ) || route.startsWith("/report/") || route.startsWith("/type/") ||
            route.startsWith("/compatibility/") || route.startsWith("/services/") ||
            route.startsWith("/careers/") || route.startsWith("/compare/")
        return if (allowed) path else "/"
    }

    fun isSyncActionUrl(url: String): Boolean =
        url.equals("mbti-sync://now", ignoreCase = true)

    fun parsePayLaunchUrl(url: String): String? = runCatching {
        val uri = URI(url)
        if (!uri.scheme.equals("mbti-pay", ignoreCase = true)) return null
        val raw = uri.rawQuery
            ?.split('&')
            ?.mapNotNull { pair ->
                val idx = pair.indexOf('=')
                if (idx <= 0) null
                else pair.substring(0, idx) to URLDecoder.decode(pair.substring(idx + 1), StandardCharsets.UTF_8)
            }
            ?.firstOrNull { it.first == "url" }
            ?.second
            ?.trim()
            ?: return null
        if (isAllowedExternalPaymentUrl(raw)) raw else null
    }.getOrNull()

    fun isAllowedExternalPaymentUrl(url: String): Boolean = runCatching {
        val uri = URI(url)
        when (uri.scheme?.lowercase()) {
            "https", "alipays", "alipay", "weixin" -> true
            else -> false
        }
    }.getOrDefault(false)

    fun viewportTierForWidthDp(widthDp: Int): String = when {
        widthDp >= 840 -> "expanded"
        widthDp >= 600 -> "medium"
        else -> "compact"
    }
}
