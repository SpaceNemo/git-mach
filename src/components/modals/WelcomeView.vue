<template>
  <div class="h-full overflow-y-auto px-8 py-7 flex justify-center bg-[var(--gm-bg)]">
    <div class="w-full max-w-[1040px] flex flex-col gap-6">
      <!-- 顶部品牌与 SourceTree 风格 4 模式切换栏 -->
      <div class="flex flex-wrap items-center justify-between gap-4 pb-4 border-b border-[var(--gm-border)]">
        <div class="flex items-center gap-3.5">
          <BrandLogo :size="40" />
          <div>
            <div class="text-[10.5px] font-mono uppercase tracking-[0.18em] text-[var(--gm-accent)]">
              MACH TELEMETRY GIT ENGINE
            </div>
            <h1 class="text-[20px] font-semibold tracking-tight text-[var(--gm-text)] leading-tight">
              仓库管理中心
            </h1>
          </div>
        </div>

        <!-- 4 大核心模式：本地仓库历史 / Clone / Add / Create -->
        <div class="flex items-center rounded-lg border border-[var(--gm-border-strong)] bg-[var(--gm-surface)] p-1 gap-1">
          <button
            v-for="tab in hubTabs"
            :key="tab.id"
            class="gm-btn h-8 px-3.5 text-[12.5px] rounded-md transition-colors"
            :class="
              appStore.repoHubTab === tab.id
                ? 'bg-[var(--gm-accent)] text-[var(--gm-accent-text)] font-semibold'
                : 'text-[var(--gm-text-secondary)] hover:bg-[var(--gm-menu-hover)] hover:text-[var(--gm-text)]'
            "
            @click="appStore.repoHubTab = tab.id"
          >
            <component :is="tab.icon" :size="14" />
            <span>{{ tab.label }}</span>
          </button>
        </div>
      </div>

      <!-- 模式 1：本地仓库列表（已添加的本地仓库历史记录） -->
      <div
        v-if="appStore.repoHubTab === 'local'"
        class="rounded-xl border border-[var(--gm-border)] bg-[var(--gm-surface)] overflow-hidden"
      >
        <div class="flex flex-wrap items-center justify-between gap-3 px-4 py-3 border-b border-[var(--gm-border)]">
          <div class="flex items-center gap-2 text-[13px] font-semibold text-[var(--gm-text)]">
            <Clock :size="15" class="text-[var(--gm-accent)]" />
            <span>本地仓库历史记录</span>
            <span class="font-mono text-[11px] text-[var(--gm-text-muted)]">
              ({{ sortedRecents.length }})
            </span>
          </div>

          <div class="flex items-center gap-2">
            <div class="relative">
              <Search :size="13" class="absolute left-2.5 top-2 text-[var(--gm-text-muted)]" />
              <input
                v-model="recentFilter"
                class="gm-input h-7 w-[220px] pl-7 pr-2.5 text-[12px]"
                placeholder="筛选仓库名称或本地路径..."
              />
            </div>
            <button
              class="gm-btn h-7 px-3 text-[12px] border border-[var(--gm-border-strong)] bg-[var(--gm-bg)] hover:border-[var(--gm-accent)]"
              @click="appStore.repoHubTab = 'add'"
            >
              <FolderOpen :size="13" />
              <span>添加本地仓库</span>
            </button>
          </div>
        </div>

        <div v-if="sortedRecents.length === 0" class="py-16 px-6 text-center space-y-3">
          <Inbox :size="30" class="mx-auto text-[var(--gm-text-muted)]" />
          <div class="text-[13.5px] text-[var(--gm-text-secondary)]">暂无已添加的本地仓库记录</div>
          <div class="flex items-center justify-center gap-2.5 pt-1">
            <button
              class="gm-btn h-8 px-4 text-[12px] bg-[var(--gm-accent)] text-[var(--gm-accent-text)]"
              @click="appStore.repoHubTab = 'add'"
            >
              添加已有本地仓库
            </button>
            <button
              class="gm-btn h-8 px-4 text-[12px] border border-[var(--gm-border-strong)]"
              @click="appStore.repoHubTab = 'clone'"
            >
              克隆远程仓库
            </button>
            <button
              class="gm-btn h-8 px-4 text-[12px] border border-[var(--gm-border-strong)]"
              @click="appStore.repoHubTab = 'create'"
            >
              创建本地仓库
            </button>
          </div>
        </div>

        <div v-else class="divide-y divide-[var(--gm-border)] max-h-[460px] overflow-y-auto">
          <div
            v-for="r in sortedRecents"
            :key="r.path"
            class="group flex items-center justify-between px-4 py-3 hover:bg-[var(--gm-menu-hover)] cursor-pointer transition-colors"
            :class="repoCtxMenu.visible && repoCtxMenu.repo?.path === r.path ? 'bg-[var(--gm-menu-hover)]' : ''"
            @click="openPath(r.path)"
            @contextmenu.prevent.stop="openRepoCtxMenu($event, r)"
          >
            <div class="flex items-center gap-3 min-w-0">
              <div class="w-9 h-9 rounded-lg bg-[var(--gm-bg)] border border-[var(--gm-border)] flex items-center justify-center shrink-0">
                <GitBranch :size="16" class="text-[var(--gm-accent)]" />
              </div>
              <div class="min-w-0">
                <div class="flex items-center gap-2">
                  <span class="text-[13.5px] font-medium text-[var(--gm-text)] truncate">{{ r.name }}</span>
                  <span
                    v-if="r.pinned"
                    class="text-[10.5px] px-1.5 py-0.2 rounded bg-[var(--gm-accent-soft)] text-[var(--gm-accent)]"
                  >
                    已置顶
                  </span>
                </div>
                <div class="text-[11.5px] font-mono text-[var(--gm-text-muted)] truncate mt-0.5">
                  {{ r.path }}
                </div>
              </div>
            </div>

            <div class="flex items-center gap-1.5 shrink-0">
              <span class="text-[11.5px] text-[var(--gm-text-muted)] mr-2 hidden sm:inline">
                {{ formatRelativeTime(r.lastOpened) }}
              </span>
              <button
                class="opacity-0 group-hover:opacity-100 p-1.5 rounded hover:bg-[var(--gm-bg)] text-[var(--gm-text-secondary)]"
                title="在资源管理器中打开"
                @click.stop="openInExplorer(r.path)"
              >
                <FolderSearch :size="14" />
              </button>
              <button
                class="opacity-0 group-hover:opacity-100 p-1.5 rounded hover:bg-[var(--gm-bg)] text-[var(--gm-text-secondary)]"
                :title="r.pinned ? '取消置顶' : '置顶仓库'"
                @click.stop="appStore.togglePinRecent(r.path)"
              >
                <Pin :size="14" :class="r.pinned ? 'text-[var(--gm-accent)]' : ''" />
              </button>
              <button
                class="opacity-0 group-hover:opacity-100 p-1.5 rounded hover:bg-[var(--gm-bg)] text-[var(--gm-text-muted)] hover:text-[var(--gm-danger)]"
                title="从历史列表移除"
                @click.stop="appStore.removeRecentRepo(r.path)"
              >
                <X :size="14" />
              </button>
            </div>
          </div>
        </div>
      </div>

      <!-- 模式 2：Clone 克隆远程仓库 -->
      <div
        v-else-if="appStore.repoHubTab === 'clone'"
        class="rounded-xl border border-[var(--gm-border)] bg-[var(--gm-surface)] p-6 max-w-[680px] space-y-4"
      >
        <div>
          <h2 class="text-[15.5px] font-semibold text-[var(--gm-text)]">克隆远程仓库 (Clone)</h2>
          <p class="text-[12px] text-[var(--gm-text-muted)] mt-0.5">
            支持浅克隆（Shallow Clone）与 UGit 风格稀疏检出（Sparse Checkout）
          </p>
        </div>

        <div class="space-y-3.5">
          <div>
            <label class="block text-[12px] font-medium text-[var(--gm-text-secondary)] mb-1">源路径 / 远程仓库 URL</label>
            <input
              v-model="cloneForm.url"
              class="gm-input w-full h-9 px-3 text-[12.5px] font-mono"
              placeholder="https://github.com/org/repo.git 或 git@github.com:org/repo.git"
            />
          </div>

          <div>
            <label class="block text-[12px] font-medium text-[var(--gm-text-secondary)] mb-1">目标本地路径</label>
            <div class="flex gap-2">
              <input
                v-model="cloneForm.dest"
                class="gm-input flex-1 h-9 px-3 text-[12.5px] font-mono"
                placeholder="例如 D:\Projects\repo"
              />
              <button
                class="gm-btn h-9 px-3.5 text-[12px] border border-[var(--gm-border-strong)] bg-[var(--gm-bg)]"
                @click="pickCloneDest"
              >
                浏览...
              </button>
            </div>
          </div>

          <div class="grid grid-cols-2 gap-4 pt-1">
            <div>
              <label class="flex items-center gap-2 text-[12px] font-medium cursor-pointer mb-1.5">
                <input v-model="cloneForm.useShallow" type="checkbox" class="accent-[var(--gm-accent)]" />
                <span>启用浅克隆 (--depth)</span>
              </label>
              <input
                v-model.number="cloneForm.depth"
                type="number"
                min="1"
                :disabled="!cloneForm.useShallow"
                class="gm-input w-full h-8 px-2.5 text-[12px] font-mono disabled:opacity-40"
              />
            </div>

            <div>
              <label class="flex items-center gap-2 text-[12px] font-medium cursor-pointer mb-1.5">
                <input v-model="cloneForm.useSparse" type="checkbox" class="accent-[var(--gm-accent)]" />
                <span>启用稀疏检出 (--sparse)</span>
              </label>
              <div class="text-[11px] text-[var(--gm-text-muted)]">仅检出指定子目录，加速超大仓库克隆</div>
            </div>
          </div>

          <div v-if="cloneForm.useSparse">
            <label class="block text-[12px] font-medium text-[var(--gm-text-secondary)] mb-1">
              稀疏检出子目录路径（每行一个）
            </label>
            <textarea
              v-model="cloneForm.sparseInput"
              rows="3"
              class="gm-input w-full p-2.5 text-[12px] font-mono"
              placeholder="src/client&#10;assets/models"
            />
          </div>

          <div v-if="cloneForm.cloning && appStore.currentTask" class="space-y-1.5 pt-2">
            <div class="flex justify-between text-[11.5px] text-[var(--gm-text-secondary)]">
              <span class="truncate">{{ appStore.currentTask.message }}</span>
              <span class="font-mono">{{ appStore.currentTask.progress ?? '...' }}%</span>
            </div>
            <div class="h-1.5 rounded-full bg-[var(--gm-bg)] overflow-hidden">
              <div
                v-if="appStore.currentTask.progress != null"
                class="h-full bg-[var(--gm-accent)] transition-all"
                :style="{ width: `${appStore.currentTask.progress}%` }"
              />
              <div v-else class="h-full w-full gm-mach-shimmer" />
            </div>
          </div>
        </div>

        <div class="flex justify-end gap-2 pt-2">
          <button
            class="gm-btn h-9 px-5 text-[12.5px] bg-[var(--gm-accent)] text-[var(--gm-accent-text)]"
            :disabled="cloneForm.cloning || !cloneForm.url.trim() || !cloneForm.dest.trim()"
            @click="startClone"
          >
            {{ cloneForm.cloning ? '正在克隆...' : '开始克隆' }}
          </button>
        </div>
      </div>

      <!-- 模式 3：Add 添加已有本地仓库 -->
      <div
        v-else-if="appStore.repoHubTab === 'add'"
        class="rounded-xl border border-[var(--gm-border)] bg-[var(--gm-surface)] p-6 max-w-[680px] space-y-4"
      >
        <div>
          <h2 class="text-[15.5px] font-semibold text-[var(--gm-text)]">添加已有本地仓库 (Add)</h2>
          <p class="text-[12px] text-[var(--gm-text-muted)] mt-0.5">
            选择磁盘中已存在的 Git 仓库工作目录，添加到本地仓库历史并立即打开
          </p>
        </div>

        <div>
          <label class="block text-[12px] font-medium text-[var(--gm-text-secondary)] mb-1">本地仓库工作路径</label>
          <div class="flex gap-2">
            <input
              v-model="addPathInput"
              class="gm-input flex-1 h-9 px-3 text-[12.5px] font-mono"
              placeholder="例如 D:\Git\Warehouse\my-project"
              @keydown.enter="confirmAddLocal"
            />
            <button
              class="gm-btn h-9 px-3.5 text-[12px] border border-[var(--gm-border-strong)] bg-[var(--gm-bg)]"
              @click="pickExistingRepo"
            >
              浏览...
            </button>
          </div>
        </div>

        <div class="flex justify-end pt-2">
          <button
            class="gm-btn h-9 px-5 text-[12.5px] bg-[var(--gm-accent)] text-[var(--gm-accent-text)]"
            :disabled="!addPathInput.trim()"
            @click="confirmAddLocal"
          >
            添加并打开仓库
          </button>
        </div>
      </div>

      <!-- 模式 4：Create 创建新本地仓库 -->
      <div
        v-else-if="appStore.repoHubTab === 'create'"
        class="rounded-xl border border-[var(--gm-border)] bg-[var(--gm-surface)] p-6 max-w-[680px] space-y-4"
      >
        <div>
          <h2 class="text-[15.5px] font-semibold text-[var(--gm-text)]">创建新本地仓库 (Create)</h2>
          <p class="text-[12px] text-[var(--gm-text-muted)] mt-0.5">
            在指定目录执行 git init 初始化全新的本地 Git 仓库并添加到历史列表
          </p>
        </div>

        <div>
          <label class="block text-[12px] font-medium text-[var(--gm-text-secondary)] mb-1">目标目录路径</label>
          <div class="flex gap-2">
            <input
              v-model="createPathInput"
              class="gm-input flex-1 h-9 px-3 text-[12.5px] font-mono"
              placeholder="例如 D:\Projects\new-repo"
              @keydown.enter="confirmCreateLocal"
            />
            <button
              class="gm-btn h-9 px-3.5 text-[12px] border border-[var(--gm-border-strong)] bg-[var(--gm-bg)]"
              @click="pickCreateRepo"
            >
              浏览...
            </button>
          </div>
        </div>

        <div class="flex justify-end pt-2">
          <button
            class="gm-btn h-9 px-5 text-[12.5px] bg-[var(--gm-accent)] text-[var(--gm-accent-text)]"
            :disabled="!createPathInput.trim()"
            @click="confirmCreateLocal"
          >
            创建并打开仓库
          </button>
        </div>
      </div>
    </div>

    <!-- 本地仓库历史右键菜单 -->
    <Teleport to="body">
      <div
        v-if="repoCtxMenu.visible && repoCtxMenu.repo"
        class="fixed z-[90] min-w-[210px] rounded-lg border border-[var(--gm-border-strong)] bg-[var(--gm-elevated)] py-1.5 shadow-[var(--gm-shadow)] text-[12.5px]"
        :style="{ left: `${repoCtxMenu.x}px`, top: `${repoCtxMenu.y}px` }"
        @click.stop
        @contextmenu.prevent
      >
        <button
          type="button"
          class="w-full px-3 py-1.5 flex items-center gap-2.5 text-left text-[var(--gm-text)] hover:bg-[var(--gm-menu-hover)] cursor-pointer transition-colors"
          @click="handleCtxOpen"
        >
          <FolderOpen :size="14" class="text-[var(--gm-accent)] shrink-0" />
          <span>打开</span>
        </button>
        <button
          type="button"
          class="w-full px-3 py-1.5 flex items-center gap-2.5 text-left text-[var(--gm-text)] hover:bg-[var(--gm-menu-hover)] cursor-pointer transition-colors"
          @click="handleCtxExplorer"
        >
          <FolderSearch :size="14" class="text-[var(--gm-text-secondary)] shrink-0" />
          <span>在资源管理器中打开</span>
        </button>
        <button
          type="button"
          class="w-full px-3 py-1.5 flex items-center gap-2.5 text-left text-[var(--gm-text)] hover:bg-[var(--gm-menu-hover)] cursor-pointer transition-colors"
          @click="handleCtxPin"
        >
          <Pin :size="14" :class="repoCtxMenu.repo.pinned ? 'text-[var(--gm-accent)]' : 'text-[var(--gm-text-secondary)]'" class="shrink-0" />
          <span>{{ repoCtxMenu.repo.pinned ? '取消置顶' : '置顶仓库' }}</span>
        </button>
        <button
          type="button"
          class="w-full px-3 py-1.5 flex items-center gap-2.5 text-left text-[var(--gm-text)] hover:bg-[var(--gm-menu-hover)] cursor-pointer transition-colors"
          @click="handleCtxRename"
        >
          <Pencil :size="14" class="text-[var(--gm-text-secondary)] shrink-0" />
          <span>重命名</span>
        </button>
        <div class="my-1 border-t border-[var(--gm-border)]" />
        <button
          type="button"
          class="w-full px-3 py-1.5 flex items-center gap-2.5 text-left text-[var(--gm-danger)] hover:bg-[var(--gm-menu-hover)] cursor-pointer transition-colors"
          @click="handleCtxRemove"
        >
          <Trash2 :size="14" class="shrink-0" />
          <span>从历史列表移除</span>
        </button>
      </div>
    </Teleport>

    <!-- 重命名本地仓库弹窗 -->
    <Teleport to="body">
      <div
        v-if="renameModal.visible && renameModal.repo"
        class="fixed inset-0 z-[95] flex items-center justify-center bg-black/55 backdrop-blur-[2px]"
        @click.self="closeRenameModal"
      >
        <div class="w-[440px] max-w-[92vw] rounded-xl border border-[var(--gm-border-strong)] bg-[var(--gm-elevated)] p-5 shadow-[var(--gm-shadow)] space-y-4">
          <div class="flex items-center justify-between">
            <h3 class="text-[14.5px] font-semibold text-[var(--gm-text)]">重命名仓库显示名称</h3>
            <button
              type="button"
              class="text-[var(--gm-text-muted)] hover:text-[var(--gm-text)] cursor-pointer"
              @click="closeRenameModal"
            >
              <X :size="16" />
            </button>
          </div>

          <div class="space-y-2.5">
            <div class="rounded-lg border border-[var(--gm-border)] bg-[var(--gm-surface)] px-3 py-2 space-y-1">
              <div class="text-[11px] font-mono text-[var(--gm-text-muted)] break-all">
                {{ renameModal.repo.path }}
              </div>
              <div class="text-[11px] text-[var(--gm-text-muted)]">
                仅修改在 GitMach 中显示的名称，不会更改磁盘文件夹名称。
              </div>
            </div>

            <div>
              <label class="block text-[12px] font-medium text-[var(--gm-text-secondary)] mb-1">
                仓库显示名称
              </label>
              <input
                ref="renameInputRef"
                v-model="renameModal.name"
                type="text"
                class="gm-input w-full h-9 px-3 text-[12.5px]"
                placeholder="输入新的显示名称"
                @keydown.enter="confirmRenameRepo"
                @keydown.esc="closeRenameModal"
              />
            </div>
          </div>

          <div class="flex items-center justify-between gap-2 pt-1">
            <button
              type="button"
              class="gm-btn h-8 px-3 text-[12px] border border-[var(--gm-border)] text-[var(--gm-text-secondary)] hover:text-[var(--gm-text)]"
              @click="resetDefaultRepoName"
            >
              恢复默认名称
            </button>
            <div class="flex items-center gap-2">
              <button
                type="button"
                class="gm-btn h-8 px-4 text-[12px] border border-[var(--gm-border)]"
                @click="closeRenameModal"
              >
                取消
              </button>
              <button
                type="button"
                class="gm-btn h-8 px-4 text-[12px] bg-[var(--gm-accent)] text-[var(--gm-accent-text)]"
                @click="confirmRenameRepo"
              >
                保存
              </button>
            </div>
          </div>
        </div>
      </div>
    </Teleport>
  </div>
