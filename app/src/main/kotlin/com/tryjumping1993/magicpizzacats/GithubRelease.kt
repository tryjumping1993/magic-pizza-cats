package com.tryjumping1993.magicpizzacats

import org.json.JSONObject
import java.io.ByteArrayOutputStream
import java.io.File
import java.io.IOException
import java.io.InputStream
import java.io.OutputStream
import java.net.HttpURLConnection
import java.net.URL
import java.security.MessageDigest

@ConsistentCopyVisibility
internal data class GithubRelease private constructor(
    val tag: String,
    val versionCode: Long,
    val size: Long,
    val sha256: String,
) {
    val versionName get() = tag.removePrefix("v")
    val assetName get() = "MagicPizzaCats-Android-$tag.apk"
    val downloadUrl get() = "$RELEASES/download/$tag/$assetName"

    fun cacheEntry() = JSONObject()
        .put("tag", tag)
        .put("size", size)
        .put("sha256", sha256)
        .toString()

    companion object {
        private const val RELEASES = "https://github.com/tryjumping1993/magic-pizza-cats/releases"
        private const val MAX_APK_BYTES = 64L * 1024 * 1024
        private val versionTag = Regex("""v(0|[1-9][0-9]{0,3})\.(0|[1-9][0-9]{0,2})\.(0|[1-9][0-9]{0,2})""")
        private val sha256Pattern = Regex("[0-9a-f]{64}")

        fun fromLatest(json: JSONObject, installedCode: Long): GithubRelease? {
            if (json.getBoolean("draft") || json.getBoolean("prerelease")) return null
            val tag = json.getString("tag_name")
            val code = versionCode(tag) ?: return null
            if (code <= installedCode) return null

            val assets = json.getJSONArray("assets")
            val expectedName = "MagicPizzaCats-Android-$tag.apk"
            val matches = (0 until assets.length()).map(assets::getJSONObject)
                .filter { it.optString("name") == expectedName && it.optString("state") == "uploaded" }
            val asset = matches.singleOrNull() ?: throw IOException("Expected one release APK")
            val digest = asset.optString("digest")
            val release = validated(tag, code, asset.getLong("size"), digest.removePrefix("sha256:"))
            if (digest != "sha256:${release.sha256}" ||
                asset.getString("browser_download_url") != release.downloadUrl
            ) {
                throw IOException("Invalid release asset metadata")
            }
            return release
        }

        fun fromCache(entry: String, installedCode: Long): GithubRelease? {
            val json = JSONObject(entry)
            val tag = json.getString("tag")
            val code = versionCode(tag) ?: return null
            if (code <= installedCode) return null
            return validated(tag, code, json.getLong("size"), json.getString("sha256"))
        }

        private fun versionCode(tag: String): Long? {
            val match = versionTag.matchEntire(tag) ?: return null
            val (major, minor, patch) = match.destructured
            return (major.toLong() * 1_000_000 + minor.toLong() * 1_000 + patch.toLong())
                .takeIf { it in 1..2_100_000_000 }
        }

        private fun validated(tag: String, code: Long, size: Long, hash: String): GithubRelease {
            if (size !in 1..MAX_APK_BYTES || !sha256Pattern.matches(hash)) {
                throw IOException("Invalid release size or checksum")
            }
            return GithubRelease(tag, code, size, hash)
        }
    }
}

internal class GithubReleaseClient {
    fun latest(installedCode: Long): GithubRelease? =
        request(LATEST, setOf("api.github.com"), "application/vnd.github+json") { connection ->
            if (connection.responseCode == HttpURLConnection.HTTP_NOT_FOUND) return@request null
            requireSuccess(connection)
            val bytes = ByteArrayOutputStream()
            connection.inputStream.use { copyLimited(it, bytes, limit = 512 * 1024L) }
            GithubRelease.fromLatest(JSONObject(bytes.toString("UTF-8")), installedCode)
        }

    fun download(release: GithubRelease, destination: File) {
        val digest = MessageDigest.getInstance("SHA-256")
        val size = request(release.downloadUrl, DOWNLOAD_HOSTS, "application/octet-stream") { connection ->
            requireSuccess(connection)
            connection.inputStream.use { input ->
                destination.outputStream().use { output -> copyLimited(input, output, release.size, digest) }
            }
        }

        if (size != release.size || digest.hex() != release.sha256) {
            throw IOException("Release APK checksum mismatch")
        }
    }

    fun matches(release: GithubRelease, apk: File): Boolean {
        if (!apk.isFile || apk.length() != release.size) return false
        val digest = MessageDigest.getInstance("SHA-256")
        val size = apk.inputStream().use { copyLimited(it, null, release.size, digest) }
        return size == release.size && digest.hex() == release.sha256
    }

    private fun requireSuccess(connection: HttpURLConnection) {
        if (connection.responseCode != HttpURLConnection.HTTP_OK) {
            throw IOException("GitHub returned HTTP ${connection.responseCode}")
        }
    }

    private fun <T> request(
        address: String,
        hosts: Set<String>,
        accept: String,
        read: (HttpURLConnection) -> T,
    ): T {
        var url = URL(address)
        repeat(5) {
            if (url.protocol != "https" || url.host !in hosts || url.userInfo != null || url.port !in setOf(-1, 443)) {
                throw IOException("Unexpected GitHub URL")
            }
            val connection = (url.openConnection() as HttpURLConnection).apply {
                instanceFollowRedirects = false
                connectTimeout = 15_000
                readTimeout = 15_000
                setRequestProperty("Accept", accept)
                setRequestProperty("User-Agent", "MagicPizzaCats-Android")
            }
            try {
                if (connection.responseCode !in 300..399) return read(connection)
                val location = connection.getHeaderField("Location") ?: throw IOException("Missing GitHub redirect")
                url = URL(url, location)
            } finally {
                connection.disconnect()
            }
        }
        throw IOException("Too many GitHub redirects")
    }

    private fun copyLimited(
        input: InputStream,
        output: OutputStream?,
        limit: Long,
        digest: MessageDigest? = null,
    ): Long {
        val buffer = ByteArray(16 * 1024)
        var size = 0L
        while (true) {
            val count = input.read(buffer)
            if (count < 0) return size
            size += count
            if (size > limit) throw IOException("GitHub response exceeded its size limit")
            output?.write(buffer, 0, count)
            digest?.update(buffer, 0, count)
        }
    }

    private fun MessageDigest.hex() = digest().joinToString("") { "%02x".format(it) }

    private companion object {
        const val LATEST = "https://api.github.com/repos/tryjumping1993/magic-pizza-cats/releases/latest"
        val DOWNLOAD_HOSTS = setOf("github.com", "release-assets.githubusercontent.com", "objects.githubusercontent.com")
    }
}
