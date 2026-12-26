package id.bip6.nav

import android.Manifest
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.provider.Settings
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.FilterChip
import androidx.compose.material3.FilterChipDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.core.content.ContextCompat
import kotlinx.coroutines.delay
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.net.URLEncoder

data class SearchItem(val name: String, val subtitle: String, val lat: Double, val lon: Double)

data class LiveNavState(
    val active: Boolean = false,
    val source: String = "idle",
    val maneuver: String = "idle",
    val distanceToTurn: Double = 0.0,
    val totalDistance: Double = 0.0,
    val etaSeconds: Double = 0.0,
    val speedKmh: Double = 0.0,
    val speedLimit: Int = 0,
    val overspeed: Boolean = false,
    val instruction: String = "Siap — cari tujuan atau tekan Test Probe Jam",
    val mapBytes: Int = 0,
    val haptic: String = "none",
    val audioCue: String = "none"
)

private val BgDark = Color(0xFF060B14)
private val CardDark = Color(0xFF0E1829)
private val CardElevated = Color(0xFF15243D)
private val NeonCyan = Color(0xFF00E5FF)
private val NeonGreen = Color(0xFF00E676)
private val AlertAmber = Color(0xFFFFC107)
private val AlertRed = Color(0xFFFF3B30)
private val TextMuted = Color(0xFF8AA4C2)

