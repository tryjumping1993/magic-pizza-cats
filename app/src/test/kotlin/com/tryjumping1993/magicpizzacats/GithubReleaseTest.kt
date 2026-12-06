package com.tryjumping1993.magicpizzacats

import org.json.JSONArray
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test
import java.io.IOException

class GithubReleaseTest {
    @Test
    fun selectsTheSignedAssetNameAndRoundTripsTheCache() {
        val update = GithubRelease.fromLatest(release(), installedCode = 999)!!
        assertEquals(1000L, update.versionCode)
        assertEquals("0.1.0", update.versionName)
        assertEquals("MagicPizzaCats-Android-v0.1.0.apk", update.assetName)
        assertEquals(update, GithubRelease.fromCache(update.cacheEntry(), installedCode = 999))
        assertNull(GithubRelease.fromCache(update.cacheEntry(), installedCode = 1000))
    }

    @Test
    fun skipsSameOrOlderVersionsAndUnpublishedReleases() {
        assertNull(GithubRelease.fromLatest(release(), installedCode = 1000))
        assertNull(GithubRelease.fromLatest(release(), installedCode = 1001))
        assertNull(GithubRelease.fromLatest(release().put("draft", true), installedCode = 1))
        assertNull(GithubRelease.fromLatest(release().put("prerelease", true), installedCode = 1))
        assertNull(GithubRelease.fromLatest(release().put("tag_name", "v0.1.0-rc.1"), installedCode = 1))
    }

    @Test(expected = IOException::class)
    fun refusesDebugOnlyReleases() {
        val debugOnly = release().put("assets", JSONArray().put(asset("-debug")))
        GithubRelease.fromLatest(debugOnly, installedCode = 1)
    }

    @Test(expected = IOException::class)
    fun rejectsDownloadUrlsOutsideThisRepository() {
        val apk = asset().put("browser_download_url", "https://github.com/other/repo/releases/download/v0.1.0/update.apk")
        GithubRelease.fromLatest(release().put("assets", JSONArray().put(apk)), installedCode = 1)
    }

    @Test(expected = IOException::class)
    fun requiresAReleaseAssetChecksum() {
        val apk = asset().put("digest", JSONObject.NULL)
        GithubRelease.fromLatest(release().put("assets", JSONArray().put(apk)), installedCode = 1)
    }

    private fun release() = JSONObject()
        .put("draft", false)
        .put("prerelease", false)
        .put("tag_name", "v0.1.0")
        .put("assets", JSONArray().put(asset("-debug")).put(asset()))

    private fun asset(suffix: String = ""): JSONObject {
        val name = "MagicPizzaCats-Android-v0.1.0$suffix.apk"
        return JSONObject()
            .put("name", name)
            .put("state", "uploaded")
            .put("size", 123_456)
            .put("digest", "sha256:" + "a".repeat(64))
            .put("browser_download_url", "https://github.com/tryjumping1993/magic-pizza-cats/releases/download/v0.1.0/$name")
    }
}