</template>

<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, reactive, ref } from 'vue'
import { open } from '@tauri-apps/plugin-dialog'
import {
  Clock,
  DownloadCloud,
  FolderOpen,
  FolderPlus,
  FolderSearch,
  GitBranch,
  Inbox,
  Pencil,
  Pin,
  Search,
  Trash2,
  X,
} from 'lucide-vue-next'
import BrandLogo from '@/components/common/BrandLogo.vue'
import { gitApi, extractErrorMessage } from '@/api/tauri'
import { useAppStore } from '@/stores/useAppStore'
import { formatRelativeTime } from '@/utils/format'
import type { RecentRepo } from '@/types/git'

const emit = defineEmits<{
  (e: 'repo-ready', path: string): void
}>()

const appStore = useAppStore()
const recentFilter = ref('')
const addPathInput = ref('')
const createPathInput = ref('')

const repoCtxMenu = reactive<{
  visible: boolean
  x: number
  y: number
  repo: RecentRepo | null
}>({
  visible: false,
  x: 0,
  y: 0,
  repo: null,
})

const renameModal = reactive<{
  visible: boolean
  repo: RecentRepo | null
  name: string
}>({
  visible: false,
  repo: null,
  name: '',
})
const renameInputRef = ref<HTMLInputElement | null>(null)