class MainActivity : ComponentActivity() {
    private val permLauncher = registerForActivityResult(
        ActivityResultContracts.RequestMultiplePermissions()
    ) { }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        val perms = mutableListOf(
            Manifest.permission.ACCESS_FINE_LOCATION,
            Manifest.permission.ACCESS_COARSE_LOCATION
        )
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            perms.add(Manifest.permission.POST_NOTIFICATIONS)
        }
        permLauncher.launch(perms.toTypedArray())

        val mbtilesPath = File(filesDir, "offline.mbtiles").absolutePath
        val serverOk = RustCoreBridge.ensureServerStarted(mbtilesPath)
        ContextCompat.startForegroundService(this, Intent(this, NavForegroundService::class.java))

        setContent {
            var vehicle by remember { mutableStateOf("motorcycle") }
            var layout by remember { mutableStateOf("solid") }
            var theme by remember { mutableStateOf("amoled") }
            var mirrorNotif by remember { mutableStateOf(Republisher.enabled) }
            var query by remember { mutableStateOf("") }
            var live by remember { mutableStateOf(LiveNavState()) }
            var statusMsg by remember {
                mutableStateOf(
                    if (serverOk || RustCoreBridge.isNativeLoaded()) {
                        "Rust Engine Aktif • 127.0.0.1:8765"
                    } else {
                        "Mode Loopback HTTP (127.0.0.1:8765)"
                    }
                )
            }
            var suggestions by remember { mutableStateOf<List<SearchItem>>(emptyList()) }

            LaunchedEffect(Unit) {
                while (true) {
                    RustCoreBridge.getJsonAsync("/nav") { body ->
                        if (body != null) {
                            runCatching {
                                val o = JSONObject(body)
                                val parsed = LiveNavState(
                                    active = o.optBoolean("active", false),
                                    source = o.optString("source", "idle"),
                                    maneuver = o.optString("maneuver", "idle"),
                                    distanceToTurn = o.optDouble("distanceToTurn", 0.0),
                                    totalDistance = o.optDouble("totalDistance", 0.0),
                                    etaSeconds = o.optDouble("etaSeconds", 0.0),
                                    speedKmh = o.optDouble("speedKmh", 0.0),
                                    speedLimit = o.optInt("speedLimit", 0),
                                    overspeed = o.optBoolean("overspeed", false),
                                    instruction = o.optString("instruction", ""),
                                    mapBytes = o.optInt("mapBytes", 0),
                                    haptic = o.optString("haptic", "none"),
                                    audioCue = o.optString("audioCue", "none")
                                )
                                runOnUiThread { live = parsed }
                            }
                        }
                    }
                    delay(1200)
                }
            }

            MaterialTheme(
                colorScheme = darkColorScheme(
                    primary = NeonCyan,
                    secondary = NeonGreen,
                    background = BgDark,
                    surface = CardDark,
                    onBackground = Color.White,
                    onSurface = Color.White
                )
            ) {
                Surface(modifier = Modifier.fillMaxSize(), color = BgDark) {
                    Column(
                        modifier = Modifier
                            .fillMaxSize()
                            .verticalScroll(rememberScrollState())
                            .padding(16.dp),
                        verticalArrangement = Arrangement.spacedBy(14.dp)
                    ) {
                        // Top Brand Header
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically
                        ) {
                            Column {
                                Text(
                                    "Bip6 Nav RS",
                                    fontSize = 26.sp,
                                    fontWeight = FontWeight.ExtraBold,
                                    color = Color.White
                                )
                                Text(
                                    "Rust Core • Suara Jam ID • Haptic Morse",
                                    fontSize = 12.sp,
                                    color = TextMuted
                                )
                            }
                            StatusPill(
                                text = if (live.active) "LIVE" else "SIAP",
                                color = if (live.active) NeonGreen else NeonCyan
                            )
                        }

                        // Hero Live Telemetry Cockpit Card
                        val accent = when {
                            live.overspeed -> AlertRed
                            live.active && live.distanceToTurn <= 150.0 -> NeonGreen
                            else -> NeonCyan
                        }
                        Card(
                            modifier = Modifier
                                .fillMaxWidth()
                                .border(1.dp, accent.copy(alpha = 0.45f), RoundedCornerShape(20.dp)),
                            shape = RoundedCornerShape(20.dp),
                            colors = CardDefaults.cardColors(containerColor = CardDark)
                        ) {
                            Column(
                                modifier = Modifier.padding(16.dp),
                                verticalArrangement = Arrangement.spacedBy(12.dp)
                            ) {
                                Row(
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.spacedBy(14.dp)
                                ) {
                                    Box(
                                        modifier = Modifier
                                            .size(60.dp)
                                            .clip(CircleShape)
                                            .background(accent.copy(alpha = 0.16f))
                                            .border(2.dp, accent, CircleShape),
                                        contentAlignment = Alignment.Center
                                    ) {
                                        Text(
                                            Republisher.arrowFor(live.maneuver),
                                            fontSize = 28.sp,
                                            color = accent
                                        )
                                    }
                                    Column(modifier = Modifier.weight(1f)) {
                                        Text(
                                            if (live.active) Republisher.prettyDistance(live.distanceToTurn.toInt()) else "Siap",
                                            fontSize = 30.sp,
                                            fontWeight = FontWeight.Bold,
                                            color = Color.White
                                        )
                                        Text(
                                            live.instruction.ifBlank { statusMsg },
                                            fontSize = 13.sp,
                                            color = TextMuted,
                                            maxLines = 2
                                        )
                                    }
                                }

                                Row(
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .clip(RoundedCornerShape(14.dp))
                                        .background(CardElevated)
                                        .padding(vertical = 10.dp, horizontal = 12.dp),
                                    horizontalArrangement = Arrangement.SpaceBetween
                                ) {
                                    MetricItem(
                                        label = "ETA",
                                        value = if (live.etaSeconds > 0) "${Math.max(1, Math.round(live.etaSeconds / 60.0))} mnt" else "--",
                                        color = NeonCyan
                                    )
                                    MetricItem(
                                        label = "SISA JARAK",
                                        value = if (live.totalDistance > 0) Republisher.prettyDistance(live.totalDistance.toInt()) else "--",
                                        color = Color.White
                                    )
                                    MetricItem(
                                        label = "KECEPATAN",
                                        value = "${Math.round(live.speedKmh)} km/j",
                                        color = if (live.overspeed) AlertRed else AlertAmber
                                    )
                                }

                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                                ) {
                                    StatusPill(
                                        text = "BLE ${(live.mapBytes / 1024.0).let { if (it > 0) String.format(java.util.Locale.US, "%.1fKB", it) else "--" }}",
                                        color = NeonCyan
                                    )
                                    StatusPill(text = "Suara: ${live.audioCue}", color = NeonGreen)
                                    StatusPill(text = live.source, color = AlertAmber)
                                }
                            }
                        }

                        // Destination Search Card
                        Card(
                            modifier = Modifier.fillMaxWidth(),
                            shape = RoundedCornerShape(18.dp),
                            colors = CardDefaults.cardColors(containerColor = CardDark)
                        ) {
                            Column(
                                modifier = Modifier.padding(14.dp),
                                verticalArrangement = Arrangement.spacedBy(10.dp)
                            ) {
                                Text(
                                    "Cari Tujuan (Gratis • OpenStreetMap)",
                                    fontWeight = FontWeight.SemiBold,
                                    fontSize = 14.sp
                                )
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                                    verticalAlignment = Alignment.CenterVertically
                                ) {
                                    OutlinedTextField(
                                        value = query,
                                        onValueChange = { query = it },
                                        placeholder = { Text("Contoh: Stasiun Gambir") },
                                        singleLine = true,
                                        shape = RoundedCornerShape(14.dp),
                                        colors = OutlinedTextFieldDefaults.colors(
                                            focusedBorderColor = NeonCyan,
                                            unfocusedBorderColor = CardElevated,
                                            focusedContainerColor = CardElevated,
                                            unfocusedContainerColor = CardElevated
                                        ),
                                        modifier = Modifier.weight(1f)
                                    )
                                    Button(
                                        shape = RoundedCornerShape(14.dp),
                                        colors = ButtonDefaults.buttonColors(
                                            containerColor = NeonCyan,
                                            contentColor = BgDark
                                        ),
                                        onClick = {
                                            val encoded = URLEncoder.encode(query.trim(), "UTF-8")
                                            if (encoded.isNotBlank()) {
                                                statusMsg = "Mencari \"$query\"..."
                                                RustCoreBridge.getJsonAsync("/api/search?q=$encoded") { body ->
                                                    val list = mutableListOf<SearchItem>()
                                                    if (body != null) {
                                                        runCatching {
                                                            val arr = JSONArray(body)
                                                            for (i in 0 until arr.length()) {
                                                                val o = arr.getJSONObject(i)
                                                                list.add(
                                                                    SearchItem(
                                                                        name = o.optString("name"),
                                                                        subtitle = o.optString("subtitle"),
                                                                        lat = o.optDouble("lat"),
                                                                        lon = o.optDouble("lon")
                                                                    )
                                                                )
                                                            }
                                                        }
                                                    }
                                                    runOnUiThread {
                                                        suggestions = list
                                                        statusMsg = if (list.isEmpty()) "Tidak ditemukan / offline" else "${list.size} lokasi ditemukan"
                                                    }
                                                }
                                            }
                                        }
                                    ) {
                                        Text("Cari", fontWeight = FontWeight.Bold)
                                    }
                                }

                                suggestions.forEach { item ->
                                    Row(
                                        modifier = Modifier
                                            .fillMaxWidth()
                                            .clip(RoundedCornerShape(12.dp))
                                            .background(CardElevated)
                                            .clickable {
                                                statusMsg = "Menghitung rute ke ${item.name}..."
                                                val req = JSONObject().apply {
                                                    put("to_lat", item.lat)
                                                    put("to_lon", item.lon)
                                                    put("mode", vehicle)
                                                    put("label", item.name)
                                                }.toString()
                                                RustCoreBridge.postJsonAsync("/api/route", req) { resp ->
                                                    runOnUiThread {
                                                        suggestions = emptyList()
                                                        statusMsg = if (resp != null) {
                                                            "Navigasi aktif → ${item.name}"
                                                        } else {
                                                            "Gagal hitung rute (cek internet)"
                                                        }
                                                    }
                                                }
                                            }
                                            .padding(12.dp),
                                        verticalAlignment = Alignment.CenterVertically
                                    ) {
                                        Column(modifier = Modifier.weight(1f)) {
                                            Text(item.name, fontWeight = FontWeight.SemiBold, fontSize = 14.sp)
                                            Text(item.subtitle, fontSize = 12.sp, color = TextMuted)
                                        }
                                        Text("GO →", color = NeonGreen, fontWeight = FontWeight.Bold, fontSize = 12.sp)
                                    }
                                }
                            }
                        }

                        // Quick Controls Card
                        Card(
                            modifier = Modifier.fillMaxWidth(),
                            shape = RoundedCornerShape(18.dp),
                            colors = CardDefaults.cardColors(containerColor = CardDark)
                        ) {
                            Column(
                                modifier = Modifier.padding(14.dp),
                                verticalArrangement = Arrangement.spacedBy(10.dp)
                            ) {
                                Text("Mode Berkendara & Layar Bip 6", fontWeight = FontWeight.SemiBold, fontSize = 14.sp)
                                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                    listOf("motorcycle" to "Motor", "car" to "Mobil", "walk" to "Jalan").forEach { (id, label) ->
                                        FilterChip(
                                            selected = vehicle == id,
                                            colors = FilterChipDefaults.filterChipColors(
                                                selectedContainerColor = NeonCyan.copy(alpha = 0.22f),
                                                selectedLabelColor = NeonCyan
                                            ),
                                            onClick = {
                                                vehicle = id
                                                RustCoreBridge.postJsonAsync("/api/mode", """{"vehicle":"$id"}""")
                                            },
                                            label = { Text(label) }
                                        )
                                    }
                                }
                                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                    FilterChip(
                                        selected = layout == "solid",
                                        colors = FilterChipDefaults.filterChipColors(
                                            selectedContainerColor = NeonGreen.copy(alpha = 0.2f),
                                            selectedLabelColor = NeonGreen
                                        ),
                                        onClick = {
                                            layout = if (layout == "solid") "overlay" else "solid"
                                            RustCoreBridge.postJsonAsync("/api/mode", """{"layout":"$layout"}""")
                                        },
                                        label = { Text(if (layout == "solid") "Solid 390×268" else "Overlay 390×450") }
                                    )
                                    FilterChip(
                                        selected = theme == "amoled",
                                        colors = FilterChipDefaults.filterChipColors(
                                            selectedContainerColor = NeonGreen.copy(alpha = 0.2f),
                                            selectedLabelColor = NeonGreen
                                        ),
                                        onClick = {
                                            theme = if (theme == "amoled") "light" else "amoled"
                                            RustCoreBridge.postJsonAsync("/api/mode", """{"theme":"$theme"}""")
                                        },
                                        label = { Text(if (theme == "amoled") "AMOLED" else "Light") }
                                    )
                                }
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                    verticalAlignment = Alignment.CenterVertically
                                ) {
                                    Column(modifier = Modifier.weight(1f)) {
                                        Text("Mirror Notifikasi Watch Face", fontSize = 13.sp, fontWeight = FontWeight.Medium)
                                        Text("Muncul walau di Watch Face (anti-badai getar)", fontSize = 11.sp, color = TextMuted)
                                    }
                                    Switch(
                                        checked = mirrorNotif,
                                        colors = SwitchDefaults.colors(checkedThumbColor = BgDark, checkedTrackColor = NeonCyan),
                                        onCheckedChange = {
                                            mirrorNotif = it
                                            Republisher.enabled = it
                                        }
                                    )
                                }
                            }
                        }

                        // 1-Tap Action Buttons
                        Button(
                            modifier = Modifier.fillMaxWidth(),
                            shape = RoundedCornerShape(14.dp),
                            colors = ButtonDefaults.buttonColors(
                                containerColor = NeonGreen,
                                contentColor = BgDark
                            ),
                            onClick = {
                                statusMsg = "Mengirim Probe Test (Getar + Suara Jam)..."
                                RustCoreBridge.postJsonAsync(
                                    "/api/probe",
                                    """{"maneuver":"turn-right","distance_m":50,"street":"Jl. Sudirman (Test)"}"""
                                )
                                Republisher.publishIfMilestone(
                                    ctx = this@MainActivity,
                                    maneuver = "turn-right",
                                    distanceMeters = 50,
                                    street = "Jl. Sudirman",
                                    instruction = "Belok kanan ke Jl. Sudirman",
                                    force = true
                                )
                            }
                        ) {
                            Text("Test Probe Jam (Getar + Suara Speaker)", fontWeight = FontWeight.Bold)
                        }

                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.spacedBy(8.dp)
                        ) {
                            OutlinedButton(
                                modifier = Modifier.weight(1f),
                                shape = RoundedCornerShape(14.dp),
                                onClick = {
                                    startActivity(Intent(Settings.ACTION_NOTIFICATION_LISTENER_SETTINGS))
                                }
                            ) {
                                Text("G-Maps Bridge", color = NeonCyan)
                            }
                            OutlinedButton(
                                modifier = Modifier.weight(1f),
                                shape = RoundedCornerShape(14.dp),
                                onClick = {
                                    runCatching {
                                        startActivity(
                                            Intent(
                                                Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS,
                                                Uri.parse("package:$packageName")
                                            )
                                        )
                                    }
                                }
                            ) {
                                Text("Anti Kill Baterai", color = AlertAmber)
                            }
                        }

                        Text(statusMsg, fontSize = 11.sp, color = TextMuted)
                    }
                }
            }
        }
    }
}

@Composable
private fun StatusPill(text: String, color: Color) {
    Box(
        modifier = Modifier
            .clip(RoundedCornerShape(50))
            .background(color.copy(alpha = 0.16f))
            .border(1.dp, color.copy(alpha = 0.55f), RoundedCornerShape(50))
            .padding(horizontal = 10.dp, vertical = 4.dp)
    ) {
        Text(text, fontSize = 11.sp, fontWeight = FontWeight.Bold, color = color)
    }
}

@Composable
private fun MetricItem(label: String, value: String, color: Color) {
    Column(horizontalAlignment = Alignment.CenterHorizontally) {
        Text(label, fontSize = 10.sp, color = TextMuted, fontWeight = FontWeight.SemiBold)
        Text(value, fontSize = 18.sp, color = color, fontWeight = FontWeight.Bold)
    }
}
