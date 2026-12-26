import { BasePage } from '@zeppos/zml/base-page'
import { createWidget, widget, align, prop } from '@zos/ui'
import { readFileSync, writeFileSync, rmSync } from '@zos/fs'
import {
  setPageBrightTime,
  resetPageBrightTime,
  pauseDropWristScreenOff,
  resetDropWristScreenOff,
  setScreenBrightness
} from '@zos/display'
import {
  onKey,
  KEY_UP,
  KEY_DOWN,
  KEY_HOME,
  KEY_SELECT,
  KEY_EVENT_CLICK,
  KEY_EVENT_LONG_PRESS
} from '@zos/interaction'
import { create, id } from '@zos/media'
import { Vibrator, Geolocation, Compass } from '@zos/sensor'

// Dedicated native Amazfit Bip 6 Cyber-AMOLED Cockpit (1.97" square 390x450, 2000 nits)
const SCREEN_W = 390
const SCREEN_H = 450
const HEADER_H = 98
const FOOTER_H = 88
const MAP_H = SCREEN_H - HEADER_H - FOOTER_H // 264 px clean viewport
const FOOTER_Y = HEADER_H + MAP_H
const PACK_CACHE_PATH = 'route_pack_cache.json'

const VALID_VOICE_CUES = {
  prep: true,
  left: true,
  right: true,
  slight_left: true,
  slight_right: true,
  uturn: true,
  roundabout: true,
  arrive: true,
  overspeed: true,
  hazard: true,
  reroute: true
}

function formatDist(m) {
  if (m === null || m === undefined || isNaN(m)) return '--'
  if (m >= 1000) return (m / 1000).toFixed(1) + ' km'
  return Math.round(m) + ' m'
}

function formatEta(secs) {
  if (!secs || isNaN(secs) || secs <= 0) return '--'
  const mins = Math.max(1, Math.round(secs / 60))
  if (mins >= 60) return Math.floor(mins / 60) + 'j ' + (mins % 60) + 'm'
  return mins + ' mnt'
}

function haversineM(lat1, lon1, lat2, lon2) {
  const R = 6371000
  const dLat = ((lat2 - lat1) * Math.PI) / 180
  const dLon = ((lon2 - lon1) * Math.PI) / 180
  const a =
    Math.sin(dLat / 2) * Math.sin(dLat / 2) +
    Math.cos((lat1 * Math.PI) / 180) *
      Math.cos((lat2 * Math.PI) / 180) *
      Math.sin(dLon / 2) *
      Math.sin(dLon / 2)
  return 2 * R * Math.atan2(Math.sqrt(a), Math.sqrt(1 - a))
}

function decodeRoutePack(rawJson) {
  try {
    const p = JSON.parse(rawJson)
    if (!p || !p.o || !p.p) return null
    const pts = [{ lat: p.o[0] / 1e5, lon: p.o[1] / 1e5 }]
    let la = p.o[0]
    let lo = p.o[1]
    for (let i = 0; i + 1 < p.p.length; i += 2) {
      la += p.p[i]
      lo += p.p[i + 1]
      pts.push({ lat: la / 1e5, lon: lo / 1e5 })
    }
    return { meta: p, pts }
  } catch (e) {
    return null
  }
}

