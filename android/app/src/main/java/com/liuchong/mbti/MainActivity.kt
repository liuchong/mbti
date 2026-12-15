package com.liuchong.mbti

import android.annotation.SuppressLint
import android.app.Activity
import android.content.Intent
import android.content.res.Configuration
import android.graphics.Color
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.view.Gravity
import android.view.View
import android.webkit.DownloadListener
import android.webkit.ValueCallback
import android.webkit.WebChromeClient
import android.webkit.WebResourceError
import android.webkit.WebResourceRequest
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.FrameLayout
import android.widget.ProgressBar
import android.widget.TextView
import android.widget.Toast
import androidx.core.content.FileProvider
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import java.io.File
import java.net.HttpURLConnection
import java.net.URL
import java.util.concurrent.Executors

class MainActivity : Activity() {
    private lateinit var webView: WebView
    private lateinit var progress: ProgressBar
    private lateinit var status: TextView
    private val worker = Executors.newSingleThreadExecutor()
    private var serverPort = -1
    private var restorePath = "/"
    private var bottomSystemInsetPx = 0
    private var pendingPaymentReturn = false
    private var filePathCallback: ValueCallback<Array<Uri>>? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        restorePath = NavigationPolicy.sanitizeRestorePath(
            resolveDeepLinkPath(intent)
                ?: savedInstanceState?.getString(KEY_PATH)
                ?: getSharedPreferences(PREFS_NAME, MODE_PRIVATE).getString(KEY_LAST_PATH, "/")
                ?: "/"
        )
        setContentView(buildContentView())
        configureWebView()
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            onBackInvokedDispatcher.registerOnBackInvokedCallback(
                android.window.OnBackInvokedDispatcher.PRIORITY_DEFAULT,
                ::handleBack
            )
        }
        startApplication()
    }

    override fun onNewIntent(intent: Intent?) {
        super.onNewIntent(intent)
        val path = resolveDeepLinkPath(intent) ?: return
        if (serverPort > 0 && ::webView.isInitialized) {
            webView.loadUrl("http://127.0.0.1:$serverPort$path")
        } else {
            restorePath = path
        }
    }

    override fun onResume() {
        super.onResume()
        if (serverPort <= 0) return
        val shouldReloadPro = pendingPaymentReturn
        pendingPaymentReturn = false
        worker.execute {
            if (RustBridge.hasCloudSession() == 1) {
                RustBridge.syncNow()
            }
            if (shouldReloadPro) {
                runOnUiThread {
                    if (::webView.isInitialized) {
                        webView.loadUrl("http://127.0.0.1:$serverPort/pro")
                    }
                }
            }
        }
    }

    override fun onConfigurationChanged(newConfig: Configuration) {
        super.onConfigurationChanged(newConfig)
        if (::webView.isInitialized) {
            injectViewportTier(webView, newConfig.screenWidthDp)
        }
    }

    private fun resolveDeepLinkPath(intent: Intent?): String? {
        val data = intent?.data ?: return null
        if (!data.scheme.equals("mbti", ignoreCase = true)) return null
        return when (data.host?.lowercase()) {
            "pay" -> "/pro"
            "auth" -> "/auth"
            else -> null
        }
    }

    private fun buildContentView(): View {
        val root = FrameLayout(this).apply { setBackgroundColor(Color.rgb(247, 246, 242)) }
        ViewCompat.setOnApplyWindowInsetsListener(root) { view, insets ->
            val bars = insets.getInsets(WindowInsetsCompat.Type.systemBars())
            val ime = insets.getInsets(WindowInsetsCompat.Type.ime())
            bottomSystemInsetPx = bars.bottom
            view.setPadding(0, bars.top, 0, maxOf(bars.bottom, ime.bottom))
            insets
        }
        webView = WebView(this).apply {
            visibility = View.INVISIBLE
            overScrollMode = View.OVER_SCROLL_NEVER
        }
        progress = ProgressBar(this)
        status = TextView(this).apply {
            text = getString(R.string.starting)
            textSize = 15f
            setTextColor(Color.rgb(52, 50, 59))
            gravity = Gravity.CENTER
        }
        root.addView(webView, FrameLayout.LayoutParams(-1, -1))
        root.addView(progress, FrameLayout.LayoutParams(56, 56, Gravity.CENTER))
        root.addView(status, FrameLayout.LayoutParams(-1, -2, Gravity.CENTER).apply {
            topMargin = 120
            marginStart = 32
            marginEnd = 32
        })
        return root
    }

    @SuppressLint("SetJavaScriptEnabled")
    private fun configureWebView() {
        webView.settings.apply {
            javaScriptEnabled = true
            domStorageEnabled = true
            userAgentString = "$userAgentString MBTIApp/1.0 (Android)"
            allowFileAccess = false
            allowContentAccess = false
            setSupportMultipleWindows(false)
            builtInZoomControls = false
            displayZoomControls = false
            mediaPlaybackRequiresUserGesture = true
            mixedContentMode = android.webkit.WebSettings.MIXED_CONTENT_NEVER_ALLOW
            safeBrowsingEnabled = true
        }
        webView.webChromeClient = object : WebChromeClient() {
            override fun onShowFileChooser(
                webView: WebView?,
                callback: ValueCallback<Array<Uri>>?,
                fileChooserParams: FileChooserParams?
            ): Boolean {
                filePathCallback?.onReceiveValue(null)
                filePathCallback = callback
                val intent = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
                    addCategory(Intent.CATEGORY_OPENABLE)
                    type = "*/*"
                    putExtra(Intent.EXTRA_MIME_TYPES, arrayOf("application/json", "text/plain"))
                }
                return runCatching {
                    @Suppress("DEPRECATION")
                    startActivityForResult(intent, REQUEST_FILE_CHOOSER)
                    true
                }.getOrElse {
                    filePathCallback?.onReceiveValue(null)
                    filePathCallback = null
                    false
                }
            }
        }
        webView.webViewClient = object : WebViewClient() {
            override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean {
                val target = request.url.toString()
                val currentUrl = view.url.orEmpty()
                if (NavigationPolicy.isSyncActionUrl(target)) {
                    if (serverPort > 0 && NavigationPolicy.isLocalAppUrl(currentUrl, serverPort)) {
                        triggerManualSync()
                    }
                    return true
                }
                if (target.startsWith("mbti-pay://", ignoreCase = true)) {
                    if (serverPort > 0 && NavigationPolicy.isLocalAppUrl(currentUrl, serverPort)) {
                        val payUrl = NavigationPolicy.parsePayLaunchUrl(target)
                        if (payUrl != null) {
                            launchExternalPayment(payUrl)
                        } else {
                            Toast.makeText(this@MainActivity, getString(R.string.payment_launch_error), Toast.LENGTH_LONG).show()
                        }
                    }
                    return true
                }
                if (NavigationPolicy.isAllowedExternalPaymentUrl(target) &&
                    !NavigationPolicy.isLocalAppUrl(target, serverPort) &&
                    !target.startsWith("https://", ignoreCase = true)
                ) {
                    launchExternalPayment(target)
                    return true
                }
                if (NavigationPolicy.isLocalAppUrl(target, serverPort)) return false
                openExternal(request.url)
                return true
            }

            override fun onPageFinished(view: WebView, url: String) {
                val bottomInsetCss = bottomSystemInsetPx / resources.displayMetrics.density
                view.evaluateJavascript(
                    "(()=>{const s=document.documentElement.style;s.setProperty('--android-bottom-inset','${bottomInsetCss}px');s.setProperty('--app-bottom-inset','0px');})()",
                    null
                )
                injectViewportTier(view, resources.configuration.screenWidthDp)
                progress.visibility = View.GONE
                status.visibility = View.GONE
                webView.visibility = View.VISIBLE
                NavigationPolicy.pathForRestore(url, serverPort)?.let { path ->
                    getSharedPreferences(PREFS_NAME, MODE_PRIVATE)
                        .edit()
                        .putString(KEY_LAST_PATH, NavigationPolicy.sanitizeRestorePath(path))
                        .apply()
                }
            }

            override fun onReceivedError(
                view: WebView,
                request: WebResourceRequest,
                error: WebResourceError
            ) {
                if (request.isForMainFrame) showError(getString(R.string.page_error))
            }
        }
        webView.setDownloadListener(DownloadListener { url, _, _, _, _ -> downloadAndShare(url) })
    }

    private fun injectViewportTier(view: WebView, screenWidthDp: Int) {
        val tier = NavigationPolicy.viewportTierForWidthDp(screenWidthDp)
        view.evaluateJavascript(
            "document.documentElement.dataset.viewport='$tier';",
            null
        )
    }

    private fun triggerManualSync() {
        worker.execute {
            val code = RustBridge.syncNow()
            runOnUiThread {
                val msg = if (code == 0) getString(R.string.sync_done) else getString(R.string.sync_failed)
                Toast.makeText(this, msg, Toast.LENGTH_SHORT).show()
                if (code == 0 && serverPort > 0) {
                    webView.loadUrl("http://127.0.0.1:$serverPort/accounts?notice=synced")
                }
            }
        }
    }

    private fun launchExternalPayment(url: String) {
        pendingPaymentReturn = true
        runCatching {
            startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url)))
        }.onFailure {
            pendingPaymentReturn = false
            Toast.makeText(this, getString(R.string.payment_launch_error), Toast.LENGTH_LONG).show()
        }
    }

    private fun startApplication() {
        worker.execute {
            val port = runCatching {
                RustBridge.startServer(filesDir.absolutePath, BuildConfig.MBTI_CLOUD_BASE_URL)
            }.getOrDefault(-1)
            if (port <= 0 || !waitUntilHealthy(port)) {
                runOnUiThread { showError(getString(R.string.start_error)) }
                return@execute
            }
            serverPort = port
            runOnUiThread {
                val target = "http://127.0.0.1:$port${NavigationPolicy.sanitizeRestorePath(restorePath)}"
                webView.loadUrl(target)
            }
        }
    }

    private fun waitUntilHealthy(port: Int): Boolean {
        repeat(40) {
            val healthy = runCatching {
                val connection = URL("http://127.0.0.1:$port/health").openConnection() as HttpURLConnection
                connection.connectTimeout = 250
                connection.readTimeout = 250
                connection.responseCode == 200
            }.getOrDefault(false)
            if (healthy) return true
            Thread.sleep(50)
        }
        return false
    }

    private fun openExternal(uri: Uri) {
        runCatching { startActivity(Intent(Intent.ACTION_VIEW, uri)) }
    }

    private fun downloadAndShare(url: String) {
        if (!NavigationPolicy.isLocalAppUrl(url, serverPort)) return
        worker.execute {
            runCatching {
                val connection = URL(url).openConnection() as HttpURLConnection
                if (connection.responseCode !in 200..299) {
                    throw IllegalStateException("HTTP ${connection.responseCode}")
                }
                val disposition = connection.getHeaderField("Content-Disposition").orEmpty()
                val fileName = Regex("filename=\"?([^\";]+)").find(disposition)?.groupValues?.get(1)
                    ?: "mbti-report"
                val target = File(cacheDir, fileName.replace(Regex("[^A-Za-z0-9._-]"), "_"))
                connection.inputStream.use { input -> target.outputStream().use(input::copyTo) }
                val uri = FileProvider.getUriForFile(this, "$packageName.files", target)
                val share = Intent(Intent.ACTION_SEND).apply {
                    type = connection.contentType?.substringBefore(';')?.trim()
                        ?.ifEmpty { "application/octet-stream" }
                        ?: "application/octet-stream"
                    putExtra(Intent.EXTRA_STREAM, uri)
                    addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
                }
                runOnUiThread { startActivity(Intent.createChooser(share, getString(R.string.share_report))) }
            }.onFailure {
                runOnUiThread {
                    Toast.makeText(this, getString(R.string.download_error), Toast.LENGTH_LONG).show()
                }
            }
        }
    }

    private fun showError(message: String) {
        progress.visibility = View.GONE
        webView.visibility = View.GONE
        status.visibility = View.VISIBLE
        status.text = message
    }

    @Deprecated("Framework callback retained for Android 8–12 compatibility")
    override fun onBackPressed() {
        handleBack()
    }

    @Suppress("DEPRECATION")
    private fun fallbackNavigateBack() {
        if (::webView.isInitialized && webView.canGoBack()) {
            webView.goBack()
        } else {
            super.onBackPressed()
        }
    }

    private fun handleBack() {
        if (!::webView.isInitialized || webView.visibility != View.VISIBLE) {
            fallbackNavigateBack()
            return
        }
        webView.evaluateJavascript(
            "(function(){try{return Boolean(window.__mbtiHandleBack&&window.__mbtiHandleBack());}catch(e){return false;}})()"
        ) { result ->
            if (result != "true") {
                fallbackNavigateBack()
            }
        }
    }

    override fun onSaveInstanceState(outState: Bundle) {
        if (serverPort > 0) {
            NavigationPolicy.pathForRestore(webView.url.orEmpty(), serverPort)?.let {
                outState.putString(KEY_PATH, it)
            }
        }
        super.onSaveInstanceState(outState)
    }

    @Deprecated("Framework callback retained for WebView file chooser compatibility")
    @Suppress("DEPRECATION")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        if (requestCode == REQUEST_FILE_CHOOSER) {
            val result = if (resultCode == RESULT_OK && data?.data != null) {
                arrayOf(data.data!!)
            } else {
                null
            }
            filePathCallback?.onReceiveValue(result)
            filePathCallback = null
            return
        }
        super.onActivityResult(requestCode, resultCode, data)
    }

    override fun onDestroy() {
        filePathCallback?.onReceiveValue(null)
        filePathCallback = null
        webView.destroy()
        worker.shutdownNow()
        super.onDestroy()
    }

    companion object {
        private const val KEY_PATH = "current_path"
        private const val PREFS_NAME = "mbti-native-state"
        private const val KEY_LAST_PATH = "last_trusted_path"
        private const val REQUEST_FILE_CHOOSER = 4102
    }
}
