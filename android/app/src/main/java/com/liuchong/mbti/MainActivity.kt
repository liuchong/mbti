package com.liuchong.mbti

import android.annotation.SuppressLint
import android.app.Activity
import android.content.Intent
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
    private var filePathCallback: ValueCallback<Array<Uri>>? = null
    private var playBillingManager: PlayBillingManager? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        restorePath = NavigationPolicy.sanitizeRestorePath(
            savedInstanceState?.getString(KEY_PATH)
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
                if (target.startsWith("mbti-billing://", ignoreCase = true)) {
                    val currentUrl = view.url.orEmpty()
                    if (serverPort > 0 && NavigationPolicy.isLocalAppUrl(currentUrl, serverPort)) {
                        NavigationPolicy.parseBillingAction(target)?.let(::handleBillingAction)
                    }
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
                injectPlayBillingUi(view, url)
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

    private fun handleBillingAction(action: BillingAction) {
        val manager = playBillingManager ?: return
        when (action) {
            is BillingAction.Purchase -> manager.launchPurchase(this, action.planCode)
            BillingAction.Restore -> manager.restorePurchases()
            BillingAction.Manage -> manager.openManageSubscriptions(this)
        }
    }

    private fun onBillingNotice(notice: String) {
        runOnUiThread {
            if (notice == "billing_unavailable") {
                Toast.makeText(this, getString(R.string.billing_unavailable), Toast.LENGTH_LONG).show()
                webView.evaluateJavascript(
                    "document.getElementById('offline-license-box')?.setAttribute('open','open');",
                    null
                )
                return@runOnUiThread
            }
            if (serverPort > 0) {
                webView.loadUrl("http://127.0.0.1:$serverPort/pro?notice=$notice")
            }
        }
    }

    private fun injectPlayBillingUi(view: WebView, url: String) {
        if (!url.contains("/pro")) return
        val manager = playBillingManager ?: return
        val prices = manager.localizedPrices()
        for ((plan, price) in prices) {
            val escaped = price.replace("\\", "\\\\").replace("'", "\\'")
            view.evaluateJavascript(
                "document.querySelectorAll('[data-store-price=\"$plan\"]').forEach(el=>el.textContent='$escaped');",
                null
            )
        }
        if (!manager.isPlayAvailable) {
            val hint = getString(R.string.billing_unavailable).replace("'", "\\'")
            view.evaluateJavascript(
                "(()=>{const box=document.getElementById('offline-license-box');if(box)box.setAttribute('open','open');const h=document.getElementById('play-billing-hint');if(h)h.textContent='$hint';})()",
                null
            )
        }
    }

    private fun startApplication() {
        worker.execute {
            val port = runCatching { RustBridge.startServer(filesDir.absolutePath) }.getOrDefault(-1)
            if (port <= 0 || !waitUntilHealthy(port)) {
                runOnUiThread { showError(getString(R.string.start_error)) }
                return@execute
            }
            serverPort = port
            runOnUiThread {
                playBillingManager = PlayBillingManager(this, ::onBillingNotice).also { it.start() }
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
        playBillingManager?.destroy()
        playBillingManager = null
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
