import { BasePage } from '@zeppos/zml/base-page'
import { createWidget, deleteWidget, widget, align, prop } from '@zos/ui'
import { readFileSync, writeFileSync, rmSync } from '@zos/fs'
import {
  setPageBrightTime,
  resetPageBrightTime,
  pauseDropWristScreenOff,
  resetDropWristScreenOff,
  setScreenBrightness
} from '@zos/display'
import { onKey, KEY_UP, KEY_DOWN, KEY_HOME, KEY_SELECT, KEY_EVENT_CLICK, KEY_EVENT_LONG_PRESS } from '@zos/interaction'
import { Vibrator, Geolocation, Compass } from '@zos/sensor'

// Dedicated native Amazfit Bip 6 geometry (1.97" AMOLED square 390x450, 2000 nits)
const SCREEN_W = 390
const SCREEN_H = 450
const HEADER_H = 94
const FOOTER_H = 88
const MAP_H = SCREEN_H - HEADER_H - FOOTER_H // 268 px exact zero-distortion viewport!
const FOOTER_Y = HEADER_H + MAP_H

const PACK_CACHE_PATH = 'route_pack_cache.json'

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

function drawManeuverArrow(canvas, maneuver) {
  if (!canvas) return
  canvas.clear({ x: 0, y: 0, w: 48, h: 48 })
  const G = 0x00ff88
  const Y = 0xffc107
  canvas.setPaint({ color: G, line_width: 5 })

  if (maneuver === 'idle') {
    canvas.drawCircle({ center_x: 24, center_y: 24, radius: 7, color: 0x00e5ff })
    return
  }
  if (maneuver === 'arrive') {
    canvas.drawLine({ x1: 12, y1: 8, x2: 12, y2: 40, color: Y })
    canvas.drawRect({ x1: 15, y1: 8, x2: 38, y2: 24, color: G })
    return
  }
  if (maneuver === 'turn-left' || maneuver === 'sharp-left') {
    canvas.drawLine({ x1: 33, y1: 39, x2: 33, y2: 20, color: G })
    canvas.drawLine({ x1: 33, y1: 20, x2: 10, y2: 20, color: G })
    canvas.drawLine({ x1: 10, y1: 20, x2: 19, y2: 11, color: G })
    canvas.drawLine({ x1: 10, y1: 20, x2: 19, y2: 29, color: G })
    return
  }
  if (maneuver === 'turn-right' || maneuver === 'sharp-right') {
    canvas.drawLine({ x1: 15, y1: 39, x2: 15, y2: 20, color: G })
    canvas.drawLine({ x1: 15, y1: 20, x2: 38, y2: 20, color: G })
    canvas.drawLine({ x1: 38, y1: 20, x2: 29, y2: 11, color: G })
    canvas.drawLine({ x1: 38, y1: 20, x2: 29, y2: 29, color: G })
    return
  }
  if (maneuver === 'slight-left') {
    canvas.drawLine({ x1: 31, y1: 39, x2: 31, y2: 26, color: G })
    canvas.drawLine({ x1: 31, y1: 26, x2: 13, y2: 10, color: G })
    canvas.drawLine({ x1: 13, y1: 10, x2: 25, y2: 10, color: G })
    canvas.drawLine({ x1: 13, y1: 10, x2: 13, y2: 22, color: G })
    return
  }
  if (maneuver === 'slight-right') {
    canvas.drawLine({ x1: 17, y1: 39, x2: 17, y2: 26, color: G })
    canvas.drawLine({ x1: 17, y1: 26, x2: 35, y2: 10, color: G })
    canvas.drawLine({ x1: 35, y1: 10, x2: 23, y2: 10, color: G })
    canvas.drawLine({ x1: 35, y1: 10, x2: 35, y2: 22, color: G })
    return
  }
  if (maneuver === 'uturn') {
    canvas.drawLine({ x1: 34, y1: 39, x2: 34, y2: 12, color: G })
    canvas.drawLine({ x1: 34, y1: 12, x2: 13, y2: 12, color: G })
    canvas.drawLine({ x1: 13, y1: 12, x2: 13, y2: 35, color: G })
    canvas.drawLine({ x1: 13, y1: 35, x2: 7, y2: 27, color: G })
    canvas.drawLine({ x1: 13, y1: 35, x2: 20, y2: 27, color: G })
    return
  }
  if (maneuver === 'roundabout') {
    canvas.strokeCircle({ center_x: 24, center_y: 24, radius: 11, color: G })
    canvas.drawLine({ x1: 24, y1: 35, x2: 24, y2: 43, color: G })
    canvas.drawLine({ x1: 24, y1: 13, x2: 24, y2: 5, color: G })
    return
  }
  canvas.drawLine({ x1: 24, y1: 41, x2: 24, y2: 8, color: G })
  canvas.drawLine({ x1: 24, y1: 8, x2: 12, y2: 20, color: G })
  canvas.drawLine({ x1: 24, y1: 8, x2: 36, y2: 20, color: G })
}

