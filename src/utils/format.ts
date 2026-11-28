export function formatFileSize(bytes: number): string {
  if (!bytes || bytes <= 0) return '0 B'
  const units = ['B', 'KB', 'MB', 'GB']
  let idx = 0
  let val = bytes
  while (val >= 1024 && idx < units.length - 1) {
    val /= 1024
    idx++
  }
  return `${val >= 10 || idx === 0 ? val.toFixed(0) : val.toFixed(1)} ${units[idx]}`
}

export function formatRelativeTime(unixSec: number): string {
  if (!unixSec) return '-'
  const diff = Math.floor(Date.now() / 1000) - unixSec
  if (diff < 60) return '刚刚'
  if (diff < 3600) return `${Math.floor(diff / 60)} 分钟前`
  if (diff < 86400) return `${Math.floor(diff / 3600)} 小时前`
  if (diff < 86400 * 30) return `${Math.floor(diff / 86400)} 天前`
  const d = new Date(unixSec * 1000)
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`
}

export function formatFullDateTime(unixSec: number): string {
  if (!unixSec) return '-'
  const d = new Date(unixSec * 1000)
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')} ${String(d.getHours()).padStart(2, '0')}:${String(d.getMinutes()).padStart(2, '0')}:${String(d.getSeconds()).padStart(2, '0')}`
}

export function statusBadgeLabel(status: string): { text: string; short: string; tone: string } {
  switch (status) {
    case 'added':
      return { text: '新增', short: 'A', tone: 'var(--gm-success)' }
    case 'deleted':
      return { text: '删除', short: 'D', tone: 'var(--gm-danger)' }
    case 'renamed':
      return { text: '重命名', short: 'R', tone: 'var(--gm-info)' }
    case 'untracked':
      return { text: '未追踪', short: '?', tone: 'var(--gm-text-muted)' }
    case 'conflicted':
      return { text: '冲突', short: '!', tone: 'var(--gm-danger)' }
    case 'typechange':
      return { text: '类型变更', short: 'T', tone: 'var(--gm-warning)' }
    default:
      return { text: '修改', short: 'M', tone: 'var(--gm-warning)' }
  }
}
