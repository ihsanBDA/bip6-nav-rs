package id.bip6.nav

import android.annotation.SuppressLint
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.Service
import android.content.Context
import android.content.Intent
import android.location.Location
import android.location.LocationListener
import android.location.LocationManager
import android.os.Build
import android.os.IBinder
import android.speech.tts.TextToSpeech
import androidx.core.app.NotificationCompat
import java.util.Locale

class NavForegroundService : Service(), LocationListener, TextToSpeech.OnInitListener {
    private var locationManager: LocationManager? = null
    private var tts: TextToSpeech? = null
    private var ttsReady = false

    override fun onCreate() {
        super.onCreate()
        createChannel()
        startForeground(NOTIF_ID, buildNotification("Bip6 Nav RS aktif • 127.0.0.1:8765"))
        tts = TextToSpeech(this, this)
        startLocationUpdates()
    }

    override fun onInit(status: Int) {
        if (status == TextToSpeech.SUCCESS) {
            tts?.language = Locale("id", "ID")
            ttsReady = true
        }
    }

    @SuppressLint("MissingPermission")
    private fun startLocationUpdates() {
        runCatching {
            locationManager = getSystemService(Context.LOCATION_SERVICE) as LocationManager
            locationManager?.requestLocationUpdates(
                LocationManager.GPS_PROVIDER,
                1000L,
                2.0f,
                this
            )
        }
    }

    override fun onLocationChanged(location: Location) {
        val speedKmh = location.speed * 3.6
        val body = """{"lat":${location.latitude},"lon":${location.longitude},"heading":${location.bearing},"speed_kmh":$speedKmh}"""
        RustCoreBridge.postJsonAsync("/api/gps", body)
    }

    fun speakIndonesian(text: String) {
        if (ttsReady && text.isNotBlank()) {
            tts?.speak(text, TextToSpeech.QUEUE_FLUSH, null, "bip6_cue")
        }
    }

    private fun createChannel() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            val ch = NotificationChannel(CHANNEL_ID, "Bip6 Nav RS", NotificationManager.IMPORTANCE_LOW)
            getSystemService(NotificationManager::class.java)?.createNotificationChannel(ch)
        }
    }

    private fun buildNotification(text: String): Notification =
        NotificationCompat.Builder(this, CHANNEL_ID)
            .setContentTitle("Bip6 Nav RS")
            .setContentText(text)
            .setSmallIcon(android.R.drawable.ic_menu_compass)
            .setOngoing(true)
            .build()

    override fun onDestroy() {
        runCatching { locationManager?.removeUpdates(this) }
        runCatching { tts?.stop(); tts?.shutdown() }
        super.onDestroy()
    }

    override fun onBind(intent: Intent?): IBinder? = null

    companion object {
        private const val CHANNEL_ID = "bip6_nav_channel"
        private const val NOTIF_ID = 606
    }
}
