<template>
  <div
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/55 backdrop-blur-[2px]"
    @click.self="!cloning && (appStore.showCloneModal = false)"
  >
    <div class="w-[540px] rounded-xl border border-[var(--gm-border-strong)] bg-[var(--gm-elevated)] p-6 shadow-[var(--gm-shadow)]">
      <div class="flex items-center justify-between mb-4">
        <div>
          <h2 class="text-[16px] font-semibold text-[var(--gm-text)]">克隆远程仓库</h2>
          <p class="text-[12px] text-[var(--gm-text-muted)] mt-0.5">
            支持浅克隆（Shallow Clone）与 UGit 风格稀疏检出（Sparse Checkout）
          </p>
        </div>
        <button
          class="text-[var(--gm-text-muted)] hover:text-[var(--gm-text)]"
          :disabled="cloning"
          @click="appStore.showCloneModal = false"
        >
          <X :size="16" />
        </button>
      </div>

      <div class="space-y-4">
        <div>
          <label class="block text-[12px] font-medium text-[var(--gm-text-secondary)] mb-1">
            远程仓库 URL
          </label>
          <input
            v-model="url"
            class="gm-input w-full h-9 px-3 text-[12.5px] font-mono"
            placeholder="https://github.com/org/repo.git 或 git@github.com:org/repo.git"
          />
        </div>

        <div>
          <label class="block text-[12px] font-medium text-[var(--gm-text-secondary)] mb-1">
            本地存放目录
          </label>
          <div class="flex gap-2">
            <input
              v-model="dest"
              class="gm-input flex-1 h-9 px-3 text-[12.5px] font-mono"
              placeholder="例如 D:\Projects\repo"
            />
            <button
              class="gm-btn h-9 px-3 text-[12px] border border-[var(--gm-border-strong)] bg-[var(--gm-surface)] text-[var(--gm-text)]"
              @click="pickDest"
            >
              浏览...
            </button>
          </div>
        </div>

        <div class="grid grid-cols-2 gap-3 pt-1">
          <div>
            <label class="flex items-center gap-2 text-[12px] font-medium text-[var(--gm-text)] cursor-pointer mb-1.5">
              <input v-model="useShallow" type="checkbox" class="accent-[var(--gm-accent)]" />
              <span>启用浅克隆 (--depth)</span>
            </label>
            <input
              v-model.number="depth"
              type="number"
              min="1"
              :disabled="!useShallow"
              class="gm-input w-full h-8 px-2.5 text-[12px] font-mono disabled:opacity-40"
            />
          </div>

          <div>
            <label class="flex items-center gap-2 text-[12px] font-medium text-[var(--gm-text)] cursor-pointer mb-1.5">
              <input v-model="useSparse" type="checkbox" class="accent-[var(--gm-accent)]" />
              <span>启用稀疏检出 (--sparse)</span>
            </label>
            <div class="text-[11px] text-[var(--gm-text-muted)] leading-tight">
              仅检出指定子目录，加速超大资源库克隆
            </div>
          </div>
        </div>

        <div v-if="useSparse">
          <label class="block text-[12px] font-medium text-[var(--gm-text-secondary)] mb-1">
            稀疏检出子目录路径（每行一个相对路径）
          </label>
          <textarea
            v-model="sparseInput"
            rows="3"
            class="gm-input w-full p-2.5 text-[12px] font-mono"
            placeholder="src/client&#10;assets/characters"
          />
        </div>

        <div v-if="cloning && appStore.currentTask" class="space-y-1.5 pt-2">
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

      <div class="flex justify-end gap-2 mt-6">
        <button
          class="gm-btn h-9 px-4 text-[12.5px] border border-[var(--gm-border)] text-[var(--gm-text-secondary)]"
          :disabled="cloning"
          @click="appStore.showCloneModal = false"
        >
          取消
        </button>
        <button
          class="gm-btn h-9 px-5 text-[12.5px] bg-[var(--gm-accent)] text-[var(--gm-accent-text)]"
          :disabled="cloning || !url.trim() || !dest.trim()"
          @click="startClone"
        >
          {{ cloning ? '正在克隆...' : '开始克隆' }}
        </button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, watch } from 'vue'
import { open } from '@tauri-apps/plugin-dialog'
import { X } from 'lucide-vue-next'
import { gitApi, extractErrorMessage } from '@/api/tauri'
import { useAppStore } from '@/stores/useAppStore'

const emit = defineEmits<{
  (e: 'repo-ready', path: string): void
}>()

const appStore = useAppStore()
const url = ref('')
const dest = ref('')
const useShallow = ref(false)
const depth = ref(1)
const useSparse = ref(false)
const sparseInput = ref('')
const cloning = ref(false)

watch(url, (val) => {
  const clean = val.trim().replace(/\.git$/, '')
  const seg = clean.split(/[/:]/).filter(Boolean).pop()
  if (seg && dest.value && !dest.value.endsWith(seg)) {
    // 保持用户已选路径不强制覆盖
  }
})

async function pickDest() {
  const dir = await open({
    directory: true,
    multiple: false,
    title: '选择克隆目标父目录',
  })
  if (typeof dir === 'string') {
    const clean = url.value.trim().replace(/\.git$/, '')
    const repoName = clean.split(/[/:]/).filter(Boolean).pop()
    dest.value = repoName ? `${dir}\\${repoName}` : dir
  }
}

async function startClone() {
  cloning.value = true
  try {
    const sparsePaths = useSparse.value
      ? sparseInput.value
          .split(/\r?\n/)
          .map((s) => s.trim())
          .filter(Boolean)
      : []
    const summary = await gitApi.cloneRepo(
      url.value.trim(),
      dest.value.trim(),
      useShallow.value ? depth.value : null,
      sparsePaths,
    )
    await appStore.openRepository(summary.path)
    appStore.pushToast('success', '仓库克隆成功', summary.name)
    appStore.showCloneModal = false
    emit('repo-ready', summary.path)
  } catch (e) {
    appStore.pushToast('error', '克隆失败', extractErrorMessage(e))
  } finally {
    cloning.value = false
  }
}
</script>