function drawManeuverBadge(canvas, maneuver, overspeed) {
  if (!canvas) return
  canvas.clear({ x: 0, y: 0, w: 62, h: 62 })

  const ring = overspeed ? 0xff3b30 : maneuver === 'idle' ? 0x00e5ff : 0x00ff88
  const bg = overspeed ? 0x2a0909 : 0x0c2130
  canvas.drawCircle({ center_x: 31, center_y: 31, radius: 29, color: bg })
  canvas.setPaint({ color: ring, line_width: 3 })
  canvas.strokeCircle({ center_x: 31, center_y: 31, radius: 29, color: ring })

  const G = overspeed ? 0xff8a80 : 0x00ff88
  const Y = 0xffc107
  canvas.setPaint({ color: G, line_width: 5 })

  if (maneuver === 'idle') {
    canvas.drawCircle({ center_x: 31, center_y: 31, radius: 8, color: 0x00e5ff })
    return
  }
  if (maneuver === 'arrive') {
    canvas.drawLine({ x1: 20, y1: 14, x2: 20, y2: 48, color: Y })
    canvas.drawRect({ x1: 23, y1: 14, x2: 46, y2: 31, color: G })
    return
  }
  if (maneuver === 'turn-left' || maneuver === 'sharp-left') {
    canvas.drawLine({ x1: 40, y1: 47, x2: 40, y2: 27, color: G })
    canvas.drawLine({ x1: 40, y1: 27, x2: 16, y2: 27, color: G })
    canvas.drawLine({ x1: 16, y1: 27, x2: 25, y2: 18, color: G })
    canvas.drawLine({ x1: 16, y1: 27, x2: 25, y2: 36, color: G })
    return
  }
  if (maneuver === 'turn-right' || maneuver === 'sharp-right') {
    canvas.drawLine({ x1: 22, y1: 47, x2: 22, y2: 27, color: G })
    canvas.drawLine({ x1: 22, y1: 27, x2: 46, y2: 27, color: G })
    canvas.drawLine({ x1: 46, y1: 27, x2: 37, y2: 18, color: G })
    canvas.drawLine({ x1: 46, y1: 27, x2: 37, y2: 36, color: G })
    return
  }
  if (maneuver === 'slight-left') {
    canvas.drawLine({ x1: 38, y1: 47, x2: 38, y2: 33, color: G })
    canvas.drawLine({ x1: 38, y1: 33, x2: 20, y2: 16, color: G })
    canvas.drawLine({ x1: 20, y1: 16, x2: 32, y2: 16, color: G })
    canvas.drawLine({ x1: 20, y1: 16, x2: 20, y2: 28, color: G })
    return
  }
  if (maneuver === 'slight-right') {
    canvas.drawLine({ x1: 24, y1: 47, x2: 24, y2: 33, color: G })
    canvas.drawLine({ x1: 24, y1: 33, x2: 42, y2: 16, color: G })
    canvas.drawLine({ x1: 42, y1: 16, x2: 30, y2: 16, color: G })
    canvas.drawLine({ x1: 42, y1: 16, x2: 42, y2: 28, color: G })
    return
  }
  if (maneuver === 'uturn') {
    canvas.drawLine({ x1: 41, y1: 47, x2: 41, y2: 18, color: G })
    canvas.drawLine({ x1: 41, y1: 18, x2: 20, y2: 18, color: G })
    canvas.drawLine({ x1: 20, y1: 18, x2: 20, y2: 42, color: G })
    canvas.drawLine({ x1: 20, y1: 42, x2: 13, y2: 34, color: G })
    canvas.drawLine({ x1: 20, y1: 42, x2: 27, y2: 34, color: G })
    return
  }
  if (maneuver === 'roundabout') {
    canvas.strokeCircle({ center_x: 31, center_y: 31, radius: 11, color: G })
    canvas.drawLine({ x1: 31, y1: 42, x2: 31, y2: 50, color: G })
    canvas.drawLine({ x1: 31, y1: 20, x2: 31, y2: 12, color: G })
    return
  }
  canvas.drawLine({ x1: 31, y1: 48, x2: 31, y2: 14, color: G })
  canvas.drawLine({ x1: 31, y1: 14, x2: 19, y2: 26, color: G })
  canvas.drawLine({ x1: 31, y1: 14, x2: 43, y2: 26, color: G })
}

