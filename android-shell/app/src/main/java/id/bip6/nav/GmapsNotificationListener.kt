package id.bip6.nav

import android.app.Notification
import android.service.notification.NotificationListenerService
import android.service.notification.StatusBarNotification
import org.json.JSONObject

/**
 * Dual-Engine Google Maps & Waze Notification Bridge.
 * Forwards live traffic turn instructions into Rust core (`POST /api/gmaps-notify`).
 */
class GmapsNotificationListener : NotificationListenerService() {
    override fun onNotificationPosted(sbn: StatusBarNotification) {
        val pkg = sbn.packageName ?: return
        if (pkg != "com.google.android.apps.maps" && pkg != "com.waze") return

        val extras = sbn.notification.extras ?: return
        val title = extras.getCharSequence(Notification.EXTRA_TITLE)?.toString().orEmpty()
        val text = extras.getCharSequence(Notification.EXTRA_TEXT)?.toString().orEmpty()
        val subtext = extras.getCharSequence(Notification.EXTRA_SUB_TEXT)?.toString().orEmpty()
        if (title.isBlank() && text.isBlank()) return

        val payload = JSONObject().apply {
            put("title", title)
            put("text", text)
            put("subtext", subtext)
            put("app", pkg)
        }.toString()

        RustCoreBridge.postJsonAsync("/api/gmaps-notify", payload)
    }
}