function closeRepoCtxMenu() {
  repoCtxMenu.visible = false
}

function openRepoCtxMenu(ev: MouseEvent, repo: RecentRepo) {
  const menuW = 220
  const menuH = 210
  repoCtxMenu.x = Math.min(ev.clientX, Math.max(8, window.innerWidth - menuW - 8))
  repoCtxMenu.y = Math.min(ev.clientY, Math.max(8, window.innerHeight - menuH - 8))
  repoCtxMenu.repo = repo
  repoCtxMenu.visible = true
}

async function handleCtxOpen() {
  const repo = repoCtxMenu.repo
  closeRepoCtxMenu()
  if (repo) await openPath(repo.path)
}

async function handleCtxExplorer() {
  const repo = repoCtxMenu.repo
  closeRepoCtxMenu()
  if (repo) await openInExplorer(repo.path)
}

async function handleCtxPin() {
  const repo = repoCtxMenu.repo
  closeRepoCtxMenu()
  if (repo) await appStore.togglePinRecent(repo.path)
}

async function handleCtxRename() {
  const repo = repoCtxMenu.repo
  closeRepoCtxMenu()
  if (!repo) return
  renameModal.repo = repo
  renameModal.name = repo.name
  renameModal.visible = true
  await nextTick()
  renameInputRef.value?.focus()
  renameInputRef.value?.select()
}