Page(
  BasePage({
    state: {
      pollTimer: null,
      destroyed: false,
      vibrator: null,
      geo: null,
      compass: null,
      failoverActive: false,
      lastOkBleMs: 0,
      cachedPack: null,
      zoom: 16,
      layout: 'solid', // 'solid' (390x268) | 'overlay' (390x450)
      turnOnlyMode: false,
      mapSeq: 0,
      routePackSeq: 0,
      mapImgPath: '',
      hasRealMap: false,
      lastManeuver: '',
      lastHapticKey: '',
      lastSpeedKey: '',
      lastWakeHint: '',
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
      this.loadCachedPack()
      this.bindPhysicalButtons()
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
      // 1. Pitch-black AMOLED base (#000000) for 2000-nit contrast & max battery life.
      createWidget(widget.FILL_RECT, {
        x: 0,
        y: 0,
        w: SCREEN_W,
        h: SCREEN_H,
        color: 0x000000
      })

      // 2. Native exact 390x268 BLE Turbo Map image (zero aspect distortion!).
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

      // 4. Solid AMOLED Header (0..94px).
      createWidget(widget.FILL_RECT, { x: 0, y: 0, w: SCREEN_W, h: HEADER_H, color: 0x05080f })
      this.state.widgets.topDivider = createWidget(widget.FILL_RECT, {
        x: 0,
        y: HEADER_H - 2,
        w: SCREEN_W,
        h: 2,
        color: 0x1e344d
      })

      this.state.widgets.arrowCanvas = createWidget(widget.CANVAS, {
        x: 16,
        y: 22,
        w: 48,
        h: 48
      })
      drawManeuverArrow(this.state.widgets.arrowCanvas, 'idle')

      this.state.widgets.distTurn = createWidget(widget.TEXT, {
        x: 74,
        y: 12,
        w: 298,
        h: 42,
        color: 0xffffff,
        text_size: 32,
        align_h: align.LEFT,
        align_v: align.CENTER_V,
        text: 'Siap'
      })

      this.state.widgets.street = createWidget(widget.TEXT, {
        x: 74,
        y: 54,
        w: 298,
        h: 28,
        color: 0x9fb3c8,
        text_size: 19,
        align_h: align.LEFT,
        align_v: align.CENTER_V,
        text: 'Bip6 Nav RS • Rust'
      })

      // 5. Left-side Speed Limit Badge + Motor-ID Hazard Radar Badge.
      this.state.widgets.speedSign = createWidget(widget.CANVAS, {
        x: 12,
        y: HEADER_H + 14,
        w: 50,
        h: 50
      })
      this.state.widgets.speedText = createWidget(widget.TEXT, {
        x: 12,
        y: HEADER_H + 14,
        w: 50,
        h: 50,
        color: 0x000000,
        text_size: 19,
        align_h: align.CENTER_H,
        align_v: align.CENTER_V,
        text: ''
      })
      this.state.widgets.hazardBadge = createWidget(widget.TEXT, {
        x: 12,
        y: HEADER_H + 72,
        w: 92,
        h: 28,
        color: 0xffc107,
        text_size: 16,
        align_h: align.LEFT,
        align_v: align.CENTER_V,
        text: ''
      })

      // 6. Right-side Zoom + / - touch buttons (backup to 2 physical buttons).
      createWidget(widget.BUTTON, {
        x: SCREEN_W - 56,
        y: HEADER_H + 80,
        w: 44,
        h: 44,
        radius: 22,
        normal_color: 0x0b121c,
        press_color: 0x00e5ff,
        color: 0xffffff,
        text_size: 26,
        text: '+',
        click_func: () => {
          if (this.state.zoom < 18) this.state.zoom++
          this.schedulePoll(80)
        }
      })
      createWidget(widget.BUTTON, {
        x: SCREEN_W - 56,
        y: HEADER_H + 132,
        w: 44,
        h: 44,
        radius: 22,
        normal_color: 0x0b121c,
        press_color: 0x00e5ff,
        color: 0xffffff,
        text_size: 26,
        text: '-',
        click_func: () => {
          if (this.state.zoom > 14) this.state.zoom--
          this.schedulePoll(80)
        }
      })

      // 7. Solid AMOLED Footer (362..450px).
      this.state.widgets.bottomDivider = createWidget(widget.FILL_RECT, {
        x: 0,
        y: FOOTER_Y,
        w: SCREEN_W,
        h: 2,
        color: 0x1e344d
      })
      createWidget(widget.FILL_RECT, {
        x: 0,
        y: FOOTER_Y + 2,
        w: SCREEN_W,
        h: FOOTER_H - 2,
        color: 0x05080f
      })

      const colW = Math.floor((SCREEN_W - 24) / 3)
      this.state.widgets.eta = createWidget(widget.TEXT, {
        x: 12,
        y: FOOTER_Y + 8,
        w: colW,
        h: 34,
        color: 0x00e5ff,
        text_size: 22,
        align_h: align.CENTER_H,
        align_v: align.CENTER_V,
        text: '-- mnt'
      })
      this.state.widgets.totalDist = createWidget(widget.TEXT, {
        x: 12 + colW,
        y: FOOTER_Y + 8,
        w: colW,
        h: 34,
        color: 0xffffff,
        text_size: 22,
        align_h: align.CENTER_H,
        align_v: align.CENTER_V,
        text: '-- km'
      })
      this.state.widgets.speed = createWidget(widget.TEXT, {
        x: 12 + colW * 2,
        y: FOOTER_Y + 8,
        w: colW,
        h: 34,
        color: 0xffc107,
        text_size: 22,
        align_h: align.CENTER_H,
        align_v: align.CENTER_V,
        text: '0 km/j'
      })
      this.state.widgets.status = createWidget(widget.TEXT, {
        x: 16,
        y: FOOTER_Y + 46,
        w: SCREEN_W - 32,
        h: 26,
        color: 0x829ab1,
        text_size: 16,
        align_h: align.CENTER_H,
        align_v: align.CENTER_V,
        text: 'Menghubungkan...'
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
              this.state.routePackSeq = parseInt(params.seq || '0', 10) || this.state.routePackSeq + 1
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
            const nextMs = res.data.distanceToTurn <= 150 ? 850 : 2500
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
          this.setStatus('FAILOVER: GPS 5-Sat Internal')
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
        const x1 = Math.round(cx + (e1 * cosH - n1 * sinH) * scale)
        const y1 = Math.round(cy - (e1 * sinH + n1 * cosH) * scale)
        const x2 = Math.round(cx + (e2 * cosH - n2 * sinH) * scale)
        const y2 = Math.round(cy - (e2 * sinH + n2 * cosH) * scale)
        c.drawLine({ x1, y1, x2, y2, color: 0x00e5ff })
      }
      c.drawCircle({ center_x: cx, center_y: cy, radius: 9, color: 0x00ff88 })
    },

    applyNav(nav) {
      const w = this.state.widgets
      if (this.state.lastManeuver !== nav.maneuver) {
        this.state.lastManeuver = nav.maneuver
        drawManeuverArrow(w.arrowCanvas, nav.maneuver)
      }
      w.distTurn.setProperty(prop.TEXT, formatDist(nav.distanceToTurn))
      w.street.setProperty(prop.TEXT, nav.nextStreet || nav.instruction || '')
      w.eta.setProperty(prop.TEXT, formatEta(nav.etaSeconds))
      w.totalDist.setProperty(prop.TEXT, formatDist(nav.totalDistance))
      w.speed.setProperty(prop.TEXT, Math.round(nav.speedKmh || 0) + ' km/j')

      // Hazard badge (Motor-Indonesia Radar)
      if (nav.hazards && nav.hazards.length > 0) {
        const h = nav.hazards[0]
        const tag = h.kind === 'rail_crossing' ? 'REL' : h.kind === 'fuel_station' ? 'SPBU' : h.kind === 'speed_camera' ? 'CAM' : 'TIK'
        w.hazardBadge.setProperty(prop.TEXT, tag + ' ' + Math.round(h.distanceMeters) + 'm')
      } else {
        w.hazardBadge.setProperty(prop.TEXT, '')
      }

      // Speed limit sign
      const lim = nav.speedLimit || 0
      const sk = lim + '_' + (nav.overspeed ? 1 : 0)
      if (sk !== this.state.lastSpeedKey) {
        this.state.lastSpeedKey = sk
        w.speedSign.clear({ x: 0, y: 0, w: 50, h: 50 })
        if (lim > 0) {
          w.speedSign.drawCircle({ center_x: 25, center_y: 25, radius: 23, color: 0xe53935 })
          w.speedSign.drawCircle({ center_x: 25, center_y: 25, radius: 17, color: nav.overspeed ? 0xffebee : 0xffffff })
          w.speedText.setProperty(prop.MORE, { text: String(lim), color: nav.overspeed ? 0xd50000 : 0x000000 })
        } else {
          w.speedText.setProperty(prop.TEXT, '')
        }
        const accent = nav.overspeed ? 0xff3b30 : 0x1e344d
        w.topDivider.setProperty(prop.COLOR, accent)
        w.bottomDivider.setProperty(prop.COLOR, accent)
        w.speed.setProperty(prop.COLOR, nav.overspeed ? 0xff3b30 : 0xffc107)
      }

      // Smart Wake-on-Turn (2000-nit boost near turn, dim on long straight)
      if (nav.wakeHint && nav.wakeHint !== this.state.lastWakeHint) {
        this.state.lastWakeHint = nav.wakeHint
        try {
          if (nav.wakeHint === 'boost_2000nit' || nav.wakeHint === 'boost2000nit') {
            setScreenBrightness({ brightness: 100 })
          } else if (nav.wakeHint === 'dim') {
            setScreenBrightness({ brightness: 35 })
          } else {
            setScreenBrightness({ brightness: 70 })
          }
        } catch (e) {}
      }

      // Haptic Morse Navigation
      if (nav.haptic && nav.haptic !== 'none') {
        const hk = nav.haptic + '_' + nav.maneuver + '_' + (nav.nextStreet || '')
        if (hk !== this.state.lastHapticKey) {
          this.state.lastHapticKey = hk
          this.playHapticMorse(nav.haptic)
        }
      }

      this.setStatus(
        (nav.source === 'gmaps-bridge' ? 'G-Maps' : nav.vehicle || 'Motor') +
          ' • z' +
          this.state.zoom +
          (this.state.hasRealMap ? ' • BLE' : ' • Vektor')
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
        pulse(220)
      } else if (pattern === 'uturn_3x') {
        pulse(0)
        pulse(200)
        pulse(400)
      } else if (pattern === 'overspeed_pulse' || pattern === 'hazard_warn') {
        pulse(0)
        pulse(300)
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
