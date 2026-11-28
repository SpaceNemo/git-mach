<template>
  <div class="h-full overflow-y-auto p-6 bg-[var(--gm-bg)] space-y-6">
    <!-- 子模块管理 -->
    <section class="rounded-xl border border-[var(--gm-border)] bg-[var(--gm-surface)] overflow-hidden">
      <div class="px-4 py-3 border-b border-[var(--gm-border)] flex flex-wrap items-center justify-between gap-2">
        <div class="flex items-center gap-2">
          <Box :size="16" class="text-[var(--gm-accent)]" />
          <h3 class="text-[13.5px] font-semibold text-[var(--gm-text)]">
            子模块管理 (Submodules · {{ branchStore.submodules.length }})
          </h3>
        </div>
        <div class="flex items-center gap-2">
          <button class="gm-btn h-7 px-3 text-[11.5px] border border-[var(--gm-border)]" @click="subAction('init')">初始化</button>
          <button class="gm-btn h-7 px-3 text-[11.5px] border border-[var(--gm-border)]" @click="subAction('sync')">同步 URL</button>
          <button class="gm-btn h-7 px-3 text-[11.5px] bg-[var(--gm-accent)] text-[var(--gm-accent-text)]" @click="subAction('update')">
            递归更新 (--init --recursive)
          </button>
          <button class="gm-btn h-7 px-3 text-[11.5px] border border-[var(--gm-border-strong)]" @click="showAddSub = !showAddSub">
            + 添加子模块
          </button>
        </div>
      </div>

      <div v-if="showAddSub" class="p-4 border-b border-[var(--gm-border)] bg-[var(--gm-sidebar)] grid grid-cols-1 md:grid-cols-5 gap-2">
        <input v-model="subUrl" class="gm-input md:col-span-2 h-8 px-2.5 text-[12px]" placeholder="子模块仓库 URL" />
        <input v-model="subPath" class="gm-input md:col-span-2 h-8 px-2.5 text-[12px]" placeholder="本地存放路径（例如 libs/core）" />
        <button class="gm-btn h-8 bg-[var(--gm-accent)] text-[var(--gm-accent-text)] text-[12px]" @click="addSubmodule">确认添加</button>
      </div>

      <div v-if="branchStore.submodules.length === 0" class="py-10 text-center text-[12px] text-[var(--gm-text-muted)]">
        当前仓库未配置 Git 子模块
      </div>
      <div v-else class="divide-y divide-[var(--gm-border)]">
        <div v-for="sm in branchStore.submodules" :key="sm.name" class="px-4 py-2.5 flex items-center justify-between text-[12px]">
          <div class="min-w-0">
            <div class="font-medium text-[var(--gm-text)]">{{ sm.path }}</div>
            <div class="font-mono text-[11px] text-[var(--gm-text-muted)] truncate">{{ sm.url || '未设置 URL' }}</div>
          </div>
          <div class="flex items-center gap-3 shrink-0">
            <span class="font-mono text-[11px] text-[var(--gm-text-secondary)]">{{ sm.headSha?.slice(0, 7) || '-' }}</span>
            <span class="px-2 py-0.5 rounded text-[11px] bg-[var(--gm-bg)] border border-[var(--gm-border)]">
              {{ sm.status }}
            </span>
          </div>
        </div>
      </div>
    </section>

    <!-- Git LFS 大文件追踪管理 -->
    <section class="rounded-xl border border-[var(--gm-border)] bg-[var(--gm-surface)] overflow-hidden">
      <div class="px-4 py-3 border-b border-[var(--gm-border)] flex flex-wrap items-center justify-between gap-2">
        <div class="flex items-center gap-2">
          <HardDrive :size="16" class="text-[var(--gm-info)]" />
          <h3 class="text-[13.5px] font-semibold text-[var(--gm-text)]">Git LFS 大文件存储</h3>
          <span
            v-if="branchStore.lfsStatus?.installed"
            class="font-mono text-[11px] text-[var(--gm-text-muted)]"
          >
            {{ branchStore.lfsStatus.version }}
          </span>
        </div>

        <div class="flex items-center gap-2">
          <button
            v-if="branchStore.lfsStatus?.installed && !branchStore.lfsStatus.initialized"
            class="gm-btn h-7 px-3 text-[11.5px] border border-[var(--gm-border)]"
            @click="lfsInstall"
          >
            初始化 LFS
          </button>
          <button
            class="gm-btn h-7 px-3 text-[11.5px] border border-[var(--gm-border)]"
            :disabled="!branchStore.lfsStatus?.installed"
            @click="lfsPull"
          >
            LFS Pull
          </button>
          <button
            class="gm-btn h-7 px-3 text-[11.5px] bg-[var(--gm-accent)] text-[var(--gm-accent-text)]"
            :disabled="!branchStore.lfsStatus?.installed"
            @click="lfsPush"
          >
            LFS Push
          </button>
        </div>
      </div>

      <div v-if="!branchStore.lfsStatus?.installed" class="p-6 text-[12.5px] text-[var(--gm-warning)]">
        未检测到系统安装 git-lfs。如需使用 LFS 大文件版本控制，请先安装 Git LFS 扩展。
      </div>

      <div v-else class="p-4 space-y-4">
        <div class="flex gap-2">
          <input
            v-model="lfsPattern"
            class="gm-input flex-1 h-8 px-2.5 text-[12px] font-mono"
            placeholder="添加追踪规则，例如 *.psd 或 assets/**/*.fbx"
            @keydown.enter="lfsTrack"
          />
          <button class="gm-btn h-8 px-4 text-[12px] bg-[var(--gm-accent)] text-[var(--gm-accent-text)]" @click="lfsTrack">
            添加追踪
          </button>
        </div>

        <div class="space-y-1.5">
          <div class="text-[11.5px] font-semibold text-[var(--gm-text-secondary)]">
            已追踪规则 ({{ branchStore.lfsStatus.patterns.length }})
          </div>
          <div class="flex flex-wrap gap-1.5">
            <span
              v-for="pat in branchStore.lfsStatus.patterns"
              :key="pat"
              class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-md border border-[var(--gm-border)] bg-[var(--gm-bg)] font-mono text-[11.5px]"
            >
              <span>{{ pat }}</span>
              <button class="text-[var(--gm-text-muted)] hover:text-[var(--gm-danger)]" @click="lfsUntrack(pat)">
                <X :size="11" />
              </button>
            </span>
            <span v-if="branchStore.lfsStatus.patterns.length === 0" class="text-[11.5px] text-[var(--gm-text-muted)]">
              暂无追踪通配符规则
            </span>
          </div>
        </div>

        <div class="space-y-1.5">
          <div class="text-[11.5px] font-semibold text-[var(--gm-text-secondary)]">
            受控大文件对象 ({{ branchStore.lfsStatus.files.length }})
          </div>
          <div class="rounded-lg border border-[var(--gm-border)] divide-y divide-[var(--gm-border)] max-h-[240px] overflow-y-auto">
            <div v-if="branchStore.lfsStatus.files.length === 0" class="py-6 text-center text-[11.5px] text-[var(--gm-text-muted)]">
              当前无 LFS 托管文件
            </div>
            <div v-for="f in branchStore.lfsStatus.files" :key="f.path" class="px-3 py-1.5 flex items-center justify-between text-[12px]">
              <span class="font-mono truncate">{{ f.path }}</span>
              <span class="text-[11px]" :class="f.downloaded ? 'text-[var(--gm-success)]' : 'text-[var(--gm-warning)]'">
                {{ f.downloaded ? '已拉取到本地' : '仅指针' }}
              </span>
            </div>
          </div>
        </div>
      </div>
    </section>
  </div>
