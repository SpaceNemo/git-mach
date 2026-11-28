<template>
  <div
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/55 backdrop-blur-[2px]"
    @click.self="appStore.showSettingsModal = false"
  >
    <div class="w-[820px] max-w-[94vw] h-[78vh] flex rounded-xl border border-[var(--gm-border-strong)] bg-[var(--gm-elevated)] shadow-[var(--gm-shadow)] overflow-hidden">
      <!-- 左侧导航 -->
      <div class="w-[190px] shrink-0 border-r border-[var(--gm-border)] bg-[var(--gm-sidebar)] p-3 flex flex-col justify-between">
        <div class="space-y-1">
          <div class="px-2 py-1 text-[11px] font-semibold uppercase tracking-wider text-[var(--gm-text-muted)]">
            设置中心
          </div>
          <button
            v-for="tab in tabs"
            :key="tab.id"
            class="w-full flex items-center gap-2 px-2.5 py-2 rounded-md text-[12.5px] text-left cursor-pointer transition-colors"
            :class="
              activeTab === tab.id
                ? 'bg-[var(--gm-accent-soft)] text-[var(--gm-accent)] font-medium'
                : 'text-[var(--gm-text-secondary)] hover:bg-[var(--gm-surface-hover)]'
            "
            @click="activeTab = tab.id"
          >
            <component :is="tab.icon" :size="14" />
            <span>{{ tab.label }}</span>
          </button>
        </div>

        <button
          type="button"
          title="查看关于 GitMach"
          class="w-full p-2.5 rounded-lg border flex items-center gap-2.5 text-left cursor-pointer transition-colors"
          :class="
            activeTab === 'about'
              ? 'border-[var(--gm-accent)] bg-[var(--gm-accent-soft)]'
              : 'border-[var(--gm-border)] bg-[var(--gm-surface)] hover:border-[var(--gm-border-strong)] hover:bg-[var(--gm-surface-hover)]'
          "
          @click="activeTab = 'about'"
        >
          <BrandLogo :size="26" />
          <div class="min-w-0">
            <div class="text-[12px] font-semibold text-[var(--gm-text)]">GitMach</div>
            <div class="font-mono text-[10.5px] text-[var(--gm-text-muted)]">v{{ appVersion }}</div>
          </div>
        </button>
      </div>

      <!-- 右侧内容 -->
      <div class="flex-1 flex flex-col min-w-0 overflow-hidden bg-[var(--gm-bg)]">
        <div class="px-5 py-3.5 border-b border-[var(--gm-border)] flex items-center justify-between shrink-0">
          <h3 class="text-[14.5px] font-semibold text-[var(--gm-text)]">
            {{ tabs.find((t) => t.id === activeTab)?.label }}
          </h3>
          <button class="text-[var(--gm-text-muted)] hover:text-[var(--gm-text)]" @click="appStore.showSettingsModal = false">
            <X :size="16" />
          </button>
        </div>

        <div class="flex-1 overflow-y-auto p-5 space-y-5">
          <!-- 主题与外观 -->
          <template v-if="activeTab === 'theme'">
            <div class="grid grid-cols-2 gap-3">
              <button
                v-for="th in THEMES"
                :key="th.id"
                class="p-3 rounded-xl border text-left transition-all cursor-pointer"
                :class="
                  draft.theme === th.id
                    ? 'border-[var(--gm-accent)] bg-[var(--gm-accent-soft)]'
                    : 'border-[var(--gm-border)] bg-[var(--gm-surface)] hover:border-[var(--gm-border-strong)]'
                "
                @click="selectTheme(th.id)"
              >
                <div class="flex items-center justify-between mb-2">
                  <span class="text-[13px] font-semibold text-[var(--gm-text)]">{{ th.name }}</span>
                  <span class="text-[10.5px] px-1.5 py-0.5 rounded bg-[var(--gm-bg)] text-[var(--gm-text-muted)]">
                    {{ th.mode === 'dark' ? '深色' : '浅色' }}
                  </span>
                </div>
                <div class="text-[11.5px] text-[var(--gm-text-secondary)] mb-2.5">{{ th.subtitle }}</div>
                <div class="h-6 rounded-md border border-black/15 flex overflow-hidden">
                  <div class="flex-1" :style="{ background: th.preview.bg }" />
                  <div class="flex-1" :style="{ background: th.preview.surface }" />
                  <div class="w-10" :style="{ background: th.preview.accent }" />
                </div>
              </button>
            </div>

            <label class="flex items-center gap-2 text-[12.5px] cursor-pointer pt-2">
              <input v-model="draft.followSystemTheme" type="checkbox" class="accent-[var(--gm-accent)]" />
              <span>自动跟随操作系统深浅色模式切换</span>
            </label>
          </template>

          <!-- Git 用户信息 -->
          <template v-else-if="activeTab === 'git'">
            <div class="flex items-center gap-2">
              <button
                class="gm-btn h-7 px-3 text-[12px] border"
                :class="gitScope === 'global' ? 'border-[var(--gm-accent)] bg-[var(--gm-accent-soft)] text-[var(--gm-accent)]' : 'border-[var(--gm-border)]'"
                @click="loadGitCfg('global')"
              >
                全局配置 (--global)
              </button>
              <button
                v-if="appStore.activeRepoPath"
                class="gm-btn h-7 px-3 text-[12px] border"
                :class="gitScope === 'local' ? 'border-[var(--gm-accent)] bg-[var(--gm-accent-soft)] text-[var(--gm-accent)]' : 'border-[var(--gm-border)]'"
                @click="loadGitCfg('local')"
              >
                当前仓库 (--local)
              </button>
            </div>

            <div class="space-y-3">
              <div>
                <label class="block text-[11.5px] text-[var(--gm-text-secondary)] mb-1">用户名 (user.name)</label>
                <input v-model="gitCfg.name" class="gm-input w-full h-8 px-2.5 text-[12.5px]" />
              </div>
              <div>
                <label class="block text-[11.5px] text-[var(--gm-text-secondary)] mb-1">邮箱地址 (user.email)</label>
                <input v-model="gitCfg.email" class="gm-input w-full h-8 px-2.5 text-[12.5px]" />
              </div>
              <div>
                <label class="block text-[11.5px] text-[var(--gm-text-secondary)] mb-1">GPG 签名密钥 ID (user.signingkey)</label>
                <input v-model="gitCfg.signingKey" class="gm-input w-full h-8 px-2.5 text-[12.5px] font-mono" />
              </div>
              <label class="flex items-center gap-2 text-[12px] cursor-pointer">
                <input v-model="gitCfg.gpgSign" type="checkbox" class="accent-[var(--gm-accent)]" />
                <span>默认开启提交签名 (commit.gpgsign)</span>
              </label>
              <button class="gm-btn h-8 px-4 text-[12px] bg-[var(--gm-accent)] text-[var(--gm-accent-text)]" @click="saveGitCfg">
                保存 Git 用户配置
              </button>
            </div>
          </template>

          <!-- 性能与外部工具 -->
          <template v-else-if="activeTab === 'perf'">
            <div class="space-y-4">
              <div class="grid grid-cols-2 gap-3">
                <div>
                  <label class="block text-[11.5px] text-[var(--gm-text-secondary)] mb-1">大文件安全拦截阈值 (MB)</label>
                  <input v-model.number="draft.largeFileThresholdMb" type="number" min="1" class="gm-input w-full h-8 px-2.5 text-[12.5px] font-mono" />
                </div>
                <div>
                  <label class="block text-[11.5px] text-[var(--gm-text-secondary)] mb-1">历史分页滑动窗口大小</label>
                  <input v-model.number="draft.historyPageSize" type="number" min="50" max="500" class="gm-input w-full h-8 px-2.5 text-[12.5px] font-mono" />
                </div>
              </div>

              <div>
                <label class="block text-[11.5px] text-[var(--gm-text-secondary)] mb-1">外部 Diff 工具命令/路径（留空则使用 git difftool）</label>
                <input v-model="draft.externalDiffTool" class="gm-input w-full h-8 px-2.5 text-[12.5px] font-mono" placeholder="例如 code --diff 或 bcompare" />
              </div>

              <div>
                <label class="block text-[11.5px] text-[var(--gm-text-secondary)] mb-1">外部 Merge 工具命令/路径</label>
                <input v-model="draft.externalMergeTool" class="gm-input w-full h-8 px-2.5 text-[12.5px] font-mono" placeholder="例如 code --wait" />
              </div>

              <div>
                <label class="block text-[11.5px] text-[var(--gm-text-secondary)] mb-1">首选终端程序（留空自动调用 Windows Terminal / PowerShell）</label>
                <input v-model="draft.terminalApp" class="gm-input w-full h-8 px-2.5 text-[12.5px] font-mono" placeholder="wt / pwsh / cmd" />
              </div>
            </div>
          </template>

          <!-- 提交模板 -->
          <template v-else-if="activeTab === 'templates'">
            <div class="space-y-3">
              <div v-for="(tpl, idx) in draft.commitTemplates" :key="tpl.id" class="p-3 rounded-lg border border-[var(--gm-border)] bg-[var(--gm-surface)] space-y-2">
                <div class="flex items-center justify-between gap-2">
                  <input v-model="tpl.name" class="gm-input h-7 px-2 text-[12px] flex-1" placeholder="模板名称" />
                  <button class="text-[var(--gm-text-muted)] hover:text-[var(--gm-danger)]" @click="draft.commitTemplates.splice(idx, 1)">
                    <Trash2 :size="14" />
                  </button>
                </div>
                <textarea v-model="tpl.content" rows="3" class="gm-input w-full p-2 text-[12px] font-mono" />
              </div>
              <button
                class="gm-btn h-8 px-3 text-[12px] border border-[var(--gm-border-strong)]"
                @click="draft.commitTemplates.push({ id: `tpl-${Date.now()}`, name: '自定义模板', content: '' })"
              >
                + 新增提交模板
              </button>
            </div>
          </template>

          <!-- 快捷键 -->
          <template v-else-if="activeTab === 'shortcuts'">
            <div class="rounded-lg border border-[var(--gm-border)] divide-y divide-[var(--gm-border)]">
              <div v-for="sc in draft.shortcuts" :key="sc.action" class="px-3.5 py-2.5 flex items-center justify-between text-[12.5px]">
                <span>{{ sc.label }}</span>
                <input v-model="sc.keys" class="gm-input h-7 w-[140px] px-2 text-center font-mono text-[11.5px]" />
              </div>
            </div>
          </template>

          <!-- 关于 GitMach -->
          <template v-else-if="activeTab === 'about'">
            <div class="space-y-4">
              <!-- 品牌头卡片 -->
              <div class="p-4 rounded-xl border border-[var(--gm-border)] bg-[var(--gm-surface)] flex items-center justify-between gap-4">
                <div class="flex items-center gap-4 min-w-0">
                  <BrandLogo :size="56" />
                  <div class="min-w-0">
                    <div class="flex items-center gap-2 flex-wrap">
                      <span class="text-[18px] font-bold tracking-tight text-[var(--gm-text)]">GitMach</span>
                      <span class="px-2 py-0.5 rounded-md text-[11px] font-mono font-medium bg-[var(--gm-accent-soft)] text-[var(--gm-accent)]">
                        v{{ appVersion }}
                      </span>
                      <span class="px-2 py-0.5 rounded-md text-[11px] font-medium border border-[var(--gm-border)] text-[var(--gm-text-secondary)]">
                        GPL-3.0
                      </span>
                    </div>
                    <p class="mt-1 text-[12.5px] text-[var(--gm-text-secondary)]">
                      基于 Tauri 2.0 构建的高性能 Git 桌面客户端
                    </p>
                  </div>
                </div>

                <button
                  type="button"
                  class="gm-btn h-8 px-3 text-[12px] border border-[var(--gm-border-strong)] bg-[var(--gm-bg)] hover:bg-[var(--gm-surface-hover)] shrink-0 flex items-center gap-1.5"
                  @click="copyAboutInfo"
                >
                  <Check v-if="copiedInfo" :size="13" class="text-[var(--gm-success)]" />
                  <Copy v-else :size="13" />
                  <span>{{ copiedInfo ? '已复制' : '复制软件信息' }}</span>
                </button>
              </div>

              <!-- 软件介绍卡片 -->
              <div class="p-4 rounded-xl border border-[var(--gm-border)] bg-[var(--gm-surface)] space-y-2">
                <div class="text-[12.5px] font-semibold text-[var(--gm-text)]">软件简介</div>
                <p class="text-[12px] leading-relaxed text-[var(--gm-text-secondary)]">
                  GitMach 面向中大型工程仓库日常开发场景设计，采用 Rust 原生后端与 Vue 3 前端架构，提供大仓库状态加速刷新、基于内存映射的大文件分块预览、Web Worker 异步 Diff 对比（统一视图与双栏对比）、SVG 提交历史图谱、批量 Cherry-pick、交互式 Rebase、三向冲突解决及多套深浅色主题支持。
                </p>
              </div>

              <!-- 版本与开源信息列表 -->
              <div class="rounded-xl border border-[var(--gm-border)] bg-[var(--gm-surface)] divide-y divide-[var(--gm-border)]">
                <div class="px-4 py-2.5 flex items-center justify-between gap-4 text-[12.5px]">
                  <span class="text-[var(--gm-text-secondary)] shrink-0">当前版本</span>
                  <span class="font-mono text-[var(--gm-text)]">v{{ appVersion }}</span>
                </div>
                <div class="px-4 py-2.5 flex items-center justify-between gap-4 text-[12.5px]">
                  <span class="text-[var(--gm-text-secondary)] shrink-0">运行环境</span>
                  <span class="font-mono text-[var(--gm-text)]">Tauri v{{ tauriVersion }} · Vue 3 · Rust</span>
                </div>
                <div class="px-4 py-2.5 flex items-center justify-between gap-4 text-[12.5px]">
                  <span class="text-[var(--gm-text-secondary)] shrink-0">版权归属</span>
                  <span class="text-[var(--gm-text)]">Copyright (C) 2026 caolulu</span>
                </div>
                <div class="px-4 py-2.5 flex items-center justify-between gap-4 text-[12.5px]">
                  <span class="text-[var(--gm-text-secondary)] shrink-0">GitHub 作者</span>
                  <button
                    type="button"
                    class="inline-flex items-center gap-1 text-[var(--gm-accent)] hover:underline cursor-pointer"
                    @click="openExternal('https://github.com/SpaceNemo')"
                  >
                    <span>SpaceNemo</span>
                    <ExternalLink :size="12" />
                  </button>
                </div>
                <div class="px-4 py-2.5 flex items-center justify-between gap-4 text-[12.5px]">
                  <span class="text-[var(--gm-text-secondary)] shrink-0">开源仓库</span>
                  <button
                    type="button"
                    class="inline-flex items-center gap-1 font-mono text-[12px] text-[var(--gm-accent)] hover:underline cursor-pointer truncate"
                    @click="openExternal('https://github.com/SpaceNemo/git-mach')"
                  >
                    <span class="truncate">https://github.com/SpaceNemo/git-mach</span>
                    <ExternalLink :size="12" class="shrink-0" />
                  </button>
                </div>
                <div class="px-4 py-2.5 flex items-center justify-between gap-4 text-[12.5px]">
                  <span class="text-[var(--gm-text-secondary)] shrink-0">联系邮箱</span>
                  <div class="flex items-center gap-2">
                    <span class="font-mono text-[var(--gm-text)]">caoluluu@163.com</span>
                    <button
                      type="button"
                      title="复制邮箱"
                      class="p-1 rounded hover:bg-[var(--gm-surface-hover)] text-[var(--gm-text-muted)] hover:text-[var(--gm-text)] cursor-pointer"
                      @click="copyText('caoluluu@163.com', '邮箱地址已复制')"
                    >
                      <Copy :size="12" />
                    </button>
                  </div>
                </div>
                <div class="px-4 py-2.5 flex items-center justify-between gap-4 text-[12.5px]">
                  <span class="text-[var(--gm-text-secondary)] shrink-0">开源协议</span>
                  <button
                    type="button"
                    class="inline-flex items-center gap-1 text-[var(--gm-accent)] hover:underline cursor-pointer"
                    @click="openExternal('https://www.gnu.org/licenses/gpl-3.0.html')"
                  >
                    <span>GNU General Public License v3.0 (GPL-3.0)</span>
                    <ExternalLink :size="12" />
                  </button>
                </div>
              </div>

              <!-- 底部快捷操作按钮组 -->
              <div class="flex flex-wrap items-center gap-2">
                <button
                  type="button"
                  class="gm-btn h-8 px-3 text-[12px] border border-[var(--gm-border-strong)] bg-[var(--gm-surface)] hover:bg-[var(--gm-surface-hover)] flex items-center gap-1.5"
                  @click="openExternal('https://github.com/SpaceNemo/git-mach')"
                >
                  <ExternalLink :size="13" />
                  <span>访问 GitHub 仓库</span>
                </button>
                <button
                  type="button"
                  class="gm-btn h-8 px-3 text-[12px] border border-[var(--gm-border-strong)] bg-[var(--gm-surface)] hover:bg-[var(--gm-surface-hover)] flex items-center gap-1.5"
                  @click="openExternal('https://github.com/SpaceNemo/git-mach/issues')"
                >
                  <ExternalLink :size="13" />
                  <span>反馈问题 (Issues)</span>
                </button>
                <button
                  type="button"
                  class="gm-btn h-8 px-3 text-[12px] border border-[var(--gm-border-strong)] bg-[var(--gm-surface)] hover:bg-[var(--gm-surface-hover)] flex items-center gap-1.5"
                  @click="openExternal('https://www.gnu.org/licenses/gpl-3.0.html')"
                >
                  <Scale :size="13" />
                  <span>查看 GPL-3.0 协议</span>
                </button>
              </div>

              <div class="pt-1 text-center text-[11px] text-[var(--gm-text-muted)]">
                Copyright (C) 2026 caolulu (SpaceNemo). Licensed under GPL-3.0-only.
              </div>
            </div>
          </template>
        </div>

        <div class="px-5 py-3 border-t border-[var(--gm-border)] bg-[var(--gm-surface)] flex justify-end gap-2 shrink-0">
          <button class="gm-btn h-8 px-4 text-[12px] border border-[var(--gm-border)]" @click="appStore.showSettingsModal = false">
            关闭
          </button>
          <button
            v-if="activeTab !== 'about'"
            class="gm-btn h-8 px-5 text-[12px] bg-[var(--gm-accent)] text-[var(--gm-accent-text)]"
            @click="saveAll"
          >
            保存应用设置
          </button>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { onBeforeUnmount, onMounted, reactive, ref } from 'vue'
