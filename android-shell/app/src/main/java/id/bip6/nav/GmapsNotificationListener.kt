package id.bip6.nav

import android.app.Notification
import android.os.Bundle
import android.service.notification.NotificationListenerService
import android.service.notification.StatusBarNotification
import org.json.JSONObject

/**
 * Dual-Engine Google Maps (incl. Android 15/16 ProgressStyle) & Waze Notification Bridge.
 * Extracts real distance-to-turn from `android.progressSegments[0].length - android.progress`,
 * forwards to Rust core anti-jitter filter (`POST /api/gmaps-notify`), and optionally mirrors
 * clean turn cards via [Republisher] so directions work on Watch Face / Workout screens too.
 */
class GmapsNotificationListener : NotificationListenerService() {

    override fun onListenerConnected() {
        super.onListenerConnected()
        // Pick up mid-ride navigation immediately if app/listener starts while Maps is running.
        runCatching {
            activeNotifications?.forEach { sbn ->
                if (isSupportedNavNotification(sbn)) {
                    onNotificationPosted(sbn)
                }
            }
        }
    }

    override fun onNotificationPosted(sbn: StatusBarNotification) {
        if (!isSupportedNavNotification(sbn)) return
        val pkg = sbn.packageName ?: return
        val extras = sbn.notification.extras ?: return

        val title = extras.getCharSequence(Notification.EXTRA_TITLE)?.toString().orEmpty()
        val text = extras.getCharSequence(Notification.EXTRA_TEXT)?.toString()
            ?: extras.getCharSequence(Notification.EXTRA_BIG_TEXT)?.toString()
            ?: ""
        val subtext = extras.getCharSequence(Notification.EXTRA_SUB_TEXT)?.toString().orEmpty()
        if (title.isBlank() && text.isBlank()) return

        // Android 15/16 Google Maps ProgressStyle schema (when EXTRA_TEXT is null).
        val progress = extras.getInt(Notification.EXTRA_PROGRESS, -1)
        val progressMax = extras.getInt(Notification.EXTRA_PROGRESS_MAX, -1)
        val firstSegLen = extractFirstSegmentLength(extras)
        val segmentName = extractFirstSegmentName(extras)

        val distToTurnM = if (firstSegLen > 0 && progress >= 0 && progress <= firstSegLen) {
            firstSegLen - progress
        } else {
            -1
        }
        val totalRemainingM = if (progressMax > 0 && progress >= 0 && progress <= progressMax) {
            progressMax - progress
        } else {
            -1
        }

        val payload = JSONObject().apply {
            put("title", title)
            put("text", text)
            put("subtext", subtext)
            put("app", pkg)
            if (distToTurnM >= 0) put("distanceToTurnM", distToTurnM)
            if (totalRemainingM >= 0) put("totalRemainingM", totalRemainingM)
            if (segmentName.isNotBlank()) put("segmentName", segmentName)
        }.toString()

        RustCoreBridge.postJsonAsync("/api/gmaps-notify", payload) { resp ->
            if (resp != null && Republisher.enabled) {
                runCatching {
                    val obj = JSONObject(resp)
                    if (obj.optBoolean("active", false)) {
                        Republisher.publishIfMilestone(
                            ctx = this,
                            maneuver = obj.optString("maneuver", "straight"),
                            distanceMeters = obj.optDouble("distanceToTurn", -1.0).toInt(),
                            street = obj.optString("nextStreet", ""),
                            instruction = obj.optString("instruction", title)
                        )
                    }
                }
            }
        }
    }

    override fun onNotificationRemoved(sbn: StatusBarNotification) {
        if (!isSupportedNavNotification(sbn)) return
        RustCoreBridge.postJsonAsync("/api/gmaps-clear", "{}")
        Republisher.cancel(this)
    }

    private fun isSupportedNavNotification(sbn: StatusBarNotification?): Boolean {
        val pkg = sbn?.packageName ?: return false
        if (pkg == "com.waze") return true
        if (pkg != "com.google.android.apps.maps") return false
        val n = sbn.notification ?: return false
        return n.channelId == "1_foreground_1" || n.category == Notification.CATEGORY_NAVIGATION
    }

    @Suppress("DEPRECATION")
    private fun extractFirstSegmentLength(extras: Bundle): Int = runCatching {
        val segs = extras.getParcelableArrayList<Bundle>("android.progressSegments")
        val first = segs?.firstOrNull() ?: return -1
        val len = first.getInt("length", -1)
        if (len in 1..4_999_999) len else -1
    }.getOrDefault(-1)

    @Suppress("DEPRECATION")
    private fun extractFirstSegmentName(extras: Bundle): String = runCatching {
        val segs = extras.getParcelableArrayList<Bundle>("android.progressSegments")
        segs?.firstOrNull()?.getString("android.progressSegment.name").orEmpty()
    }.getOrDefault("")
}