</template>

<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { Box, HardDrive, X } from 'lucide-vue-next'
import { gitApi, extractErrorMessage } from '@/api/tauri'
import { useAppStore } from '@/stores/useAppStore'
import { useBranchStore } from '@/stores/useBranchStore'

const appStore = useAppStore()
const branchStore = useBranchStore()

const showAddSub = ref(false)
const subUrl = ref('')
const subPath = ref('')
const lfsPattern = ref('')

async function refresh() {
  if (appStore.activeRepoPath) {
    await branchStore.refreshSubmoduleAndLfs(appStore.activeRepoPath)
  }
}

async function subAction(action: 'init' | 'sync' | 'update') {
  if (!appStore.activeRepoPath) return
  try {
    await gitApi.submoduleAction(appStore.activeRepoPath, action)
    appStore.pushToast('success', '子模块操作完成')
    await refresh()
  } catch (e) {
    appStore.pushToast('error', '子模块操作失败', extractErrorMessage(e))
  }
}

async function addSubmodule() {
  if (!appStore.activeRepoPath || !subUrl.value.trim() || !subPath.value.trim()) return
  try {
    await gitApi.submoduleAction(appStore.activeRepoPath, 'add', subUrl.value.trim(), subPath.value.trim())
    subUrl.value = ''
    subPath.value = ''
    showAddSub.value = false
    appStore.pushToast('success', '已添加子模块')
    await refresh()
  } catch (e) {
    appStore.pushToast('error', '添加子模块失败', extractErrorMessage(e))
  }
}

async function lfsInstall() {
  if (!appStore.activeRepoPath) return
  try {
    await gitApi.lfsInstall(appStore.activeRepoPath)
    appStore.pushToast('success', 'Git LFS 初始化成功')
    await refresh()
  } catch (e) {
    appStore.pushToast('error', 'LFS 初始化失败', extractErrorMessage(e))
  }
}

async function lfsTrack() {
  if (!appStore.activeRepoPath || !lfsPattern.value.trim()) return
  try {
    await gitApi.lfsTrack(appStore.activeRepoPath, lfsPattern.value.trim())
    lfsPattern.value = ''
    appStore.pushToast('success', '已添加 LFS 追踪规则')
    await refresh()
  } catch (e) {
    appStore.pushToast('error', '添加规则失败', extractErrorMessage(e))
  }
}

async function lfsUntrack(pat: string) {
  if (!appStore.activeRepoPath) return
  try {
    await gitApi.lfsUntrack(appStore.activeRepoPath, pat)
    appStore.pushToast('info', '已移除 LFS 规则', pat)
    await refresh()
  } catch (e) {
    appStore.pushToast('error', '移除规则失败', extractErrorMessage(e))
  }
}

async function lfsPull() {
  if (!appStore.activeRepoPath) return
  try {
    await gitApi.lfsPull(appStore.activeRepoPath)
    appStore.pushToast('success', 'LFS 大文件拉取完成')
    await refresh()
  } catch (e) {
    appStore.pushToast('error', 'LFS 拉取失败', extractErrorMessage(e))
  }
}

async function lfsPush() {
  if (!appStore.activeRepoPath) return
  try {
    await gitApi.lfsPush(appStore.activeRepoPath, 'origin')
    appStore.pushToast('success', 'LFS 大文件推送完成')
  } catch (e) {
    appStore.pushToast('error', 'LFS 推送失败', extractErrorMessage(e))
  }
}

onMounted(refresh)
</script>