import { getTauriVersion, getVersion } from '@tauri-apps/api/app'
import { openUrl } from '@tauri-apps/plugin-opener'
import { Check, Copy, Cpu, ExternalLink, FileText, Info, Keyboard, Palette, Scale, Trash2, User, X } from 'lucide-vue-next'
import BrandLogo from '@/components/common/BrandLogo.vue'
import { gitApi, extractErrorMessage } from '@/api/tauri'
import { useAppStore } from '@/stores/useAppStore'
import { THEMES } from '@/themes/themes'
import type { AppSettings, GitUserConfig } from '@/types/git'

const appStore = useAppStore()
const activeTab = ref<'theme' | 'git' | 'perf' | 'templates' | 'shortcuts' | 'about'>('theme')

const tabs = [
  { id: 'theme' as const, label: '界面主题', icon: Palette },
  { id: 'git' as const, label: 'Git 用户信息', icon: User },
  { id: 'perf' as const, label: '性能与外部工具', icon: Cpu },
  { id: 'templates' as const, label: '提交模板', icon: FileText },
  { id: 'shortcuts' as const, label: '快捷键配置', icon: Keyboard },
  { id: 'about' as const, label: '关于 GitMach', icon: Info },
]

const appVersion = ref('1.0.0')
const tauriVersion = ref('2.x')
const copiedInfo = ref(false)
let copyTimer: ReturnType<typeof setTimeout> | null = null

