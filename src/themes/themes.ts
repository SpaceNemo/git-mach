export interface ThemeDefinition {
  id: string
  name: string
  subtitle: string
  mode: 'dark' | 'light'
  preview: {
    bg: string
    surface: string
    accent: string
    text: string
  }
}

export const THEMES: ThemeDefinition[] = [
  {
    id: 'obsidian-mach',
    name: '石墨引擎',
    subtitle: '航空炭黑与信号琥珀（默认）',
    mode: 'dark',
    preview: {
      bg: '#111317',
      surface: '#1A1E26',
      accent: '#F59E0B',
      text: '#E6EAF0',
    },
  },
  {
    id: 'daylight-studio',
    name: '极昼工作室',
    subtitle: '冷洁纸白与钴蓝钢印',
    mode: 'light',
    preview: {
      bg: '#F4F6F9',
      surface: '#FFFFFF',
      accent: '#2563EB',
      text: '#111827',
    },
  },
  {
    id: 'abyssal-teal',
    name: '深海雷达',
    subtitle: '深海板岩与雷达青碧',
    mode: 'dark',
    preview: {
      bg: '#0C1417',
      surface: '#132024',
      accent: '#14B8A6',
      text: '#E2F1F3',
    },
  },
  {
    id: 'warm-parchment',
    name: '京都宣纸',
    subtitle: '护眼暖宣与陶土朱棕',
    mode: 'light',
    preview: {
      bg: '#F5F1E8',
      surface: '#FCF9F2',
      accent: '#C2410C',
      text: '#29231E',
    },
  },
  {
    id: 'nordic-slate',
    name: '北欧霜雪',
    subtitle: '冷灰岩板与冰川天蓝',
    mode: 'dark',
    preview: {
      bg: '#1B202A',
      surface: '#232A36',
      accent: '#38BDF8',
      text: '#E5EAF2',
    },
  },
  {
    id: 'emerald-carbon',
    name: '翠微终端',
    subtitle: '极客深碳与信号翠绿',
    mode: 'dark',
    preview: {
      bg: '#101513',
      surface: '#171F1B',
      accent: '#10B981',
      text: '#E4EDE8',
    },
  },
]

export function applyThemeToDom(themeId: string, followSystem: boolean): void {
  let target = themeId
  if (followSystem && typeof window !== 'undefined' && window.matchMedia) {
    const prefersDark = window.matchMedia('(prefers-color-scheme: dark)').matches
    const current = THEMES.find((t) => t.id === themeId)
    if (prefersDark && current?.mode === 'light') {
      target = 'obsidian-mach'
    } else if (!prefersDark && current?.mode === 'dark') {
      target = 'daylight-studio'
    }
  }
  const valid = THEMES.some((t) => t.id === target) ? target : 'obsidian-mach'
  document.documentElement.setAttribute('data-theme', valid)
}
