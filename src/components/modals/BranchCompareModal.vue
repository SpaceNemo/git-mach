<template>
  <div
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/55 backdrop-blur-[2px]"
    @click.self="closeModal"
  >
    <div class="w-[820px] max-w-[94vw] h-[78vh] flex flex-col rounded-xl border border-[var(--gm-border-strong)] bg-[var(--gm-elevated)] shadow-[var(--gm-shadow)] overflow-hidden">
      <div class="px-5 py-3.5 border-b border-[var(--gm-border)] flex items-center justify-between shrink-0">
        <div class="flex items-center gap-2.5">
          <GitCompare :size="17" class="text-[var(--gm-accent)]" />
          <h2 class="text-[15px] font-semibold text-[var(--gm-text)]">版本与分支差异对比</h2>
        </div>
        <button class="text-[var(--gm-text-muted)] hover:text-[var(--gm-text)]" @click="closeModal">
          <X :size="16" />
        </button>
      </div>

      <div class="px-5 py-3 border-b border-[var(--gm-border)] bg-[var(--gm-surface)] flex items-center gap-3 shrink-0">
        <div class="flex-1">
          <input
            v-model="baseRef"
            list="compare-ref-options"
            class="gm-input w-full h-8 px-2.5 text-[12px] font-mono"
            placeholder="起始版本（分支名 / Tag / SHA）"
          />
        </div>
        <ArrowRight :size="15" class="text-[var(--gm-text-muted)] shrink-0" />
        <div class="flex-1">
          <input
            v-model="headRef"
            list="compare-ref-options"
            class="gm-input w-full h-8 px-2.5 text-[12px] font-mono"
            placeholder="截止版本（分支名 / Tag / SHA）"
          />
        </div>
        <datalist id="compare-ref-options">
          <option v-for="b in branchStore.branches" :key="`opt-${b.fullName}`" :value="b.name" />
        </datalist>
        <button class="gm-btn h-8 px-4 text-[12px] bg-[var(--gm-accent)] text-[var(--gm-accent-text)]" @click="compare">
          开始对比
        </button>
      </div>

      <div class="flex-1 min-h-0 grid grid-cols-2 divide-x divide-[var(--gm-border)] overflow-hidden">
        <div class="flex flex-col overflow-hidden">
          <div class="px-3 py-2 bg-[var(--gm-sidebar)] border-b border-[var(--gm-border)] text-[11.5px] font-semibold">
            独有提交 ({{ comparison?.commits.length ?? 0 }})
          </div>
          <div class="flex-1 overflow-y-auto divide-y divide-[var(--gm-border)]/40">
            <div v-if="!comparison || comparison.commits.length === 0" class="py-10 text-center text-[12px] text-[var(--gm-text-muted)]">
              两个版本间无独有提交
            </div>
            <div v-for="c in comparison?.commits ?? []" :key="c.sha" class="px-3 py-2 text-[12px] select-text">
              <div class="flex items-center justify-between gap-2">
                <span class="font-medium truncate">{{ c.summary }}</span>
                <span class="font-mono text-[11px] text-[var(--gm-accent)] shrink-0">{{ c.shortSha }}</span>
              </div>
              <div class="text-[11px] text-[var(--gm-text-muted)] mt-0.5">
                {{ c.authorName }} · {{ formatRelativeTime(c.timestamp) }}
              </div>
            </div>
          </div>
        </div>

        <div class="flex flex-col overflow-hidden">
          <div class="px-3 py-2 bg-[var(--gm-sidebar)] border-b border-[var(--gm-border)] text-[11.5px] font-semibold">
            差异文件 ({{ comparison?.files.length ?? 0 }})
          </div>
          <div class="flex-1 overflow-y-auto divide-y divide-[var(--gm-border)]/40">
            <div v-if="!comparison || comparison.files.length === 0" class="py-10 text-center text-[12px] text-[var(--gm-text-muted)]">
              两个版本文件内容完全一致
            </div>
            <div v-for="f in comparison?.files ?? []" :key="f.path" class="px-3 py-1.5 flex items-center justify-between text-[12px] select-text">
              <span class="truncate">{{ f.path }}</span>
              <span class="font-mono text-[11px] shrink-0">
                <span class="text-[var(--gm-success)]">+{{ f.additions }}</span>
                <span class="text-[var(--gm-danger)] ml-1">-{{ f.deletions }}</span>
              </span>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { ArrowRight, GitCompare, X } from 'lucide-vue-next'
import { gitApi, extractErrorMessage } from '@/api/tauri'
import { useAppStore } from '@/stores/useAppStore'
import { useBranchStore } from '@/stores/useBranchStore'
import { formatRelativeTime } from '@/utils/format'
import type { BranchComparison } from '@/types/git'

const appStore = useAppStore()
const branchStore = useBranchStore()

const baseRef = ref('')
const headRef = ref('')
const comparison = ref<BranchComparison | null>(null)

function closeModal() {
  appStore.compareRefs = null
  appStore.showBranchCompareModal = false
}

async function compare() {
  if (!appStore.activeRepoPath || !baseRef.value.trim() || !headRef.value.trim()) return
  try {
    comparison.value = await gitApi.compareBranches(
      appStore.activeRepoPath,
      baseRef.value.trim(),
      headRef.value.trim(),
    )
  } catch (e) {
    appStore.pushToast('error', '对比差异失败', extractErrorMessage(e))
  }
}

onMounted(() => {
  if (appStore.compareRefs) {
    baseRef.value = appStore.compareRefs.base
    headRef.value = appStore.compareRefs.head
    void compare()
  } else if (branchStore.branches.length > 0) {
    baseRef.value = branchStore.branches[0].name
    headRef.value = (branchStore.branches[1] ?? branchStore.branches[0]).name
    void compare()
  }
})
</script>
