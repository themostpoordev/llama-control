import { api } from './api.js'
import { normalizeClient, defaultConfigForModel } from './config.js'
import { baseName } from './format.js'

const SAMPLE_FIELDS = ['temperature', 'top_p', 'top_k', 'min_p', 'repeat_penalty']

export class ControlState {
  loaded = $state(false)
  loadError = $state('')
  models = $state([])
  drafts = $state([])
  presets = $state([])
  profiles = $state({})
  modelRoots = $state([])
  engine = $state({ status: 'stopped', pid: null, port: 8080, active: null })
  hardware = $state({})
  update = $state({})
  updateInfo = $state(null)
  updateChecking = $state(false)
  config = $state({})
  tab = $state('engine')
  modelSearch = $state('')
  savingNote = $state('')
  alertKind = $state('ok')
  alertMsg = $state('')
  logName = $state('server')
  logs = $state({ server: '', update: '' })
  autoScroll = $state(true)
  copied = $state(false)
  presetsSaving = $state(false)
  changes = $state(null)
  changesLoading = $state(false)
  changesError = $state('')
  showChanges = $state(false)
  openPatch = $state(null)

  _offsets = { server: null, update: null }
  _polling = false
  _logBusy = false
  _saveTimer = null
  _noteTimer = null
  _timers = []
  _es = null
  _prevUpdateRunning = false
  _prevEngineStatus = null
  _destroyed = false

  // ---------------- derived getters ----------------
  get status() { return this.engine?.status || 'stopped' }
  get busyUpdate() { return !!(this.update && this.update.running) }
  get updateAvailable() { return !!(this.updateInfo && this.updateInfo.update_available) }
  get selectedModel() { return this.models.find((m) => m.path === this.config.model) || null }
  get activeName() {
    const p = this.engine?.active?.config?.model
    return p ? baseName(p) : ''
  }
  get statusLabel() {
    if (this.status === 'running') return 'กำลังรัน'
    if (this.status === 'starting') return 'กำลังโหลดโมเดล...'
    if (this.status === 'panel-error') return 'เชื่อมต่อ panel ไม่ได้'
    return 'หยุดอยู่'
  }
  get statusDotClass() {
    if (this.status === 'running') return 'dot dot-running'
    if (this.status === 'starting') return 'dot dot-starting'
    if (this.status === 'panel-error') return 'dot dot-err'
    return 'dot'
  }
  get statusMeta() {
    let meta = (this.engine?.pid ? 'PID ' + this.engine.pid + ' · ' : '') + 'port ' + (this.engine?.port || 8080)
    if (this.status === 'running' && this.activeName) meta += ' · ' + this.activeName
    return meta
  }
  get vramPct() {
    const g = this.hardware?.gpu
    return g && g.vram_total_mib ? Math.min(100, Math.round(100 * g.vram_used_mib / g.vram_total_mib)) : 0
  }
  get mmprojOptions() {
    const model = this.selectedModel
    const opts = [{ value: '', label: model && !(model.mmprojs || []).length ? '— โมเดลนี้ไม่มี mmproj (text-only) —' : '— ไม่ใช้ mmproj —' }]
    const seen = new Set()
    if (model) {
      for (const p of (model.mmprojs || [])) {
        opts.push({ value: p, label: baseName(p) })
        seen.add(p)
      }
    }
    if (this.config.mmproj && !seen.has(this.config.mmproj)) {
      opts.push({ value: this.config.mmproj, label: baseName(this.config.mmproj) })
    }
    return opts
  }
  get draftOptions() {
    const opts = [{ value: '', label: '— ไม่ใช้ —' }]
    for (const d of this.drafts) {
      const tag = d.dedicated ? ' · draft' : ''
      opts.push({ value: d.path, label: `${d.name} (${fmtSize(d.size)})${tag}` })
    }
    if (this.config.draft_model && !this.drafts.some((d) => d.path === this.config.draft_model)) {
      opts.push({ value: this.config.draft_model, label: baseName(this.config.draft_model) })
    }
    return opts
  }
  get currentLog() { return this.logs[this.logName] || '' }
  get openPatchData() {
    if (!this.changes || !this.changes.files) return null
    return this.changes.files.find((f) => f.filename === this.openPatch) || null
  }
  get currentPresetExists() {
    return this.presets.some((p) => p.name === this.config.sampling_preset)
  }

  // ---------------- lifecycle ----------------
  init() {
    if (this._timers.length) return
    try { this._es = new EventSource('/api/events') } catch { this._es = null }
    this.pollState()
    this.checkUpdate(false)
    this.pollLog(true)
    this._timers.push(setInterval(() => this.pollState(), 1000))
    this._timers.push(setInterval(() => this.pollLog(), 800))
  }

  destroy() {
    this._destroyed = true
    if (this._es) { this._es.close(); this._es = null }
    for (const t of this._timers) clearInterval(t)
    this._timers = []
    clearTimeout(this._saveTimer)
    clearTimeout(this._noteTimer)
  }

  // ---------------- alert / save helpers ----------------
  showAlert(kind, msg) { this.alertKind = kind; this.alertMsg = msg }
  hideAlert() { this.alertMsg = '' }

