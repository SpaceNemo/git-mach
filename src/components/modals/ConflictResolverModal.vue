<template>
  <div
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/60 backdrop-blur-[2px]"
    @click.self="appStore.showConflictModal = false"
  >
    <div class="w-[1060px] max-w-[95vw] h-[82vh] flex flex-col rounded-xl border border-[var(--gm-border-strong)] bg-[var(--gm-elevated)] shadow-[var(--gm-shadow)] overflow-hidden">
      <!-- 顶部栏 -->
      <div class="px-5 py-3.5 border-b border-[var(--gm-border)] flex items-center justify-between shrink-0">
        <div class="flex items-center gap-3">
          <AlertTriangle :size="18" class="text-[var(--gm-danger)]" />
          <div>
            <h2 class="text-[15px] font-semibold text-[var(--gm-text)]">三向冲突解决工作台</h2>
            <p class="text-[11.5px] text-[var(--gm-text-muted)]">
              逐块选择采用当前分支（Ours）、传入分支（Theirs）或保留双方并手动编辑
            </p>
          </div>
        </div>

        <div class="flex items-center gap-2">
          <button
            class="gm-btn h-8 px-3 text-[12px] border border-[var(--gm-danger)]/40 text-[var(--gm-danger)]"
            @click="abortOp"
          >
            中止操作并恢复
          </button>
          <button
            v-if="conflictStore.conflicts.length === 0"
            class="gm-btn h-8 px-4 text-[12px] bg-[var(--gm-success)] text-white"
            @click="continueOp"
          >
            冲突已清零 · 继续完成
          </button>
          <button
            class="text-[var(--gm-text-muted)] hover:text-[var(--gm-text)] ml-1"
            @click="appStore.showConflictModal = false"
          >
            <X :size="16" />
          </button>
        </div>
      </div>

      <!-- 主体双栏 -->
      <div class="flex-1 min-h-0 flex overflow-hidden">
        <!-- 左侧冲突文件清单 -->
        <div class="w-[260px] shrink-0 border-r border-[var(--gm-border)] bg-[var(--gm-sidebar)] flex flex-col overflow-hidden">
          <div class="px-3 py-2 border-b border-[var(--gm-border)] text-[11.5px] font-semibold text-[var(--gm-text-secondary)]">
            冲突文件 ({{ conflictStore.conflicts.length }})
          </div>
          <div v-if="conflictStore.conflicts.length === 0" class="p-6 text-center text-[12px] text-[var(--gm-success)]">
            所有冲突文件均已解决！请点击右上角继续完成操作。
          </div>
          <div v-else class="flex-1 overflow-y-auto divide-y divide-[var(--gm-border)]/40">
            <div
              v-for="f in conflictStore.conflicts"
              :key="f.path"
              class="px-3 py-2 cursor-pointer text-[12px] hover:bg-[var(--gm-surface-hover)]"
              :class="conflictStore.activeFilePath === f.path ? 'bg-[var(--gm-accent-soft)] text-[var(--gm-accent)] font-medium' : 'text-[var(--gm-text)]'"
              @click="selectFile(f)"
            >
              <div class="truncate">{{ f.path }}</div>
              <div class="text-[10.5px] text-[var(--gm-text-muted)] mt-0.5">
                {{ f.hunks.length }} 处冲突块
              </div>
            </div>
          </div>
        </div>

        <!-- 右侧三向合并区 -->
        <div class="flex-1 min-w-0 flex flex-col overflow-hidden bg-[var(--gm-bg)]">
          <template v-if="activeFile">
            <div class="px-4 py-2 border-b border-[var(--gm-border)] bg-[var(--gm-surface)] flex items-center justify-between gap-2 shrink-0">
              <span class="font-mono text-[12px] truncate">{{ activeFile.path }}</span>
              <div class="flex items-center gap-2 shrink-0">
                <button
                  class="gm-btn h-7 px-2.5 text-[11.5px] border border-[var(--gm-border)]"
                  @click="resolveAllHunks('ours')"
                >
                  全部采用当前 (Ours)
                </button>
                <button
                  class="gm-btn h-7 px-2.5 text-[11.5px] border border-[var(--gm-border)]"
                  @click="resolveAllHunks('theirs')"
                >
                  全部采用传入 (Theirs)
                </button>
                <button
                  class="gm-btn h-7 px-3.5 text-[11.5px] bg-[var(--gm-accent)] text-[var(--gm-accent-text)]"
                  @click="saveResolution"
                >
                  保存并标记为已解决
                </button>
              </div>
            </div>

            <div class="flex-1 overflow-y-auto p-4 space-y-4">
              <!-- 三向块快捷决策 -->
              <div
                v-for="hunk in activeFile.hunks"
                :key="hunk.id"
                class="rounded-lg border border-[var(--gm-border-strong)] bg-[var(--gm-surface)] overflow-hidden"
              >
                <div class="px-3 py-1.5 bg-[var(--gm-sidebar)] border-b border-[var(--gm-border)] flex items-center justify-between text-[11.5px]">
                  <span class="font-mono text-[var(--gm-text-secondary)]">
                    冲突块 #{{ hunk.id + 1 }}（第 {{ hunk.startLine }}-{{ hunk.endLine }} 行）
                  </span>
                  <div class="flex items-center gap-1.5">
                    <button class="hunk-pick-btn" @click="applyHunkChoice(hunk.id, 'ours')">采用当前</button>
                    <button class="hunk-pick-btn" @click="applyHunkChoice(hunk.id, 'theirs')">采用传入</button>
                    <button class="hunk-pick-btn" @click="applyHunkChoice(hunk.id, 'both')">保留双方</button>
                  </div>
                </div>
                <div class="grid grid-cols-2 divide-x divide-[var(--gm-border)] font-mono text-[11.5px]">
                  <div class="p-2.5 overflow-x-auto" style="background: var(--gm-diff-add-bg)">
                    <div class="text-[10.5px] font-semibold mb-1 text-[var(--gm-success)]">
                      当前分支 ({{ hunk.oursLabel || 'HEAD' }})
                    </div>
                    <pre class="whitespace-pre-wrap break-all">{{ hunk.oursContent }}</pre>
                  </div>
                  <div class="p-2.5 overflow-x-auto" style="background: var(--gm-info-soft)">
                    <div class="text-[10.5px] font-semibold mb-1 text-[var(--gm-info)]">
                      传入变更 ({{ hunk.theirsLabel || 'Incoming' }})
                    </div>
                    <pre class="whitespace-pre-wrap break-all">{{ hunk.theirsContent }}</pre>
                  </div>
                </div>
              </div>

              <!-- 最终结果手改编辑器 -->
              <div class="space-y-1.5">
                <div class="text-[11.5px] font-medium text-[var(--gm-text-secondary)]">
                  合并结果预览 / 手工微调（确认无 &lt;&lt;&lt;&lt;&lt;&lt;&lt; 标记后保存）：
                </div>
                <textarea
                  v-model="editedContent"
                  rows="12"
                  class="gm-input w-full p-3 font-mono text-[12px] leading-relaxed"
                />
              </div>
            </div>
          </template>
          <div v-else class="flex-1 flex items-center justify-center text-[12.5px] text-[var(--gm-text-muted)]">
            左侧暂无选中的冲突文件
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { AlertTriangle, X } from 'lucide-vue-next'
import { gitApi, extractErrorMessage } from '@/api/tauri'
import { useAppStore } from '@/stores/useAppStore'
import { useConflictStore } from '@/stores/useConflictStore'
import type { ConflictFile } from '@/types/git'