const draft = reactive<AppSettings>(JSON.parse(JSON.stringify(appStore.settings)))
const gitScope = ref<'global' | 'local'>('global')
const gitCfg = reactive<GitUserConfig>({
  scope: 'global',
  name: '',
  email: '',
  signingKey: '',
  gpgSign: false,
})

function selectTheme(id: string) {
  draft.theme = id
  void appStore.saveSettings(JSON.parse(JSON.stringify(draft)))
}

async function openExternal(url: string) {
  try {
    await openUrl(url)
  } catch {
    window.open(url, '_blank', 'noopener,noreferrer')
  }
}

async function copyText(text: string, successMsg: string) {
  try {
    await navigator.clipboard.writeText(text)
    appStore.pushToast('success', successMsg)
    return true
  } catch (e) {
    appStore.pushToast('error', '复制失败', extractErrorMessage(e))
    return false
  }
}

async function copyAboutInfo() {
  const info = [
    `GitMach v${appVersion.value}`,
    `运行环境: Tauri v${tauriVersion.value} / Vue 3 / Rust`,
    `开源协议: GNU General Public License v3.0 (GPL-3.0-only)`,
    `版权归属: Copyright (C) 2026 caolulu`,
    `作者主页: https://github.com/SpaceNemo`,
    `开源仓库: https://github.com/SpaceNemo/git-mach`,
    `联系邮箱: caoluluu@163.com`,
  ].join('\n')

  if (await copyText(info, '软件信息已复制到剪贴板')) {
    copiedInfo.value = true
    if (copyTimer) clearTimeout(copyTimer)
    copyTimer = setTimeout(() => {
      copiedInfo.value = false
    }, 2000)
  }
}

async function loadGitCfg(scope: 'global' | 'local') {
  gitScope.value = scope
  try {
    const res = await gitApi.getGitUserConfig(appStore.activeRepoPath, scope)
    Object.assign(gitCfg, res)
  } catch {
    // ignore
  }
}

async function saveGitCfg() {
  try {
    await gitApi.setGitUserConfig(appStore.activeRepoPath, { ...gitCfg })
    appStore.pushToast('success', 'Git 用户配置已保存')
  } catch (e) {
    appStore.pushToast('error', '保存 Git 配置失败', extractErrorMessage(e))
  }
}

async function saveAll() {
  await appStore.saveSettings(JSON.parse(JSON.stringify(draft)))
  appStore.pushToast('success', '应用设置已保存')
  appStore.showSettingsModal = false
}

onMounted(() => {
  void loadGitCfg('global')
  void (async () => {
    try {
      const [ver, tauriVer] = await Promise.all([getVersion(), getTauriVersion()])
      if (ver) appVersion.value = ver
      if (tauriVer) tauriVersion.value = tauriVer
    } catch {
      // 非 Tauri 环境下保留默认版本号
    }
  })()
})

onBeforeUnmount(() => {
  if (copyTimer) clearTimeout(copyTimer)
})
</script>
