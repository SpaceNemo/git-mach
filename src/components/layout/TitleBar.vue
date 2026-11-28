<template>
  <header
    class="h-[38px] shrink-0 flex items-center justify-between border-b border-[var(--gm-border)] bg-[var(--gm-sidebar)] select-none px-2 gap-2"
    data-tauri-drag-region
  >
    <!-- 左侧品牌 + 多仓库标签页 -->
    <div class="flex items-center gap-1.5 min-w-0 flex-1 overflow-x-auto no-scrollbar" data-tauri-drag-region>
      <button
        class="flex items-center gap-2 px-2 py-1 rounded-md hover:bg-[var(--gm-surface-hover)] transition-colors shrink-0"
        title="返回起始页"
        @click="appStore.activeRepoPath = null"
      >
        <BrandLogo :size="20" />
        <span class="font-semibold tracking-tight text-[13px] text-[var(--gm-text)]">GitMach</span>
      </button>

      <div class="h-4 w-px bg-[var(--gm-border)] mx-0.5 shrink-0" />

      <div class="flex items-center gap-1 min-w-0">
        <div
          v-for="tab in appStore.openTabs"
          :key="tab.path"
          class="group flex items-center gap-1.5 h-[28px] px-2.5 rounded-md text-[12px] cursor-pointer border transition-all max-w-[200px]"
          :class="
            tab.path === appStore.activeRepoPath
              ? 'bg-[var(--gm-surface)] border-[var(--gm-border-strong)] text-[var(--gm-text)] shadow-xs'
              : 'border-transparent text-[var(--gm-text-secondary)] hover:bg-[var(--gm-surface-hover)]'
          "
          @click="onSwitchTab(tab.path)"
        >
          <GitBranch :size="13" class="shrink-0 text-[var(--gm-accent)]" />
          <span class="truncate font-medium">{{ tab.name }}</span>
          <span
            v-if="tab.summary.unstagedCount + tab.summary.stagedCount > 0"
            class="font-mono text-[10px] px-1 rounded bg-[var(--gm-accent-soft)] text-[var(--gm-accent)]"
          >
            {{ tab.summary.unstagedCount + tab.summary.stagedCount }}
          </span>
          <button
            class="opacity-50 hover:opacity-100 hover:text-[var(--gm-danger)] rounded p-0.5 transition-opacity"
            title="关闭标签页"
            @click.stop="appStore.closeTab(tab.path)"
          >
            <X :size="12" />
          </button>
        </div>

        <button
          class="gm-btn h-[26px] px-2 text-[11.5px] transition-colors"
          :class="
            appStore.activeRepoPath === null
              ? 'bg-[var(--gm-surface)] border border-[var(--gm-border-strong)] text-[var(--gm-accent)]'
              : 'text-[var(--gm-text-secondary)] hover:bg-[var(--gm-surface-hover)] hover:text-[var(--gm-text)]'
          "
          title="新建标签页（克隆 / 添加 / 创建 / 本地仓库列表）"
          @click="appStore.openNewRepoTab('local')"
        >
          <Plus :size="14" />
        </button>
      </div>
    </div>

    <!-- 中间命令面板快捷键入口 -->
    <button
      class="hidden md:flex items-center gap-2 h-[26px] px-3 rounded-md border border-[var(--gm-border)] bg-[var(--gm-bg)] text-[11.5px] text-[var(--gm-text-muted)] hover:border-[var(--gm-border-strong)] hover:text-[var(--gm-text-secondary)] transition-colors shrink-0"
      @click="appStore.showCommandPalette = true"
    >
      <Search :size="12" />
      <span>命令面板 / 检索分支与操作...</span>
      <kbd class="font-mono text-[10px] px-1.5 py-0.5 rounded bg-[var(--gm-surface)] border border-[var(--gm-border)]">
        Ctrl+K
      </kbd>
    </button>

    <!-- 右侧主题快切 + 设置 + 窗口控制 -->
    <div class="flex items-center gap-1 shrink-0">
      <div class="relative" ref="themeMenuRef">
        <button
          class="gm-btn h-[28px] px-2 text-[12px] text-[var(--gm-text-secondary)] hover:bg-[var(--gm-surface-hover)] hover:text-[var(--gm-text)]"
          title="切换主题风格"
          @click="showThemeDropdown = !showThemeDropdown"
        >
          <Palette :size="14" />
          <span class="hidden sm:inline">{{ currentThemeName }}</span>
        </button>

        <div
          v-if="showThemeDropdown"
          class="absolute right-0 top-[34px] z-50 w-[240px] rounded-lg border border-[var(--gm-border-strong)] bg-[var(--gm-elevated)] p-1.5 shadow-[var(--gm-shadow)]"
        >
          <div class="px-2 py-1 text-[11px] font-medium text-[var(--gm-text-muted)]">
            界面主题预设（共 6 套）
          </div>
          <button
            v-for="th in THEMES"
            :key="th.id"
            class="w-full flex items-center gap-2.5 px-2.5 py-1.5 rounded-md text-left hover:bg-[var(--gm-menu-hover)] transition-colors"
            :class="appStore.settings.theme === th.id ? 'bg-[var(--gm-accent-soft)]' : ''"
            @click="selectTheme(th.id)"
          >
            <span
              class="w-4 h-4 rounded-full border border-white/20 shrink-0 flex items-center justify-center"
              :style="{ background: th.preview.bg }"
            >
              <span class="w-2 h-2 rounded-full" :style="{ background: th.preview.accent }" />
            </span>
            <div class="flex-1 min-w-0">
              <div class="text-[12px] font-medium text-[var(--gm-text)]">{{ th.name }}</div>
              <div class="text-[10.5px] text-[var(--gm-text-muted)] truncate">{{ th.subtitle }}</div>
            </div>
            <Check v-if="appStore.settings.theme === th.id" :size="13" class="text-[var(--gm-accent)]" />
          </button>
        </div>
      </div>

      <button
        class="gm-btn h-[28px] w-[28px] text-[var(--gm-text-secondary)] hover:bg-[var(--gm-surface-hover)] hover:text-[var(--gm-text)]"
        title="设置中心 (Ctrl+,)"
        @click="appStore.showSettingsModal = true"
      >
        <Settings :size="14" />
      </button>

      <div class="h-4 w-px bg-[var(--gm-border)] mx-0.5" />

      <button
        class="gm-btn h-[28px] w-[30px] text-[var(--gm-text-secondary)] hover:bg-[var(--gm-surface-hover)]"
        title="最小化"
        @click="winMinimize"
      >
        <Minus :size="13" />
      </button>
      <button
        class="gm-btn h-[28px] w-[30px] text-[var(--gm-text-secondary)] hover:bg-[var(--gm-surface-hover)]"
        :title="isMaximized ? '还原' : '最大化'"
        @click="winToggleMaximize"
      >
        <Copy v-if="isMaximized" :size="12" />
        <Square v-else :size="12" />
      </button>
      <button
        class="gm-btn h-[28px] w-[30px] text-[var(--gm-text-secondary)] hover:bg-[var(--gm-danger)] hover:text-white"
        title="关闭"
        @click="winClose"
      >
        <X :size="14" />
      </button>
    </div>
  </header>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { getCurrentWindow } from '@tauri-apps/api/window'