Page(
  BasePage({
    state: {
      pollTimer: null,
      destroyed: false,
      vibrator: null,
      player: null,
      playerBusy: false,
      voiceMuted: false,
      lastSpokenKey: '',
      lastSpokenMs: 0,
      geo: null,
      compass: null,
      failoverActive: false,
      lastOkBleMs: 0,
      cachedPack: null,
      zoom: 16,
      layout: 'solid',
      turnOnlyMode: false,
      mapSeq: 0,
      routePackSeq: 0,
      mapImgPath: '',
      hasRealMap: false,
      lastManeuver: '',
      lastOverspeedFlag: false,
      lastHapticKey: '',
      lastSpeedKey: '',
      lastWakeHint: '',
      lastAccentColor: 0,
      headingDeg: 0,
      widgets: {}
    },

    onInit() {
      this.state.destroyed = false
      this.state.lastOkBleMs = Date.now()
      try {
        setPageBrightTime({ brightTime: 60000 })
        pauseDropWristScreenOff({ duration: 60000 })
      } catch (e) {}
      try {
        this.state.vibrator = new Vibrator()
      } catch (e) {}
      this.initAudioPlayer()
      this.loadCachedPack()
      this.bindPhysicalButtons()
    },

    initAudioPlayer() {
      try {
        const player = create(id.PLAYER)
        player.addEventListener(player.event.PREPARE, (ok) => {
          if (this.state.destroyed) {
            this.state.playerBusy = false
            return
          }
          if (ok) {
            try {
              player.start()
            } catch (e) {
              this.state.playerBusy = false
            }
          } else {
            this.state.playerBusy = false
          }
        })
        player.addEventListener(player.event.COMPLETE, () => {
          this.state.playerBusy = false
          try {
            player.stop()
          } catch (e) {}
        })
        this.state.player = player
      } catch (e) {
        this.state.player = null
      }
    },

    playVoiceCue(cue) {
      if (this.state.voiceMuted || !this.state.player || !cue || !VALID_VOICE_CUES[cue]) return
      try {
        if (this.state.playerBusy) {
          this.state.player.stop()
          this.state.playerBusy = false
        }
        this.state.playerBusy = true
        this.state.player.setSource(this.state.player.source.FILE, {
          file: 'raw/' + cue + '.mp3'
        })
        this.state.player.prepare()
      } catch (e) {
        this.state.playerBusy = false
      }
    },

    bindPhysicalButtons() {
      try {
        onKey({
          callback: (key, keyEvent) => {
            const isUp = key === KEY_UP || key === KEY_HOME
            const isDown = key === KEY_DOWN || key === KEY_SELECT
            if (isUp && keyEvent === KEY_EVENT_CLICK) {
              if (this.state.zoom < 18) this.state.zoom++
              this.setStatus('Zoom ' + this.state.zoom + 'x')
              this.schedulePoll(80)
              return true
            }
            if (isUp && keyEvent === KEY_EVENT_LONG_PRESS) {
              this.state.failoverActive = false
              this.setStatus('Sync ulang HP...')
              this.schedulePoll(50)
              return true
            }
            if (isDown && keyEvent === KEY_EVENT_CLICK) {
              if (this.state.zoom > 14) this.state.zoom--
              this.setStatus('Zoom ' + this.state.zoom + 'x')
              this.schedulePoll(80)
              return true
            }
            if (isDown && keyEvent === KEY_EVENT_LONG_PRESS) {
              this.state.turnOnlyMode = !this.state.turnOnlyMode
              if (this.state.widgets.mapImg) {
                this.state.widgets.mapImg.setProperty(prop.VISIBLE, !this.state.turnOnlyMode)
              }
              this.setStatus(this.state.turnOnlyMode ? 'Mode Hemat Daya' : 'Mode Peta Penuh')
              return true
            }
            return false
          }
        })
      } catch (e) {}
    },

    loadCachedPack() {
      try {
        const raw = readFileSync({ path: PACK_CACHE_PATH, options: { encoding: 'utf8' } })
        if (raw) {
          this.state.cachedPack = decodeRoutePack(raw)
        }
      } catch (e) {}
    },

    build() {
      // 1. Pitch-black AMOLED base (#000000) for maximum outdoor contrast & battery savings.
      createWidget(widget.FILL_RECT, { x: 0, y: 0, w: SCREEN_W, h: SCREEN_H, color: 0x000000 })

      // 2. Native exact 390x264 BLE Turbo Map image.
      this.state.widgets.mapImg = createWidget(widget.IMG, {
        x: 0,
        y: HEADER_H,
        w: SCREEN_W,
        h: MAP_H,
        auto_scale: false,
        src: 'map_bg.png'
      })

      // 3. Fallback vector / Phone-Free Failover canvas.
      this.state.widgets.canvas = createWidget(widget.CANVAS, {
        x: 0,
        y: HEADER_H,
        w: SCREEN_W,
        h: MAP_H
      })

      // 4. Sleek Cyber-AMOLED Header card (0..98px).
      createWidget(widget.FILL_RECT, { x: 0, y: 0, w: SCREEN_W, h: HEADER_H, color: 0x071120 })
      this.state.widgets.topGlow = createWidget(widget.FILL_RECT, {
        x: 0,
        y: HEADER_H - 3,
        w: SCREEN_W,
        h: 3,
        color: 0x00e5ff
      })

      this.state.widgets.arrowCanvas = createWidget(widget.CANVAS, {
        x: 12,
        y: 17,
        w: 62,
        h: 62
      })
      drawManeuverBadge(this.state.widgets.arrowCanvas, 'idle', false)

      this.state.widgets.distTurn = createWidget(widget.TEXT, {
        x: 84,
        y: 12,
        w: 294,
        h: 44,
        color: 0xffffff,
        text_size: 36,
        align_h: align.LEFT,
        align_v: align.CENTER_V,
        text: 'Siap'
      })

      this.state.widgets.street = createWidget(widget.TEXT, {
        x: 84,
        y: 57,
        w: 294,
        h: 30,
        color: 0x8ad8ff,
        text_size: 20,
        align_h: align.LEFT,
        align_v: align.CENTER_V,
        text: 'Bip6 Nav RS • Voice ID'
      })

      // 5. Left overlay: Speed Limit sign + colored Hazard Radar pill.
      this.state.widgets.speedSign = createWidget(widget.CANVAS, {
        x: 10,
        y: HEADER_H + 12,
        w: 54,
        h: 54
      })
      this.state.widgets.speedText = createWidget(widget.TEXT, {
        x: 10,
        y: HEADER_H + 12,
        w: 54,
        h: 54,
        color: 0x000000,
        text_size: 20,
        align_h: align.CENTER_H,
        align_v: align.CENTER_V,
        text: ''
      })
      this.state.widgets.hazardBg = createWidget(widget.FILL_RECT, {
        x: 10,
        y: HEADER_H + 74,
        w: 104,
        h: 28,
        radius: 14,
        color: 0x000000,
        alpha: 0
      })
      this.state.widgets.hazardBadge = createWidget(widget.TEXT, {
        x: 14,
        y: HEADER_H + 74,
        w: 96,
        h: 28,
        color: 0xffffff,
        text_size: 16,
        align_h: align.CENTER_H,
        align_v: align.CENTER_V,
        text: ''
      })

      // 6. Right overlay: sleek rounded floating controls (+, -, Voice Mute).
      this.state.widgets.voiceBtn = createWidget(widget.BUTTON, {
        x: SCREEN_W - 56,
        y: HEADER_H + 14,
        w: 46,
        h: 46,
        radius: 23,
        normal_color: 0x0b1f33,
        press_color: 0x00e5ff,
        color: 0x00ff88,
        text_size: 15,
        text: 'ID',
        click_func: () => {
          this.state.voiceMuted = !this.state.voiceMuted
          this.state.widgets.voiceBtn.setProperty(prop.MORE, {
            text: this.state.voiceMuted ? 'OFF' : 'ID',
            color: this.state.voiceMuted ? 0xff5252 : 0x00ff88
          })
          this.setStatus(this.state.voiceMuted ? 'Suara jam: OFF' : 'Suara jam: ON')
        }
      })
      createWidget(widget.BUTTON, {
        x: SCREEN_W - 56,
        y: HEADER_H + 74,
        w: 46,
        h: 46,
        radius: 23,
        normal_color: 0x0b1829,
        press_color: 0x00e5ff,
        color: 0xffffff,
        text_size: 28,
        text: '+',
        click_func: () => {
          if (this.state.zoom < 18) this.state.zoom++
          this.schedulePoll(80)
        }
      })
      createWidget(widget.BUTTON, {
        x: SCREEN_W - 56,
        y: HEADER_H + 130,
        w: 46,
        h: 46,
        radius: 23,
        normal_color: 0x0b1829,
        press_color: 0x00e5ff,
        color: 0xffffff,
        text_size: 28,
        text: '-',
        click_func: () => {
          if (this.state.zoom > 14) this.state.zoom--
          this.schedulePoll(80)
        }
      })

      // 7. Bottom Telemetry Dock (362..450px) with micro-labels.
      this.state.widgets.bottomGlow = createWidget(widget.FILL_RECT, {
        x: 0,
        y: FOOTER_Y,
        w: SCREEN_W,
        h: 3,
        color: 0x00e5ff
      })
      createWidget(widget.FILL_RECT, {
        x: 0,
        y: FOOTER_Y + 3,
        w: SCREEN_W,
        h: FOOTER_H - 3,
        color: 0x071120
      })

      const colW = Math.floor((SCREEN_W - 20) / 3)
      const labels = ['ETA', 'SISA', 'KM/J']
      for (let i = 0; i < 3; i++) {
        createWidget(widget.TEXT, {
          x: 10 + colW * i,
          y: FOOTER_Y + 6,
          w: colW,
          h: 16,
          color: 0x5f7a99,
          text_size: 13,
          align_h: align.CENTER_H,
          align_v: align.CENTER_V,
          text: labels[i]
        })
      }

      this.state.widgets.eta = createWidget(widget.TEXT, {
        x: 10,
        y: FOOTER_Y + 22,
        w: colW,
        h: 32,
        color: 0x00e5ff,
        text_size: 24,
        align_h: align.CENTER_H,
        align_v: align.CENTER_V,
        text: '--'
      })
      this.state.widgets.totalDist = createWidget(widget.TEXT, {
        x: 10 + colW,
        y: FOOTER_Y + 22,
        w: colW,
        h: 32,
        color: 0xffffff,
        text_size: 24,
        align_h: align.CENTER_H,
        align_v: align.CENTER_V,
        text: '--'
      })
      this.state.widgets.speed = createWidget(widget.TEXT, {
        x: 10 + colW * 2,
        y: FOOTER_Y + 22,
        w: colW,
        h: 32,
        color: 0xffc107,
        text_size: 24,
        align_h: align.CENTER_H,
        align_v: align.CENTER_V,
        text: '0'
      })
      this.state.widgets.status = createWidget(widget.TEXT, {
        x: 16,
        y: FOOTER_Y + 56,
        w: SCREEN_W - 32,
        h: 24,
        color: 0x829ab1,
        text_size: 15,
        align_h: align.CENTER_H,
        align_v: align.CENTER_V,
        text: 'Menghubungkan ke HP...'
      })

      this.schedulePoll(250)
    },

    onReceivedFile(file) {
      if (!file) return
      file.on('change', (event) => {
        if (this.state.destroyed) return
        const readyState = event && event.data ? event.data.readyState : ''
        if (readyState !== 'transferred' || !file.filePath) return
        const params = file.params || {}
        if (params.type === 'map') {
          this.state.mapSeq = parseInt(params.seq || '0', 10) || this.state.mapSeq + 1
          this.showRealMap(file.filePath)
        } else if (params.type === 'route_pack') {
          try {
            const content = readFileSync({ path: file.filePath, options: { encoding: 'utf8' } })
            if (content) {
              writeFileSync({ path: PACK_CACHE_PATH, data: content, options: { encoding: 'utf8' } })
              this.state.cachedPack = decodeRoutePack(content)
              this.state.routePackSeq =
                parseInt(params.seq || '0', 10) || this.state.routePackSeq + 1
            }
          } catch (e) {}
        }
      })
    },

    showRealMap(filePath) {
      const prev = this.state.mapImgPath
      this.state.mapImgPath = filePath
      this.state.hasRealMap = true
      if (this.state.widgets.canvas && !this.state.failoverActive) {
        this.state.widgets.canvas.clear({ x: 0, y: 0, w: SCREEN_W, h: MAP_H })
      }
      if (this.state.widgets.mapImg && !this.state.turnOnlyMode) {
        this.state.widgets.mapImg.setProperty(prop.MORE, {
          x: 0,
          y: HEADER_H,
          w: SCREEN_W,
          h: MAP_H,
          auto_scale: false,
          src: filePath
        })
      }
      if (prev && prev !== filePath) {
        try {
          rmSync({ path: prev })
        } catch (e) {}
      }
    },

    schedulePoll(ms) {
      if (this.state.destroyed) return
      if (this.state.pollTimer) clearTimeout(this.state.pollTimer)
      this.state.pollTimer = setTimeout(() => this.fetchNav(), ms)
    },

    fetchNav() {
      if (this.state.destroyed) return
      this.request({
        method: 'GET_NAV',
        mapSeq: this.state.mapSeq,
        routePackSeq: this.state.routePackSeq,
        zoom: this.state.zoom,
        layout: this.state.layout
      })
        .then((res) => {
          if (this.state.destroyed) return
          if (res && res.ok && res.data) {
            this.state.lastOkBleMs = Date.now()
            if (this.state.failoverActive) {
              this.stopFailoverSensors()
            }
            this.applyNav(res.data)
            const nextMs = res.data.distanceToTurn <= 150 ? 850 : 2200
            this.schedulePoll(nextMs)
          } else {
            this.maybeEnterFailover()
            this.schedulePoll(2200)
          }
        })
        .catch(() => {
          this.maybeEnterFailover()
          this.schedulePoll(2500)
        })
    },

    maybeEnterFailover() {
      if (Date.now() - this.state.lastOkBleMs > 10000 && this.state.cachedPack) {
        if (!this.state.failoverActive) {
          this.state.failoverActive = true
          this.setAccentColor(0xffc107)
          this.setStatus('FAILOVER: GPS 5-Sat Internal')
          this.playHapticMorse('hazard_warn')
          this.startFailoverSensors()
        }
      }
    },

    startFailoverSensors() {
      try {
        this.state.compass = new Compass()
        this.state.compass.start()
        this.state.compass.onChange(() => {
          this.state.headingDeg = this.state.compass.getDirection() || 0
        })
      } catch (e) {}
      try {
        this.state.geo = new Geolocation()
        this.state.geo.start()
        this.state.geo.onChange(() => {
          if (!this.state.failoverActive || !this.state.cachedPack) return
          const lat = this.state.geo.getLatitude()
          const lon = this.state.geo.getLongitude()
          const pts = this.state.cachedPack.pts
          const dest = pts[pts.length - 1]
          const rem = haversineM(lat, lon, dest.lat, dest.lon)
          this.state.widgets.totalDist.setProperty(prop.TEXT, formatDist(rem))
          this.state.widgets.distTurn.setProperty(prop.TEXT, formatDist(rem))
          this.drawFailoverRoute(lat, lon, pts)
        })
      } catch (e) {}
    },

    stopFailoverSensors() {
      this.state.failoverActive = false
      try {
        if (this.state.geo) this.state.geo.stop()
        if (this.state.compass) this.state.compass.stop()
      } catch (e) {}
    },

    drawFailoverRoute(lat, lon, pts) {
      const c = this.state.widgets.canvas
      if (!c) return
      c.clear({ x: 0, y: 0, w: SCREEN_W, h: MAP_H })
      const cx = SCREEN_W / 2
      const cy = MAP_H * 0.62
      const rad = (this.state.headingDeg * Math.PI) / 180
      const cosH = Math.cos(rad)
      const sinH = Math.sin(rad)
      const scale = 0.45
      const mLon = 111320 * Math.cos((lat * Math.PI) / 180)
      c.setPaint({ color: 0x00e5ff, line_width: 6 })
      for (let i = 0; i < pts.length - 1; i++) {
        const e1 = (pts[i].lon - lon) * mLon
        const n1 = (pts[i].lat - lat) * 111320
        const e2 = (pts[i + 1].lon - lon) * mLon
        const n2 = (pts[i + 1].lat - lat) * 111320
        c.drawLine({
          x1: Math.round(cx + (e1 * cosH - n1 * sinH) * scale),
          y1: Math.round(cy - (e1 * sinH + n1 * cosH) * scale),
          x2: Math.round(cx + (e2 * cosH - n2 * sinH) * scale),
          y2: Math.round(cy - (e2 * sinH + n2 * cosH) * scale),
          color: 0x00e5ff
        })
      }
      c.drawCircle({ center_x: cx, center_y: cy, radius: 9, color: 0x00ff88 })
    },

    setAccentColor(color) {
      if (this.state.lastAccentColor === color) return
      this.state.lastAccentColor = color
      if (this.state.widgets.topGlow) this.state.widgets.topGlow.setProperty(prop.COLOR, color)
      if (this.state.widgets.bottomGlow) this.state.widgets.bottomGlow.setProperty(prop.COLOR, color)
    },

    applyNav(nav) {
      const w = this.state.widgets
      const overspeed = Boolean(nav.overspeed && nav.speedLimit > 0)
      if (this.state.lastManeuver !== nav.maneuver || this.state.lastOverspeedFlag !== overspeed) {
        this.state.lastManeuver = nav.maneuver
        this.state.lastOverspeedFlag = overspeed
        drawManeuverBadge(w.arrowCanvas, nav.maneuver, overspeed)
      }

      w.distTurn.setProperty(prop.TEXT, nav.active ? formatDist(nav.distanceToTurn) : 'Siap')
      w.street.setProperty(prop.TEXT, nav.nextStreet || nav.instruction || 'Bip6 Nav RS')
      w.eta.setProperty(prop.TEXT, formatEta(nav.etaSeconds))
      w.totalDist.setProperty(prop.TEXT, formatDist(nav.totalDistance))
      w.speed.setProperty(prop.TEXT, String(Math.round(nav.speedKmh || 0)))

      // Dynamic neon accent bar
      const accent = overspeed
        ? 0xff3b30
        : nav.distanceToTurn > 0 && nav.distanceToTurn <= 150
          ? 0x00ff88
          : 0x00e5ff
      this.setAccentColor(accent)

      // Hazard Radar pill (Motor-Indonesia)
      if (nav.hazards && nav.hazards.length > 0) {
        const h = nav.hazards[0]
        let tag = 'TIK'
        let bgColor = 0xff9100
        if (h.kind === 'rail_crossing') {
          tag = 'REL'
          bgColor = 0xe53935
        } else if (h.kind === 'fuel_station') {
          tag = 'SPBU'
          bgColor = 0xd97706
        } else if (h.kind === 'speed_camera') {
          tag = 'CAM'
          bgColor = 0xc2185b
        }
        w.hazardBg.setProperty(prop.MORE, { color: bgColor, alpha: 235 })
        w.hazardBadge.setProperty(prop.TEXT, tag + ' ' + Math.round(h.distanceMeters) + 'm')
      } else {
        w.hazardBg.setProperty(prop.ALPHA, 0)
        w.hazardBadge.setProperty(prop.TEXT, '')
      }

      // Speed limit sign
      const lim = nav.speedLimit || 0
      const sk = lim + '_' + (overspeed ? 1 : 0)
      if (sk !== this.state.lastSpeedKey) {
        this.state.lastSpeedKey = sk
        w.speedSign.clear({ x: 0, y: 0, w: 54, h: 54 })
        if (lim > 0) {
          w.speedSign.drawCircle({ center_x: 27, center_y: 27, radius: 25, color: 0xe53935 })
          w.speedSign.drawCircle({
            center_x: 27,
            center_y: 27,
            radius: 19,
            color: overspeed ? 0xffebee : 0xffffff
          })
          w.speedText.setProperty(prop.MORE, {
            text: String(lim),
            color: overspeed ? 0xd50000 : 0x000000
          })
        } else {
          w.speedText.setProperty(prop.TEXT, '')
        }
        w.speed.setProperty(prop.COLOR, overspeed ? 0xff3b30 : 0xffc107)
      }

      // Smart Wake-on-Turn (2000-nit boost near turns)
      if (nav.wakeHint && nav.wakeHint !== this.state.lastWakeHint) {
        this.state.lastWakeHint = nav.wakeHint
        try {
          if (nav.wakeHint === 'boost_2000nit' || nav.wakeHint === 'boost2000nit') {
            setScreenBrightness({ brightness: 100 })
          } else if (nav.wakeHint === 'dim') {
            setScreenBrightness({ brightness: 35 })
          } else {
            setScreenBrightness({ brightness: 72 })
          }
        } catch (e) {}
      }

      // Haptic Morse Vibration (synchronized with maneuver & alerts)
      const hapticKey = (nav.haptic || 'none') + '_' + nav.maneuver + '_' + (nav.nextStreet || '')
      if (nav.haptic && nav.haptic !== 'none' && hapticKey !== this.state.lastHapticKey) {
        this.state.lastHapticKey = hapticKey
        this.playHapticMorse(nav.haptic)
      }

      // Real Indonesian Neural Voice via Bip 6 Speaker (`@zos/media`)
      const cue = nav.audioCue || 'none'
      if (cue !== 'none' && VALID_VOICE_CUES[cue]) {
        const spokenKey = cue + '_' + (nav.nextStreet || '') + '_' + nav.source
        const now = Date.now()
        const isNewKey = spokenKey !== this.state.lastSpokenKey
        const cooledDown = now - this.state.lastSpokenMs > 6500
        if (isNewKey || (nav.source === 'probe' && now - this.state.lastSpokenMs > 2000) || (cue === 'overspeed' && cooledDown)) {
          this.state.lastSpokenKey = spokenKey
          this.state.lastSpokenMs = now
          this.playVoiceCue(cue)
        }
      }

      const srcLabel =
        nav.source === 'gmaps-bridge'
          ? 'G-Maps'
          : nav.source === 'waze-bridge'
            ? 'Waze'
            : nav.source === 'probe'
              ? 'Probe Test'
              : nav.vehicle || 'Motor'
      this.setStatus(
        srcLabel +
          ' • z' +
          this.state.zoom +
          (this.state.hasRealMap ? ' • BLE' : ' • Vektor') +
          (this.state.voiceMuted ? ' • MUTE' : ' • SUARA')
      )
    },

    playHapticMorse(pattern) {
      if (!this.state.vibrator) return
      const pulse = (delay) =>
        setTimeout(() => {
          if (this.state.destroyed || !this.state.vibrator) return
          try {
            this.state.vibrator.stop()
            this.state.vibrator.setMode(27)
            this.state.vibrator.start()
          } catch (e) {}
        }, delay)

      if (pattern === 'turn_left_2x') {
        pulse(0)
        pulse(210)
      } else if (pattern === 'uturn_3x') {
        pulse(0)
        pulse(190)
        pulse(380)
      } else if (pattern === 'arrive_chime') {
        pulse(0)
        pulse(340)
      } else if (pattern === 'overspeed_pulse' || pattern === 'hazard_warn') {
        pulse(0)
        pulse(260)
      } else {
        pulse(0)
      }
    },

    setStatus(text) {
      if (this.state.widgets.status) {
        this.state.widgets.status.setProperty(prop.TEXT, text)
      }
    },

    onDestroy() {
      this.state.destroyed = true
      if (this.state.pollTimer) clearTimeout(this.state.pollTimer)
      this.stopFailoverSensors()
      if (this.state.player) {
        try {
          this.state.player.stop()
          this.state.player.release()
        } catch (e) {}
      }
      if (this.state.mapImgPath) {
        try {
          rmSync({ path: this.state.mapImgPath })
        } catch (e) {}
      }
      try {
        resetPageBrightTime()
        resetDropWristScreenOff()
      } catch (e) {}
    }
  })
)
