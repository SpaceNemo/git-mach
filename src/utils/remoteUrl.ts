export type GitHostPlatform = 'github' | 'gitlab' | 'gitee' | 'bitbucket' | 'generic'

export interface ParsedRemoteWeb {
  platform: GitHostPlatform
  webBase: string
}

export function parseRemoteWebBase(remoteUrl: string): ParsedRemoteWeb | null {
  const raw = remoteUrl.trim()
  if (!raw) return null

  let host = ''
  let path = ''

  if (raw.startsWith('http://') || raw.startsWith('https://')) {
    try {
      const u = new URL(raw)
      host = u.host
      path = u.pathname.replace(/^\/+/, '').replace(/\.git$/, '')
    } catch {
      return null
    }
  } else if (raw.startsWith('ssh://')) {
    try {
      const u = new URL(raw)
      host = u.hostname + (u.port ? `:${u.port}` : '')
      path = u.pathname.replace(/^\/+/, '').replace(/\.git$/, '')
    } catch {
      return null
    }
  } else {
    // 兼容 SCP 风格: git@github.com:org/repo.git
    const m = raw.match(/^(?:[^@]+@)?([^:]+):(.+)$/)
    if (!m) return null
    host = m[1]
    path = m[2].replace(/^\/+/, '').replace(/\.git$/, '')
  }

  if (!host || !path) return null
  const webBase = `https://${host}/${path}`
  const lower = host.toLowerCase()

  let platform: GitHostPlatform = 'generic'
  if (lower.includes('github')) platform = 'github'
  else if (lower.includes('gitee')) platform = 'gitee'
  else if (lower.includes('gitlab')) platform = 'gitlab'
  else if (lower.includes('bitbucket')) platform = 'bitbucket'

  return { platform, webBase }
}

export function buildCommitWebUrl(remoteUrl: string, sha: string): string | null {
  const parsed = parseRemoteWebBase(remoteUrl)
  if (!parsed) return null
  switch (parsed.platform) {
    case 'gitlab':
      return `${parsed.webBase}/-/commit/${sha}`
    case 'bitbucket':
      return `${parsed.webBase}/commits/${sha}`
    default:
      return `${parsed.webBase}/commit/${sha}`
  }
}

export function buildCodeReviewUrl(remoteUrl: string, branchName: string): string | null {
  const parsed = parseRemoteWebBase(remoteUrl)
  if (!parsed) return null
  const encoded = encodeURIComponent(branchName)
  switch (parsed.platform) {
    case 'gitlab':
      return `${parsed.webBase}/-/merge_requests/new?merge_request[source_branch]=${encoded}`
    case 'gitee':
      return `${parsed.webBase}/pull/new?head=${encoded}`
    case 'bitbucket':
      return `${parsed.webBase}/pull-requests/new?source=${encoded}`
    default:
      return `${parsed.webBase}/compare/${encoded}?expand=1`
  }
}
