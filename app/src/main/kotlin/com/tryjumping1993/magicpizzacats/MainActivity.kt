package com.tryjumping1993.magicpizzacats

import android.app.Activity
import android.app.AlertDialog
import android.content.ActivityNotFoundException
import android.content.Intent
import android.content.pm.ApplicationInfo
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.provider.Settings
import android.view.View
import android.view.WindowInsets
import android.view.WindowInsetsController
import android.view.WindowManager
import android.webkit.WebChromeClient
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebView
import android.widget.FrameLayout
import android.window.OnBackInvokedDispatcher
import androidx.core.content.FileProvider
import androidx.webkit.JavaScriptReplyProxy
import androidx.webkit.WebViewAssetLoader
import androidx.webkit.WebViewCompat
import androidx.webkit.WebViewFeature

class MainActivity : Activity() {
    private lateinit var webView: WebView
    private var backInProgress = false
    private var exitDialog: AlertDialog? = null
    private var updater: ReleaseUpdater? = null
    private var updateReply: JavaScriptReplyProxy? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        val loader = WebViewAssetLoader.Builder()
            .addPathHandler("/assets/", WebViewAssetLoader.AssetsPathHandler(this))
            .build()

        val root = FrameLayout(this).apply {
            setBackgroundColor(0xff1a0f09.toInt())
            setOnApplyWindowInsetsListener { view, insets ->
                val cutout = if (Build.VERSION.SDK_INT >= 28) insets.displayCutout else null
                view.setPadding(
                    cutout?.safeInsetLeft ?: 0,
                    cutout?.safeInsetTop ?: 0,
                    cutout?.safeInsetRight ?: 0,
                    cutout?.safeInsetBottom ?: 0,
                )
                insets
            }
        }
        webView = WebView(this).apply {
            setBackgroundColor(0xff1a0f09.toInt())
            settings.javaScriptEnabled = true
            settings.domStorageEnabled = true
            settings.allowFileAccess = false
            settings.allowContentAccess = false
            settings.mediaPlaybackRequiresUserGesture = false
            webChromeClient = WebChromeClient()
            webViewClient = object : android.webkit.WebViewClient() {
                override fun shouldInterceptRequest(
                    view: WebView,
                    request: WebResourceRequest,
                ): WebResourceResponse? = loader.shouldInterceptRequest(request.url)

                override fun shouldOverrideUrlLoading(
                    view: WebView,
                    request: WebResourceRequest,
                ): Boolean = request.url.toString() != GAME_URL
            }
        }

        val isDebug = applicationInfo.flags and ApplicationInfo.FLAG_DEBUGGABLE != 0
        WebView.setWebContentsDebuggingEnabled(isDebug)
        if (!isDebug) connectUpdater()
        root.addView(webView, FrameLayout.LayoutParams(-1, -1))
        setContentView(root)
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        hideSystemBars()
        webView.loadUrl(GAME_URL)

        if (Build.VERSION.SDK_INT >= 33) {
            onBackInvokedDispatcher.registerOnBackInvokedCallback(
                OnBackInvokedDispatcher.PRIORITY_DEFAULT,
                ::handleBack,
            )
        }
    }

    override fun onResume() {
        super.onResume()
        webView.onResume()
        updater?.check()
    }

    private fun connectUpdater() {
        if (!WebViewFeature.isFeatureSupported(WebViewFeature.WEB_MESSAGE_LISTENER)) return
        val releaseUpdater = ReleaseUpdater(this) { state -> updateReply?.postMessage(state.json()) }
        updater = releaseUpdater
        WebViewCompat.addWebMessageListener(webView, "mpcUpdates", setOf(GAME_ORIGIN)) { _, message, origin, isMainFrame, reply ->
            if (!isMainFrame || origin.toString() != GAME_ORIGIN) return@addWebMessageListener
            updateReply = reply
            when (message.data) {
                "status" -> reply.postMessage(releaseUpdater.state.json())
                "check" -> releaseUpdater.check(force = true)
                "install" -> requestUpdateInstall()
            }
        }
    }

    @Suppress("DEPRECATION")
    private fun requestUpdateInstall() {
        val releaseUpdater = updater ?: return
        val apk = releaseUpdater.apkForInstall()
        if (apk == null) {
            releaseUpdater.check(force = true)
            return
        }

        try {
            if (!packageManager.canRequestPackageInstalls()) {
                releaseUpdater.permissionNeeded()
                startActivityForResult(Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:$packageName")), UPDATE_PERMISSION)
                return
            }
            val uri = FileProvider.getUriForFile(this, "$packageName.updates", apk)
            startActivity(Intent(Intent.ACTION_INSTALL_PACKAGE, uri).apply {
                addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
            })
        } catch (_: ActivityNotFoundException) {
            releaseUpdater.installationFailed()
        } catch (_: SecurityException) {
            releaseUpdater.installationFailed()
        }
    }

    @Suppress("DEPRECATION", "OVERRIDE_DEPRECATION")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (requestCode == UPDATE_PERMISSION && packageManager.canRequestPackageInstalls()) {
            requestUpdateInstall()
        }
    }

    override fun onPause() {
        webView.onPause()
        super.onPause()
    }

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if (hasFocus) hideSystemBars()
    }

    @Suppress("DEPRECATION")
    private fun hideSystemBars() {
        if (Build.VERSION.SDK_INT >= 30) {
            window.insetsController?.apply {
                systemBarsBehavior = WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
                hide(WindowInsets.Type.systemBars())
            }
        } else {
            window.decorView.systemUiVisibility = View.SYSTEM_UI_FLAG_FULLSCREEN or
                View.SYSTEM_UI_FLAG_HIDE_NAVIGATION or View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
        }
    }

    @Suppress("DEPRECATION", "OVERRIDE_DEPRECATION")
    override fun onBackPressed() {
        handleBack()
    }

    private fun handleBack() {
        if (backInProgress || exitDialog?.isShowing == true) return
        backInProgress = true
        webView.evaluateJavascript("window.magicPizzaCatsBack?.() === true") { handled ->
            backInProgress = false
            if (handled != "true" && !isFinishing && !isDestroyed) {
                exitDialog = AlertDialog.Builder(this)
                    .setMessage(R.string.exit_game)
                    .setNegativeButton(R.string.keep_playing, null)
                    .setPositiveButton(R.string.exit) { _, _ -> finish() }
                    .show()
            }
        }
    }

    override fun onDestroy() {
        updater?.close()
        updateReply = null
        exitDialog?.dismiss()
        (webView.parent as FrameLayout).removeView(webView)
        webView.destroy()
        super.onDestroy()
    }

    private companion object {
        const val GAME_ORIGIN = "https://appassets.androidplatform.net"
        const val GAME_URL = "$GAME_ORIGIN/assets/game/index.html"
        const val UPDATE_PERMISSION = 400
    }
}
