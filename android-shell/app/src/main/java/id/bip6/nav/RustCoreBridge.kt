package id.bip6.nav

import java.net.HttpURLConnection
import java.net.URL

/**
 * Thin Kotlin façade bridging Android OS APIs to the Rust core (`libbip6_nav_core.so`)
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

    fun isNativeLoaded(): Boolean = nativeLoaded

    fun postJsonAsync(path: String, jsonBody: String) {
        Thread {
            runCatching {
                val conn = (URL("$LOCAL_BASE_URL$path").openConnection() as HttpURLConnection).apply {
                    requestMethod = "POST"
                    setRequestProperty("Content-Type", "application/json")
                    connectTimeout = 2000
                    readTimeout = 2000
                    doOutput = true
                }
                conn.outputStream.use { it.write(jsonBody.toByteArray(Charsets.UTF_8)) }
                conn.responseCode
                conn.disconnect()
            }
        }.start()
    }
}
