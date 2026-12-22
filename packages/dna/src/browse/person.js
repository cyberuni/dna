// What this browser remembers of the person. Each start of DNA has another port, and only cookies are kept for all of them.

export function recall(name) {
  const found = document.cookie.split('; ').find((one) => one.startsWith(`dna-${name}=`))
  try {
    return found && JSON.parse(decodeURIComponent(found.slice(found.indexOf('=') + 1)))
  } catch {
    return undefined
  }
}

export function remember(name, value) {
  document.cookie = `dna-${name}=${encodeURIComponent(JSON.stringify(value))}; Path=/; Max-Age=31536000; SameSite=Strict`
}