async function handleCtxRemove() {
  const repo = repoCtxMenu.repo
  closeRepoCtxMenu()
  if (repo) await appStore.removeRecentRepo(repo.path)
}

function closeRenameModal() {
  renameModal.visible = false
  renameModal.repo = null
}

function resetDefaultRepoName() {
  if (!renameModal.repo) return
  const defaultName = renameModal.repo.path.replace(/[\\/]+$/, '').split(/[\\/]/).pop() || renameModal.repo.path
  renameModal.name = defaultName
}

async function confirmRenameRepo() {
  if (!renameModal.repo) return
  const targetPath = renameModal.repo.path
  const nextName = renameModal.name.trim()
  await appStore.renameRecentRepo(targetPath, nextName)
  closeRenameModal()
  appStore.pushToast('success', '仓库显示名称已更新')
}

function handleCtxDismissKey(ev: KeyboardEvent) {
  if (ev.key === 'Escape') {
    closeRepoCtxMenu()
  }
}

onMounted(() => {
  window.addEventListener('click', closeRepoCtxMenu)
  window.addEventListener('keydown', handleCtxDismissKey)
  window.addEventListener('scroll', closeRepoCtxMenu, true)
})

onBeforeUnmount(() => {
  window.removeEventListener('click', closeRepoCtxMenu)
  window.removeEventListener('keydown', handleCtxDismissKey)
  window.removeEventListener('scroll', closeRepoCtxMenu, true)
})