const emit = defineEmits<{
  (e: 'refresh-all'): void
}>()

const appStore = useAppStore()
const conflictStore = useConflictStore()
const editedContent = ref('')

const activeFile = computed(
  () =>
    conflictStore.conflicts.find((f) => f.path === conflictStore.activeFilePath) ??
    conflictStore.conflicts[0] ??
    null,
)

watch(
  activeFile,
  (f) => {
    editedContent.value = f?.rawContent ?? ''
  },
  { immediate: true },
)

onMounted(async () => {
  if (appStore.activeRepoPath) {
    await conflictStore.loadConflicts(appStore.activeRepoPath)
  }
})

function selectFile(f: ConflictFile) {
  conflictStore.activeFilePath = f.path
  editedContent.value = f.rawContent
}

function replaceConflictBlock(
  raw: string,
  targetHunkIdx: number | null,
  choice: 'ours' | 'theirs' | 'both',
): string {
  const lines = raw.split(/\r?\n/)
  const out: string[] = []
  let i = 0
  let hunkIdx = 0

  while (i < lines.length) {
    if (lines[i].startsWith('<<<<<<<')) {
      i++
      const ours: string[] = []
      const theirs: string[] = []
      let sec = 0
      while (i < lines.length) {
        if (lines[i].startsWith('|||||||')) {
          sec = 1
        } else if (lines[i].startsWith('=======')) {
          sec = 2
        } else if (lines[i].startsWith('>>>>>>>')) {
          break
        } else {
          if (sec === 0) ours.push(lines[i])
          else if (sec === 2) theirs.push(lines[i])
        }
        i++
      }
      if (targetHunkIdx === null || targetHunkIdx === hunkIdx) {
        if (choice === 'ours') out.push(...ours)
        else if (choice === 'theirs') out.push(...theirs)
        else out.push(...ours, ...theirs)
      } else {
        out.push('<<<<<<< HEAD', ...ours, '=======', ...theirs, '>>>>>>> incoming')
      }
      hunkIdx++
    } else {
      out.push(lines[i])
    }
    i++
  }
  return out.join('\n')
}

