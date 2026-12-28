export function fmtBytes(b) {
  if (b == null) return ''
  const gb = b / 1073741824
  return gb >= 1 ? gb.toFixed(2) + ' GB' : Math.round(b / 1048576) + ' MB'
}

export function baseName(p) {
  return (p || '').split('/').filter(Boolean).pop() || ''
}

export function shortPath(p) {
  return (p || '').replace(/^\/home\/[^/]+/, '~').replace(/^\/root(?=\/|$)/, '~')
}

export function quantFromName(n) {
  const m = (n || '').match(/(IQ\d[A-Z0-9_]*|Q\d[A-Z0-9_]*|BF16|F16|F32|MXFP4)/i)
  return m ? m[1].toUpperCase() : ''
}

export function fmtDate(s) {
  if (!s) return ''
  try {
    return new Date(s).toLocaleDateString('en-US', { year: 'numeric', month: 'short', day: 'numeric' })
  } catch {
    return s
  }
}
