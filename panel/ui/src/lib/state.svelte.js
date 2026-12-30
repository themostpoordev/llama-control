import { api } from './api.js'
import { normalizeClient, defaultConfigForModel } from './config.js'
import { baseName, fmtBytes } from './format.js'

const SAMPLE_FIELDS = ['temperature', 'top_p', 'top_k', 'min_p', 'repeat_penalty']

export class ControlState {
  loaded = $state(false)
  loadError = $state('')
  modelChosen = $state(false)
  activeTab = $state('engine')
  files = $state([])
  filesLoading = $state(false)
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
  tools = $state([])
  toolsMissing = $state([])
  toolsLoading = $state(false)
  config = $state({})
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
  dirty = $state(false)
  _saved = null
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
    if (this.status === 'running') return 'Running'
    if (this.status === 'starting') return 'Loading model...'
    if (this.status === 'panel-error') return 'Panel disconnected'
    return 'Idle'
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
    const opts = [{ value: '', label: model && !(model.mmprojs || []).length ? 'No mmproj for this model (text-only)' : 'No mmproj' }]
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
    const opts = [{ value: '', label: 'None' }]
    for (const d of this.drafts) {
      const tag = d.dedicated ? ' · draft' : ''
      opts.push({ value: d.path, label: `${d.name} (${fmtBytes(d.size)})${tag}` })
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
    this.refreshTools()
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
    this.dirty = true
    this.savingNote = 'Unsaved changes'
  }

  async saveConfigNow() {
    if (!this.dirty) return
    this.savingNote = 'Saving...'
    try {
      await api.saveConfig(this.config)
      this.dirty = false
      this._saved = normalizeClient({ ...this.config })
      if (this.config.model) {
        this.profiles = { ...this.profiles, [this.config.model]: { ...this.config } }
      }
      this.savingNote = 'Saved'
      clearTimeout(this._noteTimer)
      this._noteTimer = setTimeout(() => { if (this.savingNote === 'Saved') this.savingNote = '' }, 1800)
    } catch (e) {
      this.savingNote = 'Save failed'
      this.showAlert('err', 'Could not save config: ' + e.message)
    }
  }

  discardChanges() {
    if (!this._saved) return
    this.config = normalizeClient({ ...this._saved })
    this.dirty = false
    this.savingNote = ''
    this.showAlert('ok', 'Discarded unsaved changes.')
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
    if (this.modelChosen && m.path === this.config.model) return
    if (this.dirty && !confirm(`Discard unsaved changes for ${baseName(this.config.model)}?`)) return
    const prof = this.profiles[m.path]
    if (prof) {
      this.config = normalizeClient(prof)
    } else {
      this.config = defaultConfigForModel(m)
    }
    this.dirty = false
    this.savingNote = ''
    this._saved = normalizeClient({ ...this.config })
    this.modelChosen = true
  }

  changeModel() {
    if (this.dirty && !confirm('Discard unsaved changes and return to model selection?')) return
    this.dirty = false
    this.savingNote = ''
    this.modelChosen = false
  }

  setTab(tab) {
    this.activeTab = tab
    if (tab === 'files') this.refreshFiles()
  }

  async refreshFiles() {
    this.filesLoading = true
    try {
      const r = await api.files()
      this.files = r.files || []
    } catch (e) {
      this.showAlert('err', 'Could not read the config files: ' + e.message)
    } finally { this.filesLoading = false }
  }

  async importFile(id, data) {
    const r = await api.saveFile(id, data)
    if (r.config) {
      this.config = normalizeClient(r.config)
      this.dirty = false
      this.savingNote = ''
      this._saved = normalizeClient({ ...this.config })
    }
    if (r.profiles) this.profiles = r.profiles
    if (r.presets) this.presets = r.presets
    await this.pollState()
    await this.refreshFiles()
    return r
  }

  async resetFile(id) {
    const r = await api.resetFile(id)
    if (r.config) {
      this.config = normalizeClient(r.config)
      this.dirty = false
      this.savingNote = ''
      this._saved = normalizeClient({ ...this.config })
    }
    if (r.profiles) this.profiles = r.profiles
    if (r.presets) this.presets = r.presets
    await this.pollState()
    await this.refreshFiles()
    return r
  }

  async applyProfileToSelected(path) {
    const prof = this.profiles[path]
    if (!prof) throw new Error('Profile not found')
    const keep = {
      model: this.config.model,
      mmproj: this.config.mmproj,
      mmproj_offload: this.config.mmproj_offload,
      draft_model: this.config.draft_model,
      spec_type: this.config.spec_type,
    }
    this.config = normalizeClient({ ...prof, ...keep })
    this.dirty = true
    this.savingNote = 'Unsaved changes'
    this.activeTab = 'engine'
  }