const cloneForm = reactive({
  url: '',
  dest: '',
  useShallow: false,
  depth: 1,
  useSparse: false,
  sparseInput: '',
  cloning: false,
})

const hubTabs = [
  { id: 'local' as const, label: '本地仓库', icon: Clock },
  { id: 'clone' as const, label: 'Clone (克隆)', icon: DownloadCloud },
  { id: 'add' as const, label: 'Add (添加)', icon: FolderOpen },
  { id: 'create' as const, label: 'Create (创建)', icon: FolderPlus },
]

const sortedRecents = computed(() => {
  const q = recentFilter.value.trim().toLowerCase()
  return [...appStore.settings.recentRepos]
    .filter(
      (r) =>
        !q ||
        r.name.toLowerCase().includes(q) ||
        r.path.toLowerCase().includes(q),
    )
    .sort((a, b) => Number(b.pinned) - Number(a.pinned) || b.lastOpened - a.lastOpened)
})

async function openPath(path: string) {
  const res = await appStore.openRepository(path)
  if (res) emit('repo-ready', res.path)
}

async function openInExplorer(path: string) {
  try {
    await gitApi.openInExplorer(path)
  } catch (e) {
    appStore.pushToast('error', '无法打开目录', extractErrorMessage(e))
  }
}

async function pickExistingRepo() {
  const selected = await open({
    directory: true,
    multiple: false,
    title: '选择本地 Git 仓库目录',
  })
  if (typeof selected === 'string') {
    addPathInput.value = selected
  }
}

