package com.tryjumping1993.magicpizzacats

import android.content.Context
import android.content.pm.ApplicationInfo
import android.content.pm.PackageInfo
import android.content.pm.PackageManager
import android.content.pm.Signature
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.util.Log
import androidx.core.content.FileProvider
import org.json.JSONObject
import java.io.File
import java.io.IOException
import java.util.concurrent.Executors

internal class ReleaseUpdater(
    context: Context,
    private val onState: (State) -> Unit,
) {
    enum class Status { IDLE, CHECKING, DOWNLOADING, CURRENT, READY, FAILED, PERMISSION, INSTALL_FAILED }

    data class State(val status: Status, val installed: String, val available: String? = null) {
        fun json(): String = JSONObject()
            .put("status", status.name.lowercase())
            .put("installed", installed)
            .put("available", available ?: JSONObject.NULL)
            .toString()
    }

    private data class ReadyApk(val release: GithubRelease, val file: File)

    private val app = context.applicationContext
    private val packages = app.packageManager
    private val installed = installedPackage()
    private val installedVersion = installed.versionName.orEmpty()
    private val installedCode = installed.code()
    private val directory = File(app.cacheDir, "updates")
    private val preferences = app.getSharedPreferences("github-updates", Context.MODE_PRIVATE)
    private val main = Handler(Looper.getMainLooper())
    private val client = GithubReleaseClient()

    @Volatile private var closed = false
    private var running = false
    private var restored = false
    private var lastAttempt = -RETRY_INTERVAL
    private var ready: ReadyApk? = null

    var state = State(Status.IDLE, installedVersion)
        private set

    fun check(force: Boolean = false) {
        if (running || closed) return
        val now = SystemClock.elapsedRealtime()
        if (!force && restored && now - lastAttempt < RETRY_INTERVAL) return
        val elapsed = System.currentTimeMillis() - preferences.getLong(LAST_CHECK, 0)
        val due = force || elapsed !in 0 until CHECK_INTERVAL

        if (!due && restored && (ready == null || ready?.file?.isFile == true)) return
        running = true
        lastAttempt = now
        if (due) setStatus(Status.CHECKING)

        // Serialize access to the cache even if Android recreates the activity during a download.
        worker.execute {
            if (closed) return@execute
            var available: ReadyApk? = null
            try {
                val hadCachedUpdate = preferences.contains(CACHED)
                available = loadCached()
                if (due || (hadCachedUpdate && available == null)) {
                    val release = client.latest(installedCode)
                    available = when {
                        release == null -> {
                            clearCache()
                            null
                        }
                        available?.release == release -> available
                        else -> stage(release)
                    }
                    preferences.edit().putLong(LAST_CHECK, System.currentTimeMillis()).apply()
                }
                val result = available
                complete(result, if (result == null) Status.CURRENT else Status.READY)
            } catch (error: Exception) {
                Log.w(TAG, "Update check failed (${error.javaClass.simpleName})")
                complete(available, if (available == null) Status.FAILED else Status.READY)
            }
        }
    }

    fun apkForInstall(): File? = ready?.file?.takeIf(File::isFile)

    fun permissionNeeded() = setStatus(Status.PERMISSION, ready?.release)

    fun installationFailed() = setStatus(Status.INSTALL_FAILED, ready?.release)

    fun close() {
        closed = true
    }

    private fun stage(release: GithubRelease): ReadyApk {
        main.post { if (!closed) setStatus(Status.DOWNLOADING, release) }
        if (!directory.isDirectory && !directory.mkdirs()) throw IOException("Could not open update cache")
        val partial = File.createTempFile("download-", ".part.apk", directory)
        try {
            client.download(release, partial)
            verifyPackage(release, partial)
            val apk = fileFor(release)
            if (!partial.renameTo(apk)) throw IOException("Could not store the update")
            preferences.edit().putString(CACHED, release.cacheEntry()).apply()
            directory.listFiles()?.filter { it.extension == "apk" && it != apk }?.forEach { it.delete() }
            return ReadyApk(release, apk)
        } finally {
            partial.delete()
        }
    }

    private fun loadCached(): ReadyApk? {
        val entry = preferences.getString(CACHED, null) ?: return null
        return try {
            val release = GithubRelease.fromCache(entry, installedCode)
            if (release == null) {
                clearCache()
                return null
            }
            val apk = fileFor(release)
            if (!client.matches(release, apk)) {
                clearCache()
                return null
            }
            verifyPackage(release, apk)
            ReadyApk(release, apk)
        } catch (_: Exception) {
            clearCache()
            null
        }
    }

    private fun clearCache() {
        directory.listFiles()?.filter { it.extension == "apk" || it.extension == "part" }?.forEach { it.delete() }
        preferences.edit().remove(CACHED).apply()
    }

    private fun fileFor(release: GithubRelease) = File(directory, release.assetName)

    @Suppress("DEPRECATION")
    private fun verifyPackage(release: GithubRelease, apk: File) {
        val candidate = packages.getPackageArchiveInfo(apk.absolutePath, signatureFlags)
            ?: throw IOException("Invalid update APK")
        val existingSigners = installed.signers()
        val appInfo = candidate.applicationInfo ?: throw IOException("Missing update app metadata")
        if (candidate.packageName != app.packageName || candidate.code() != release.versionCode ||
            candidate.versionName != release.versionName || candidate.code() <= installedCode ||
            appInfo.flags and ApplicationInfo.FLAG_DEBUGGABLE != 0 ||
            existingSigners.isEmpty() || candidate.signers() != existingSigners
        ) {
            throw IOException("APK does not match the installed release")
        }
    }

    @Suppress("DEPRECATION")
    private fun installedPackage(): PackageInfo = packages.getPackageInfo(app.packageName, signatureFlags)

    @Suppress("DEPRECATION")
    private fun PackageInfo.code(): Long =
        if (Build.VERSION.SDK_INT >= 28) longVersionCode else versionCode.toLong()

    @Suppress("DEPRECATION")
    private fun PackageInfo.signers(): Set<Signature> =
        (if (Build.VERSION.SDK_INT >= 28) signingInfo?.apkContentsSigners else signatures).orEmpty().toSet()

    private fun complete(apk: ReadyApk?, status: Status) {
        main.post {
            if (closed) return@post
            running = false
            restored = true
            ready = apk
            setStatus(status, apk?.release)
        }
    }

    private fun setStatus(status: Status, release: GithubRelease? = null) {
        state = State(status, installedVersion, release?.versionName)
        onState(state)
    }

    private companion object {
        const val TAG = "ReleaseUpdater"
        const val CACHED = "cached"
        const val LAST_CHECK = "last-check"
        const val CHECK_INTERVAL = 6L * 60 * 60 * 1000
        const val RETRY_INTERVAL = 60_000L
        val worker = Executors.newSingleThreadExecutor()

        @Suppress("DEPRECATION")
        val signatureFlags =
            if (Build.VERSION.SDK_INT >= 28) PackageManager.GET_SIGNING_CERTIFICATES else PackageManager.GET_SIGNATURES
    }
}

class UpdateFileProvider : FileProvider()