  sampleVals() {
    return {
      temperature: Number(this.config.temperature),
      top_p: Number(this.config.top_p),
      top_k: Number(this.config.top_k),
      min_p: Number(this.config.min_p),
      repeat_penalty: Number(this.config.repeat_penalty),
    }
  }

  scheduleSave() {
    this.savingNote = 'บันทึก...'
    clearTimeout(this._saveTimer)
    this._saveTimer = setTimeout(() => this.saveConfigNow(), 450)
  }

  async saveConfigNow(silent = false) {
    if (!silent) this.savingNote = 'บันทึก...'
    try {
      await api.saveConfig(this.config)
      if (this.config.model) {
        this.profiles = { ...this.profiles, [this.config.model]: { ...this.config } }
      }
      if (!silent) {
        this.savingNote = 'บันทึกแล้ว'
        clearTimeout(this._noteTimer)
        this._noteTimer = setTimeout(() => { if (this.savingNote === 'บันทึกแล้ว') this.savingNote = '' }, 1800)
      }
    } catch {
      if (!silent) this.savingNote = 'บันทึกไม่สำเร็จ'
    }
  }

  syncPreset() {
    const p = this.presets.find((x) => x.name === this.config.sampling_preset)
    if (!p) return
    const cur = this.sampleVals()
    const same = SAMPLE_FIELDS.every((k) => Math.abs(Number(cur[k]) - Number(p[k])) < 1e-9)
    if (!same) this.config = { ...this.config, sampling_preset: '__custom__' }
  }

  onPresetChange() {
    const p = this.presets.find((x) => x.name === this.config.sampling_preset)
    if (p) {
      this.config = {
        ...this.config,
        temperature: p.temperature, top_p: p.top_p, top_k: p.top_k, min_p: p.min_p, repeat_penalty: p.repeat_penalty,
      }
    }
    this.scheduleSave()
  }

  onSamplingEdit() {
    setTimeout(() => this.syncPreset(), 0)
    this.scheduleSave()
  }

  // ---------------- models ----------------
  async selectModel(m) {
    clearTimeout(this._saveTimer)
    await this.saveConfigNow(true)
    const prof = this.profiles[m.path]
    if (prof) {
      this.config = normalizeClient(prof)
    } else {
      this.config = defaultConfigForModel(m)
    }
    this.scheduleSave()
  }

  async rescanModels() {
    try {
      const r = await api.rescanModels()
      this.models = r.models || []
      this.drafts = r.drafts || []
      this.modelRoots = r.model_roots || this.modelRoots
      this.savingNote = `สแกนแล้ว · ${this.models.length} โมเดล`
      clearTimeout(this._noteTimer)
      this._noteTimer = setTimeout(() => { this.savingNote = '' }, 2500)
    } catch (e) {
      this.showAlert('err', 'สแกนโมเดลไม่สำเร็จ: ' + e.message)
    }
  }

  // ---------------- presets ----------------
  async savePresetNamed(name) {
    const trimmed = (name || '').trim()
    if (!trimmed) { this.showAlert('err', 'กรุณาใส่ชื่อ preset'); return false }
    this.presetsSaving = true
    try {
      const r = await api.savePreset({ name: trimmed, ...this.sampleVals() })
      this.presets = r.presets || this.presets
      this.config = { ...this.config, sampling_preset: trimmed }
      this.scheduleSave()
      this.showAlert('ok', `บันทึก preset "${trimmed}" แล้ว`)
      return true
    } catch (e) {
      this.showAlert('err', 'บันทึก preset ไม่สำเร็จ: ' + e.message)
      return false
    } finally { this.presetsSaving = false }
  }

  async deletePresetNamed(name) {
    this.presetsSaving = true
    try {
      const r = await api.deletePreset(name)
      this.presets = r.presets || []
      if (this.config.sampling_preset === name) {
        this.config = { ...this.config, sampling_preset: '__custom__' }
        this.scheduleSave()
      }
      this.showAlert('ok', `ลบ preset "${name}" แล้ว`)
      return true
    } catch (e) {
      this.showAlert('err', 'ลบ preset ไม่สำเร็จ: ' + e.message)
      return false
    } finally { this.presetsSaving = false }
  }

  // ---------------- engine / chat ----------------
  async startEngine() {
    this.hideAlert()
    this.logs.server = ''
    this._offsets.server = null
    this.logName = 'server'
    try {
      await api.startEngine(this.config)
      this.showAlert('warn', 'เริ่มโหลดโมเดล... ดู log ด้านล่าง')
      this.pollState()
    } catch (e) {
      this.showAlert('err', 'เริ่มไม่สำเร็จ: ' + e.message)
    }
  }

  async stopEngine() {
    try {
      await api.stopEngine()
      this.pollState()
    } catch (e) {
      this.showAlert('err', 'หยุดไม่สำเร็จ: ' + e.message)
    }
  }

  openChat() { window.open('http://127.0.0.1:8080', '_blank') }