function applyHunkChoice(hunkId: number, choice: 'ours' | 'theirs' | 'both') {
  editedContent.value = replaceConflictBlock(editedContent.value, hunkId, choice)
}

function resolveAllHunks(choice: 'ours' | 'theirs') {
  editedContent.value = replaceConflictBlock(editedContent.value, null, choice)
}

async function saveResolution() {
  if (!appStore.activeRepoPath || !activeFile.value) return
  if (editedContent.value.includes('<<<<<<<') || editedContent.value.includes('>>>>>>>')) {
    if (!window.confirm('文件中仍包含冲突标记，确定仍要保存吗？')) return
  }
  await conflictStore.resolveFile(
    appStore.activeRepoPath,
    activeFile.value.path,
    editedContent.value,
  )
  emit('refresh-all')
}

async function continueOp() {
  if (!appStore.activeRepoPath) return
  try {
    await gitApi.continueOperation(appStore.activeRepoPath)
    appStore.pushToast('success', '操作已顺利完成')
    appStore.showConflictModal = false
    emit('refresh-all')
  } catch (e) {
    appStore.pushToast('error', '继续失败', extractErrorMessage(e))
  }
}

async function abortOp() {
  if (!appStore.activeRepoPath) return
  try {
    await gitApi.abortOperation(appStore.activeRepoPath)
    appStore.pushToast('info', '已中止操作并还原状态')
    appStore.showConflictModal = false
    emit('refresh-all')
  } catch (e) {
    appStore.pushToast('error', '中止失败', extractErrorMessage(e))
  }
}
</script>

<style scoped>
.hunk-pick-btn {
  padding: 2px 8px;
  border-radius: 4px;
  border: 1px solid var(--gm-border-strong);
  background: var(--gm-surface);
  color: var(--gm-text);
  font-size: 11px;
  cursor: pointer;
}
.hunk-pick-btn:hover {
  border-color: var(--gm-accent);
  color: var(--gm-accent);
}
</style>