import {
  Check,
  Copy,
  GitBranch,
  Minus,
  Palette,
  Plus,
  Search,
  Settings,
  Square,
  X,
} from 'lucide-vue-next'
import BrandLogo from '@/components/common/BrandLogo.vue'
import { useAppStore } from '@/stores/useAppStore'
import { THEMES } from '@/themes/themes'

const emit = defineEmits<{
  (e: 'repo-ready', path: string): void
}>()

const appStore = useAppStore()
const showThemeDropdown = ref(false)
const themeMenuRef = ref<HTMLElement | null>(null)
const isMaximized = ref(false)

const currentThemeName = computed(
  () => THEMES.find((t) => t.id === appStore.settings.theme)?.name ?? '石墨引擎',
)

const appWindow = getCurrentWindow()

async function winMinimize() {
  await appWindow.minimize()
}

async function winToggleMaximize() {
  await appWindow.toggleMaximize()
  isMaximized.value = await appWindow.isMaximized()
}

async function winClose() {
  await appWindow.close()
}

async function onSwitchTab(path: string) {
  await appStore.switchTab(path)
  emit('repo-ready', path)
}

async function selectTheme(id: string) {
  showThemeDropdown.value = false
  await appStore.setTheme(id)
}

function handleClickOutside(ev: MouseEvent) {
  if (themeMenuRef.value && !themeMenuRef.value.contains(ev.target as Node)) {
    showThemeDropdown.value = false
  }
}

onMounted(async () => {
  window.addEventListener('click', handleClickOutside)
  try {
    isMaximized.value = await appWindow.isMaximized()
  } catch {
    // ignore
  }
})

onBeforeUnmount(() => {
  window.removeEventListener('click', handleClickOutside)
})
</script>
