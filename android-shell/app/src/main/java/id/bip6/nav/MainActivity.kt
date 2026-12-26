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
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.core.content.ContextCompat
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.net.URLEncoder

data class SearchItem(val name: String, val subtitle: String, val lat: Double, val lon: Double)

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

        // Auto-start embedded Rust server immediately when opening companion app.
        val mbtilesPath = File(filesDir, "offline.mbtiles").absolutePath
        val serverOk = RustCoreBridge.ensureServerStarted(mbtilesPath)
        ContextCompat.startForegroundService(this, Intent(this, NavForegroundService::class.java))

        setContent {
            var vehicle by remember { mutableStateOf("motorcycle") }
            var layout by remember { mutableStateOf("solid") }
            var theme by remember { mutableStateOf("amoled") }
            var query by remember { mutableStateOf("") }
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

            MaterialTheme(colorScheme = darkColorScheme()) {
                Surface(modifier = Modifier.fillMaxSize()) {
                    Column(
                        modifier = Modifier.fillMaxSize().padding(16.dp),
                        verticalArrangement = Arrangement.spacedBy(12.dp)
                    ) {
                        Text("Bip6 Nav RS", style = MaterialTheme.typography.headlineMedium)
                        Text(statusMsg, style = MaterialTheme.typography.bodySmall)

                        Card(modifier = Modifier.fillMaxWidth()) {
                            Column(
                                modifier = Modifier.padding(12.dp),
                                verticalArrangement = Arrangement.spacedBy(8.dp)
                            ) {
                                Text("Cari Tujuan (OpenStreetMap Gratis)")
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                                ) {
                                    OutlinedTextField(
                                        value = query,
                                        onValueChange = { query = it },
                                        placeholder = { Text("Contoh: Stasiun Gambir") },
                                        singleLine = true,
                                        modifier = Modifier.weight(1f)
                                    )
                                    Button(onClick = {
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
                                    }) {
                                        Text("Cari")
                                    }
                                }

                                if (suggestions.isNotEmpty()) {
                                    LazyColumn(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                                        items(suggestions) { item ->
                                            Card(
                                                modifier = Modifier
                                                    .fillMaxWidth()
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
                                                                    "Navigasi aktif → ${item.name} (buka Bip6 Nav RS di jam!)"
                                                                } else {
                                                                    "Gagal hitung rute (cek internet)"
                                                                }
                                                            }
                                                        }
                                                    }
                                            ) {
                                                Column(modifier = Modifier.padding(10.dp)) {
                                                    Text(item.name, style = MaterialTheme.typography.titleSmall)
                                                    Text(item.subtitle, style = MaterialTheme.typography.bodySmall)
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        Card(modifier = Modifier.fillMaxWidth()) {
                            Column(
                                modifier = Modifier.padding(12.dp),
                                verticalArrangement = Arrangement.spacedBy(8.dp)
                            ) {
                                Text("Mode Kendaraan")
                                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                    listOf("motorcycle" to "Motor", "car" to "Mobil", "walk" to "Jalan").forEach { (id, label) ->
                                        FilterChip(
                                            selected = vehicle == id,
                                            onClick = {
                                                vehicle = id
                                                RustCoreBridge.postJsonAsync("/api/mode", """{"vehicle":"$id"}""")
                                            },
                                            label = { Text(label) }
                                        )
                                    }
                                }
                                Text("Layout & Tema Bip 6")
                                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                    FilterChip(
                                        selected = layout == "solid",
                                        onClick = {
                                            layout = if (layout == "solid") "overlay" else "solid"
                                            RustCoreBridge.postJsonAsync("/api/mode", """{"layout":"$layout"}""")
                                        },
                                        label = { Text(if (layout == "solid") "Solid 390×268" else "Overlay 390×450") }
                                    )
                                    FilterChip(
                                        selected = theme == "amoled",
                                        onClick = {
                                            theme = if (theme == "amoled") "light" else "amoled"
                                            RustCoreBridge.postJsonAsync("/api/mode", """{"theme":"$theme"}""")
                                        },
                                        label = { Text(if (theme == "amoled") "AMOLED" else "Light") }
                                    )
                                }
                            }
                        }

                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            Button(onClick = {
                                startActivity(Intent(Settings.ACTION_NOTIFICATION_LISTENER_SETTINGS))
                            }) {
                                Text("G-Maps Bridge")
                            }
                            Button(onClick = {
                                runCatching {
                                    startActivity(
                                        Intent(
                                            Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS,
                                            Uri.parse("package:$packageName")
                                        )
                                    )
                                }
                            }) {
                                Text("Anti Kill Baterai")
                            }
                        }
                    }
                }
            }
        }
    }
}
