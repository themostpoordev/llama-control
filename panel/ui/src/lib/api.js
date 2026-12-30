const JSON_HEADERS = { 'Content-Type': 'application/json' }

async function request(method, path, body) {
  const res = await fetch(path, {
    method,
    headers: method === 'POST' ? JSON_HEADERS : undefined,
    body: method === 'POST' ? JSON.stringify(body ?? {}) : undefined,
  })
  let data = {}
  try { data = await res.json() } catch { data = {} }
  if (!res.ok) throw new Error(data.error || `HTTP ${res.status}`)
  return data
}

export const api = {
  state: () => request('GET', '/api/state'),
  saveConfig: (config) => request('POST', '/api/config', { config }),
  startEngine: (config) => request('POST', '/api/start', { config }),
  stopEngine: () => request('POST', '/api/stop', {}),
  log: (name, offset) => request('GET', `/api/logs?name=${name}${offset == null ? '' : '&offset=' + offset}`),
  checkUpdate: (force = false) => request('GET', `/api/check_update${force ? '?force=1' : ''}`),
  tools: () => request('GET', '/api/tools'),
  changes: () => request('GET', '/api/changes'),
  startUpdate: () => request('POST', '/api/update', {}),
  rescanModels: () => request('POST', '/api/models/rescan', {}),
  savePreset: (preset) => request('POST', '/api/presets', preset),
  deletePreset: (name) => request('POST', '/api/presets/delete', { name }),
  files: () => request('GET', '/api/files'),
  saveFile: (id, data) => request('POST', '/api/files/save', { id, data }),
  resetFile: (id) => request('POST', '/api/files/reset', { id }),
}