  // ---------------- updates / changelog ----------------
  async checkUpdate(force = false) {
    this.updateChecking = true
    try {
      this.updateInfo = await api.checkUpdate(force)
    } catch {
      this.updateInfo = { error: 'unreachable' }
    } finally { this.updateChecking = false }
  }

  async openChanges() {
    this.showChanges = true
    this.changesLoading = true
    this.changesError = ''
    this.changes = null
    this.openPatch = null
    try {
      const d = await api.changes()
      this.changes = d
      if (d.error && !d.commits) this.changesError = d.error
    } catch (e) {
      this.changesError = 'โหลดรายละเอียดไม่สำเร็จ: ' + e.message
    } finally { this.changesLoading = false }
  }

  closeChanges() { this.showChanges = false }
  togglePatch(name) { this.openPatch = this.openPatch === name ? null : name }

  async startUpdate() {
    this.hideAlert()
    this.logs.update = ''
    this._offsets.update = null
    this.logName = 'update'
    try {
      await api.startUpdate()
      this.showAlert('warn', 'กำลังอัปเดต engine — ดูความคืบหน้าในแท็บ update.log (build ~15–20 นาที)')
      this.pollState()
    } catch (e) {
      this.showAlert('err', 'อัปเดตไม่สำเร็จ: ' + e.message)
    }
  }

  confirmUpdate() { this.closeChanges(); this.startUpdate() }

  // ---------------- polling ----------------
  async pollState() {
    if (this._polling) return
    this._polling = true
    try {
      const data = await api.state()
      if (!this.loaded) {
        this.models = data.models || []
        this.drafts = data.drafts || []
        this.presets = data.presets || []
        this.profiles = data.profiles || {}
        this.modelRoots = data.model_roots || []
        this.engine = data.engine || this.engine
        this.hardware = data.hardware || {}
        this.update = data.update || {}
        this.config = normalizeClient(data.config || {})
        this.loaded = true
        this.pollLog(true)
      } else {
        this.models = data.models || []
        this.drafts = data.drafts || []
        this.profiles = data.profiles || this.profiles
        if (data.presets) {
          this.presets = data.presets
          if (this.config.sampling_preset && this.config.sampling_preset !== '__custom__'
              && !this.presets.some((p) => p.name === this.config.sampling_preset)) {
            this.config = { ...this.config, sampling_preset: '__custom__' }
          }
        }
        this.engine = data.engine || this.engine
        this.hardware = data.hardware || {}
        const upd = data.update || {}
        if (this._prevUpdateRunning && !upd.running) {
          if (upd.exit_code === 0) {
            this.showAlert('ok', 'อัปเดต llama.cpp เสร็จแล้ว! กด "โหลดใหม่" เพื่อใช้เวอร์ชันใหม่')
            this.checkUpdate(true)
          } else if (upd.exit_code != null) {
            this.showAlert('err', 'อัปเดตไม่สำเร็จ (exit ' + upd.exit_code + ') — ดู log แท็บ update.log')
          }
        }
        if (upd.running) this.showAlert('warn', 'กำลังอัปเดต llama.cpp — ดูความคืบหน้าในแท็บ update.log (build ~15–20 นาที)')
        this.update = upd
        if (this.engine.status === 'running' && this._prevEngineStatus !== 'running' && this.alertMsg.startsWith('เริ่มโหลดโมเดล')) {
          this.hideAlert()
        }
        if (this.engine.status === 'stopped' && this._prevEngineStatus === 'starting') {
          const tail = (this.logs.server || '').slice(-1200)
          if (/error|out of memory|failed/i.test(tail)) {
            this.showAlert('err', 'server หยุดระหว่างโหลด — ดู error ใน server.log')
          }
        }
      }
      this._prevUpdateRunning = !!(this.update && this.update.running)
      this._prevEngineStatus = this.engine.status
    } catch {
      this.engine = { ...this.engine, status: 'panel-error' }
    } finally { this._polling = false }
  }

  async pollLog(force = false) {
    if (this._logBusy) return
    const name = this.logName
    this._logBusy = true
    try {
      const off = this._offsets[name]
      const d = await api.log(name, off)
      if (off != null && typeof d.size === 'number' && off > d.size) {
        this.logs[name] = ''
      }
      if (d.text) {
        const cur = this.logs[name] || ''
        let next = off == null ? d.text : cur + d.text
        if (next.length > 400000) next = next.slice(-300000)
        this.logs[name] = next
      }
      this._offsets[name] = d.offset
    } catch {
      // ignore transient errors
    } finally { this._logBusy = false }
  }

  switchLog(name) { this.logName = name; this.pollLog() }
  clearLog() { this.logs[this.logName] = '' }
  async copyLog() {
    try {
      await navigator.clipboard.writeText(this.currentLog || '')
      this.copied = true
      setTimeout(() => { this.copied = false }, 1500)
    } catch {}
  }
}

function fmtSize(b) {
  if (b == null) return ''
  const gb = b / 1073741824
  return gb >= 1 ? gb.toFixed(2) + ' GB' : Math.round(b / 1048576) + ' MB'
}

export const app = new ControlState()
