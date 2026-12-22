// The address of a view names all that decides what it shows.

const KNOWN = ['instance', 'recorded_by', 'at', 'scopes', 'voices']

const list = (text) => text.split(',').map((one) => one.trim()).filter(Boolean)

/** `wrong` holds what the address says and nobody can read, by the name of the setting. */
export function read(hash = location.hash) {
  const [path, query = ''] = hash.replace(/^#\/?/, '').split('?')
  const wrong = {}
  let parts = []
  try {
    parts = path.split('/').map(decodeURIComponent)
  } catch {
    wrong.page = 'The address cannot be read.'
  }
  const settings = {}
  for (const [name, value] of new URLSearchParams(query)) {
    if (!KNOWN.includes(name)) wrong[name] = `The dashboard knows no setting “${name}”.`
    else if (name in settings) wrong[name] = `The address names “${name}” twice.`
    else if (!value.trim() || (['scopes', 'voices'].includes(name) && !list(value).length)) wrong[name] = `“${name}” has no value.`
    else settings[name] = value.trim()
  }
  return { page: parts[0] || 'changes', id: parts.slice(1).join('/'), settings, wrong }
}

export function write({ page, id, settings = {} }) {
  const query = new URLSearchParams()
  for (const name of KNOWN) if (settings[name]) query.set(name, settings[name])
  const path = [page, ...(id ? id.split('/') : [])].map(encodeURIComponent).join('/')
  return `#/${path}${query.size ? `?${query}` : ''}`
}

/** The settings as a request carries them. */
export function asked(settings) {
  const { instance, recorded_by, at, scopes, voices } = settings
  return {
    instance,
    recorded_by,
    at,
    scopes: scopes && list(scopes).map((scope) => (scope === 'none' ? null : scope)),
    voices: voices === 'every' ? 'every' : voices && list(voices),
  }
}

export const scopesOf = (settings) => (settings.scopes ? list(settings.scopes) : ['none'])
