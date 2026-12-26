package id.bip6.nav

import android.app.NotificationChannel
import android.app.NotificationManager
import android.content.Context
import android.os.Build
import androidx.core.app.NotificationCompat

/**
 * Mirrors compact turn-by-turn cards to Zepp using fresh notification tags (`nav-1`, `nav-2`, ...)
 * so Google Maps / OSM directions appear even on the Bip 6 Watch Face or Workout screen
 * without causing vibration storms. Adopted from battle-tested tricks in fathahnoor/amazfit-nav.
 */
object Republisher {
    private const val CHANNEL_ID = "bip6_nav_mirror"
    private const val TAG_PREFIX = "bip6-turn-"
    private const val PRETURN_THRESHOLD_M = 150

    @Volatile
    var enabled: Boolean = true

    private var seq = 0
    private var lastTag = ""
    private var lastInstruction = ""
    private var lastLevel = -2

    private fun ensureChannel(ctx: Context) {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            val nm = ctx.getSystemService(NotificationManager::class.java) ?: return
            if (nm.getNotificationChannel(CHANNEL_ID) == null) {
                val ch = NotificationChannel(
                    CHANNEL_ID,
                    "Bip6 Nav Turn Mirror",
                    NotificationManager.IMPORTANCE_HIGH
                ).apply {
                    description = "Notifikasi belokan singkat untuk diteruskan ke Amazfit Bip 6"
                }
                nm.createNotificationChannel(ch)
            }
        }
    }

    fun arrowFor(maneuver: String): String = when (maneuver) {
        "turn-right", "sharp-right" -> "➡"
        "turn-left", "sharp-left" -> "⬅"
        "slight-right" -> "↗"
        "slight-left" -> "↖"
        "uturn" -> "⬇"
        "roundabout" -> "⬆"
        "arrive" -> "⬆"
        else -> "⬆"
    }

    fun prettyDistance(meters: Int): String = when {
        meters < 0 -> ""
        meters < 1000 -> "${if (meters <= 50) meters else (meters / 10) * 10}m"
        meters >= 10_000 -> "${Math.round(meters / 1000.0)}km"
        else -> String.format(java.util.Locale.US, "%.1fkm", meters / 1000.0)
    }

    fun cleanStreet(raw: String): String {
        val stripped = raw
            .replace(Regex("^Jl\\.\\s*", RegexOption.IGNORE_CASE), "")
            .replace(Regex("^Jalan\\s+", RegexOption.IGNORE_CASE), "")
            .trim()
        return if (stripped.length > 24) stripped.take(23) + "…" else stripped
    }

    fun publishIfMilestone(
        ctx: Context,
        maneuver: String,
        distanceMeters: Int,
        street: String,
        instruction: String,
        force: Boolean = false
    ) {
        if (!enabled && !force) return
        ensureChannel(ctx)

        val instrChanged = instruction != lastInstruction
        val level = if (distanceMeters < 0) -1 else if (distanceMeters <= PRETURN_THRESHOLD_M) 1 else 0
        val closer = level > lastLevel

        if (!force && !instrChanged && !closer) return

        val arrow = arrowFor(maneuver)
        val distLabel = if (maneuver == "arrive" && distanceMeters <= 80) "Tiba" else prettyDistance(distanceMeters)
        val title = "$arrow $distLabel".trim()
        val body = cleanStreet(street.ifBlank { instruction })

        val nm = ctx.getSystemService(NotificationManager::class.java) ?: return
        if (lastTag.isNotEmpty()) {
            runCatching { nm.cancel(lastTag, 707) }
        }
        seq++
        lastTag = "$TAG_PREFIX$seq"
        lastInstruction = instruction
        lastLevel = level

        val notif = NotificationCompat.Builder(ctx, CHANNEL_ID)
            .setSmallIcon(android.R.drawable.ic_menu_compass)
            .setContentTitle(title)
            .setContentText(body)
            .setPriority(NotificationCompat.PRIORITY_HIGH)
            .setAutoCancel(true)
            .setOnlyAlertOnce(false)
            .build()

        runCatching { nm.notify(lastTag, 707, notif) }
    }

    fun cancel(ctx: Context) {
        val nm = ctx.getSystemService(NotificationManager::class.java) ?: return
        if (lastTag.isNotEmpty()) {
            runCatching { nm.cancel(lastTag, 707) }
            lastTag = ""
        }
        lastInstruction = ""
        lastLevel = -2
    }
}
