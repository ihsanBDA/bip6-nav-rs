package id.bip6.nav

import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.provider.Settings
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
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

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        setContent {
            var vehicle by remember { mutableStateOf("motorcycle") }
            var layout by remember { mutableStateOf("solid") }
            var theme by remember { mutableStateOf("amoled") }
            var serviceRunning by remember { mutableStateOf(false) }

            MaterialTheme(colorScheme = darkColorScheme()) {
                Surface(modifier = Modifier.fillMaxSize()) {
                    Column(
                        modifier = Modifier.fillMaxSize().padding(16.dp),
                        verticalArrangement = Arrangement.spacedBy(12.dp)
                    ) {
                        Text("Bip6 Nav RS", style = MaterialTheme.typography.headlineMedium)
                        Text(
                            "Rust Engine: ${if (RustCoreBridge.isNativeLoaded()) "libbip6_nav_core.so OK" else "Loopback HTTP Mode"}",
                            style = MaterialTheme.typography.bodySmall
                        )

                        Card(modifier = Modifier.fillMaxWidth()) {
                            Column(
                                modifier = Modifier.padding(14.dp),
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
                                val intent = Intent(this@MainActivity, NavForegroundService::class.java)
                                if (!serviceRunning) {
                                    ContextCompat.startForegroundService(this@MainActivity, intent)
                                    serviceRunning = true
                                } else {
                                    stopService(intent)
                                    serviceRunning = false
                                }
                            }) {
                                Text(if (serviceRunning) "Stop Service" else "Mulai Navigasi")
                            }
                            Button(onClick = {
                                startActivity(Intent(Settings.ACTION_NOTIFICATION_LISTENER_SETTINGS))
                            }) {
                                Text("G-Maps Bridge")
                            }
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
                            Text("Matikan Battery Optimization")
                        }
                    }
                }
            }
        }
    }
}
