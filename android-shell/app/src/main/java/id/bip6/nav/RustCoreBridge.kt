package id.bip6.nav

import java.net.HttpURLConnection
import java.net.URL

/**
 * Thin Kotlin façade bridging Android OS APIs to the embedded Rust core (`libbip6_nav_core.so`)
 * and its local loopback Axum server (`http://127.0.0.1:8765`).
 */
object RustCoreBridge {
    const val LOCAL_BASE_URL = "http://127.0.0.1:8765"

    @Volatile
    private var nativeLoaded = false

    init {
        nativeLoaded = try {
            System.loadLibrary("bip6_nav_core")
            true
        } catch (_: UnsatisfiedLinkError) {
            false
        }
    }

    private external fun nativeStartServer(mbtilesPath: String): Boolean
    private external fun nativeIsRunning(): Boolean

    fun isNativeLoaded(): Boolean = nativeLoaded

    fun isServerRunning(): Boolean =
        if (nativeLoaded) runCatching { nativeIsRunning() }.getOrDefault(false) else false

    fun ensureServerStarted(mbtilesPath: String): Boolean =
        if (nativeLoaded) runCatching { nativeStartServer(mbtilesPath) }.getOrDefault(false) else false

    fun getJsonAsync(path: String, callback: (String?) -> Unit) {
        Thread {
            val result = runCatching {
                val conn = (URL("$LOCAL_BASE_URL$path").openConnection() as HttpURLConnection).apply {
                    requestMethod = "GET"
                    connectTimeout = 5000
                    readTimeout = 8000
                }
                val body = if (conn.responseCode in 200..299) {
                    conn.inputStream.bufferedReader().use { it.readText() }
                } else {
                    null
                }
                conn.disconnect()
                body
            }.getOrNull()
            callback(result)
        }.start()
    }

    fun postJsonAsync(path: String, jsonBody: String, callback: ((String?) -> Unit)? = null) {
        Thread {
            val result = runCatching {
                val conn = (URL("$LOCAL_BASE_URL$path").openConnection() as HttpURLConnection).apply {
                    requestMethod = "POST"
                    setRequestProperty("Content-Type", "application/json")
                    connectTimeout = 5000
                    readTimeout = 10000
                    doOutput = true
                }
                conn.outputStream.use { it.write(jsonBody.toByteArray(Charsets.UTF_8)) }
                val body = if (conn.responseCode in 200..299) {
                    conn.inputStream.bufferedReader().use { it.readText() }
                } else {
                    null
                }
                conn.disconnect()
                body
            }.getOrNull()
            callback?.invoke(result)
        }.start()
    }
}
