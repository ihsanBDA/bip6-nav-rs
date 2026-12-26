import { BaseSideService } from '@zeppos/zml/base-side'

const BASE_URL = 'http://127.0.0.1:8765'
const LOCAL_NAV_URL = BASE_URL + '/nav'
const LOCAL_MAP_URL = BASE_URL + '/map.png'
const LOCAL_PACK_URL = BASE_URL + '/route-pack'

let lastSentMapSeq = -1
let lastSentPackSeq = -1
let transferring = false
let transferStartedAt = 0
let mapSlot = 0

AppSideService(
  BaseSideService({
    onInit() {
      lastSentMapSeq = -1
      lastSentPackSeq = -1
      transferring = false
    },

    onRequest(req, res) {
      if (req && req.method === 'GET_NAV') {
        const watchMapSeq = typeof req.mapSeq === 'number' ? req.mapSeq : -1
        const watchPackSeq = typeof req.routePackSeq === 'number' ? req.routePackSeq : -1
        const zoom = typeof req.zoom === 'number' ? req.zoom : 16
        const layout = req.layout === 'overlay' ? 'overlay' : 'solid'
        this.handleGetNav(res, watchMapSeq, watchPackSeq, zoom, layout)
      } else {
        res(null, { ok: false, error: 'Unknown method' })
      }
    },

    async handleGetNav(res, watchMapSeq, watchPackSeq, zoom, layout) {
      try {
        const url = LOCAL_NAV_URL + '?zoom=' + zoom + '&mode=' + layout
        const response = await fetch({ url, method: 'GET' })

        if (response.status && response.status >= 400) {
          res(null, { ok: false, error: 'HTTP ' + response.status })
          return
        }

        let body = null
        if (typeof response.body === 'string') {
          body = JSON.parse(response.body)
        } else if (response.body && typeof response.body === 'object') {
          body = response.body
        }

        if (!body) {
          res(null, { ok: false, error: 'Empty payload' })
          return
        }

        res(null, { ok: true, data: body })

        const now = Date.now()
        if (transferring && now - transferStartedAt > 10000) {
          transferring = false
        }

        // Priority 1: sync compact <=8KB RoutePack for Phone-Free Failover mode.
        const serverPackSeq = typeof body.routePackSeq === 'number' ? body.routePackSeq : 0
        if (watchPackSeq === 0 && lastSentPackSeq > 0) lastSentPackSeq = -1
        if (serverPackSeq > 0 && serverPackSeq > lastSentPackSeq && !transferring) {
          this.pushRoutePack(serverPackSeq)
          return
        }

        // Priority 2: push dirty-gated 8-bit indexed PNG map (10-18KB).
        const serverMapSeq = typeof body.mapSeq === 'number' ? body.mapSeq : 0
        if (watchMapSeq === 0 && lastSentMapSeq > 0) lastSentMapSeq = -1
        if (serverMapSeq > 0 && serverMapSeq > lastSentMapSeq && !transferring) {
          this.pushMapToWatch(serverMapSeq)
        }
      } catch (err) {
        const msg = err && err.message ? err.message : String(err)
        res(null, { ok: false, error: 'HP: ' + msg.slice(0, 24) })
      }
    },

    pushRoutePack(seq) {
      transferring = true
      transferStartedAt = Date.now()
      const task = this.download(LOCAL_PACK_URL + '?v=' + seq, {
        filePath: 'route_pack.json',
        timeout: 4500
      })
      task.onSuccess = () => {
        try {
          const sendTask = this.sendFile('data://download/route_pack.json', {
            type: 'route_pack',
            seq: String(seq)
          })
          sendTask.on('change', (e) => {
            const st = e && e.data ? e.data.readyState : ''
            if (st === 'transferred') {
              lastSentPackSeq = seq
              transferring = false
            } else if (st === 'error' || st === 'canceled') {
              transferring = false
            }
          })
        } catch (e) {
          transferring = false
        }
      }
      task.onFail = () => {
        transferring = false
      }
    },

    pushMapToWatch(seq) {
      transferring = true
      transferStartedAt = Date.now()
      mapSlot = (mapSlot + 1) % 2
      const rawName = 'bip6map_' + mapSlot + '.png'
      const rawPath = 'data://download/' + rawName
      const tgaPath = 'data://download/bip6map_' + mapSlot + '_c.png'

      const task = this.download(LOCAL_MAP_URL + '?v=' + seq, {
        filePath: rawName,
        timeout: 4500
      })

      task.onSuccess = async () => {
        try {
          await this.convert({
            filePath: rawPath,
            targetFilePath: tgaPath
          })
          const sendTask = this.sendFile(tgaPath, {
            type: 'map',
            seq: String(seq)
          })
          sendTask.on('change', (e) => {
            const st = e && e.data ? e.data.readyState : ''
            if (st === 'transferred') {
              lastSentMapSeq = seq
              transferring = false
            } else if (st === 'error' || st === 'canceled') {
              transferring = false
            }
          })
        } catch (e) {
          transferring = false
        }
      }

      task.onFail = () => {
        transferring = false
      }
    },

    onRun() {},

    onDestroy() {
      transferring = false
    }
  })
)