  async deleteProfile(path) {
    const next = { ...this.profiles }
    delete next[path]
    const r = await api.saveFile('profiles', next)
    this.profiles = r.profiles || next
    await this.pollState()
  }

  applyPreset(name) {
    const p = this.presets.find((x) => x.name === name)
    if (!p) return false
    this.config = {
      ...this.config,
      sampling_preset: p.name,
      temperature: p.temperature,
      top_p: p.top_p,
      top_k: p.top_k,
      min_p: p.min_p,
      repeat_penalty: p.repeat_penalty,
    }
    this.scheduleSave()
    return true
  }

  async rescanModels() {
    try {
      const r = await api.rescanModels()
      this.models = r.models || []
      this.drafts = r.drafts || []
      this.modelRoots = r.model_roots || this.modelRoots
      this.savingNote = `Scanned · ${this.models.length} models`
      clearTimeout(this._noteTimer)
      this._noteTimer = setTimeout(() => { this.savingNote = '' }, 2500)
    } catch (e) {
      this.showAlert('err', 'Model scan failed: ' + e.message)
    }
  }

  // ---------------- presets ----------------
  async savePresetNamed(name) {
    const trimmed = (name || '').trim()
    if (!trimmed) { this.showAlert('err', 'Enter a preset name.'); return false }
    this.presetsSaving = true
    try {
      const r = await api.savePreset({ name: trimmed, ...this.sampleVals() })
      this.presets = r.presets || this.presets
      this.config = { ...this.config, sampling_preset: trimmed }
      this.scheduleSave()
      this.showAlert('ok', `Saved preset "${trimmed}".`)
      return true
    } catch (e) {
      this.showAlert('err', 'Could not save preset: ' + e.message)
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
      this.showAlert('ok', `Deleted preset "${name}".`)
      return true
    } catch (e) {
      this.showAlert('err', 'Could not delete preset: ' + e.message)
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
      this.dirty = false
      this._saved = normalizeClient({ ...this.config })
      if (this.config.model) {
        this.profiles = { ...this.profiles, [this.config.model]: { ...this.config } }
      }
      this.showAlert('warn', 'Loading model... See the log below.')
      this.pollState()
    } catch (e) {
      this.showAlert('err', 'Failed to start: ' + e.message)
    }
  }

  async stopEngine() {
    try {
      await api.stopEngine()
      this.pollState()
    } catch (e) {
      this.showAlert('err', 'Failed to stop: ' + e.message)
    }
  }

  openChat() { window.open('http://127.0.0.1:8080', '_blank') }

  // ---------------- updates / changelog ----------------
  async refreshTools() {
    this.toolsLoading = true
    try {
      const r = await api.tools()
      this.tools = r.tools || []
      this.toolsMissing = r.missing || []
    } catch {
      // keep last known tool state
    } finally { this.toolsLoading = false }
  }

  async checkUpdate(force = false) {
    this.updateChecking = true
    try {
      this.updateInfo = await api.checkUpdate(force)
    } catch {
      this.updateInfo = { error: 'unreachable' }
    } finally { this.updateChecking = false }
    await this.refreshTools()
  }

  async checkAndOpen() {
    await this.checkUpdate(true)
    await this.openChanges()
  }

  async openChanges() {
    this.showChanges = true
    this.changesLoading = true
    this.changesError = ''
    this.changes = null
    this.openPatch = null
    this.refreshTools()
    try {
      const d = await api.changes()
      this.changes = d
      if (d.error && !d.commits) this.changesError = d.error
    } catch (e) {
      this.changesError = 'Could not load details: ' + e.message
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
      this.showAlert('warn', 'Updating engine. See progress in the update.log tab. A build takes about 15 to 20 minutes.')
      this.pollState()
    } catch (e) {
      this.showAlert('err', 'Update failed: ' + e.message)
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
        this._saved = normalizeClient({ ...this.config })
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
            this.showAlert('ok', 'llama.cpp update finished. Press Reload to use the new version.')
            this.checkUpdate(true)
          } else if (upd.exit_code != null) {
            this.showAlert('err', 'Update failed (exit ' + upd.exit_code + '). See update.log.')
          }
        }
        if (upd.running) {
          this.showAlert('warn', 'Updating llama.cpp. See progress in update.log. A build takes about 15 to 20 minutes.')
        }
        this.update = upd
        if (this.engine.status === 'running' && this._prevEngineStatus !== 'running' && this.alertMsg.startsWith('Loading model')) {
          this.hideAlert()
        }
        if (this.engine.status === 'stopped' && this._prevEngineStatus === 'starting') {
          const tail = (this.logs.server || '').slice(-1200)
          if (/error|out of memory|failed/i.test(tail)) {
            this.showAlert('err', 'Server stopped while loading. Check server.log for errors.')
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

export const app = new ControlState()