async function confirmAddLocal() {
  if (!addPathInput.value.trim()) return
  await openPath(addPathInput.value.trim())
}

async function pickCreateRepo() {
  const selected = await open({
    directory: true,
    multiple: false,
    title: '选择要初始化为 Git 仓库的目录',
  })
  if (typeof selected === 'string') {
    createPathInput.value = selected
  }
}

async function confirmCreateLocal() {
  const target = createPathInput.value.trim()
  if (!target) return
  try {
    const summary = await gitApi.initRepo(target)
    await appStore.openRepository(summary.path)
    appStore.pushToast('success', '已创建并打开新仓库', summary.path)
    emit('repo-ready', summary.path)
  } catch (e) {
    appStore.pushToast('error', '创建仓库失败', extractErrorMessage(e))
  }
}

async function pickCloneDest() {
  const dir = await open({
    directory: true,
    multiple: false,
    title: '选择克隆目标父目录',
  })
  if (typeof dir === 'string') {
    const clean = cloneForm.url.trim().replace(/\.git$/, '')
    const repoName = clean.split(/[/:]/).filter(Boolean).pop()
    cloneForm.dest = repoName ? `${dir}\\${repoName}` : dir
  }
}

async function startClone() {
  cloneForm.cloning = true
  try {
    const sparsePaths = cloneForm.useSparse
      ? cloneForm.sparseInput
          .split(/\r?\n/)
          .map((s) => s.trim())
          .filter(Boolean)
      : []
    const summary = await gitApi.cloneRepo(
      cloneForm.url.trim(),
      cloneForm.dest.trim(),
      cloneForm.useShallow ? cloneForm.depth : null,
      sparsePaths,
    )
    await appStore.openRepository(summary.path)
    appStore.pushToast('success', '仓库克隆成功', summary.name)
    emit('repo-ready', summary.path)
  } catch (e) {
    appStore.pushToast('error', '克隆失败', extractErrorMessage(e))
  } finally {
    cloneForm.cloning = false
  }
}
</script>
