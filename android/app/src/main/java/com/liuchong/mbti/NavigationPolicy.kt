package com.liuchong.mbti

import java.net.URI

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
}
