<template>
  <div
    class="fixed inset-0 z-50 flex items-start justify-center pt-[12vh] bg-black/50 backdrop-blur-[2px]"
    @click.self="appStore.showCommandPalette = false"
  >
    <div class="w-[560px] rounded-xl border border-[var(--gm-border-strong)] bg-[var(--gm-elevated)] shadow-[var(--gm-shadow)] overflow-hidden">
      <div class="px-4 py-3 border-b border-[var(--gm-border)] flex items-center gap-2.5">
        <Search :size="15" class="text-[var(--gm-accent)]" />
        <input
          ref="inputRef"
          v-model="query"
          class="flex-1 bg-transparent outline-none text-[13px] text-[var(--gm-text)]"
          placeholder="输入命令、视图名称、主题或分支名..."
          @keydown.esc="appStore.showCommandPalette = false"
          @keydown.enter="runFirst"
        />
      </div>

      <div class="max-h-[340px] overflow-y-auto divide-y divide-[var(--gm-border)]/40 p-1.5">
        <button
          v-for="item in filteredCommands"
          :key="item.id"
          class="w-full px-3 py-2 rounded-md flex items-center justify-between text-left text-[12.5px] hover:bg-[var(--gm-menu-hover)] cursor-pointer"
          @click="execute(item)"
        >
          <span class="text-[var(--gm-text)]">{{ item.label }}</span>
          <span class="text-[11px] font-mono text-[var(--gm-text-muted)]">{{ item.category }}</span>
        </button>
        <div v-if="filteredCommands.length === 0" class="py-8 text-center text-[12px] text-[var(--gm-text-muted)]">
          没有找到匹配的命令
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { Search } from 'lucide-vue-next'
import { gitApi, extractErrorMessage } from '@/api/tauri'
import { useAppStore } from '@/stores/useAppStore'
import { useBranchStore } from '@/stores/useBranchStore'
import { useHistoryStore } from '@/stores/useHistoryStore'
import { THEMES } from '@/themes/themes'

interface CmdItem {
  id: string
  label: string
  category: string
  run: () => void | Promise<void>
}

const emit = defineEmits<{
  (e: 'refresh-all'): void
}>()

const appStore = useAppStore()
const branchStore = useBranchStore()
const historyStore = useHistoryStore()
const query = ref('')
const inputRef = ref<HTMLInputElement | null>(null)

const allCommands = computed<CmdItem[]>(() => {
  const list: CmdItem[] = [
    {
      id: 'view-ws',
      label: '切换到：工作区与提交',
      category: '视图',
      run: () => {
        appStore.activeView = 'workspace'
      },
    },
    {
      id: 'view-hist',
      label: '切换到：提交历史与图谱',
      category: '视图',
      run: () => {
        appStore.activeView = 'history'
      },
    },
    {
      id: 'view-stash',
      label: '切换到：贮藏区 (Stash)',
      category: '视图',
      run: () => {
        appStore.activeView = 'stash'
      },
    },
    {
      id: 'view-sub',
      label: '切换到：子模块与 Git LFS',
      category: '视图',
      run: () => {
        appStore.activeView = 'submodule-lfs'
      },
    },
    {
      id: 'view-reflog',
      label: '切换到：引用日志 (Reflog)',
      category: '视图',
      run: () => {
        appStore.activeView = 'reflog'
      },
    },
    {
      id: 'open-clone',
      label: '克隆远程仓库',
      category: '仓库',
      run: () => {
        appStore.showCloneModal = true
      },
    },
    {
      id: 'open-settings',
      label: '打开设置中心',
      category: '系统',
      run: () => {
        appStore.showSettingsModal = true
      },
    },
  ]

  for (const th of THEMES) {
    list.push({
      id: `theme-${th.id}`,
      label: `切换主题：${th.name}`,
      category: '主题',
      run: () => appStore.setTheme(th.id),
    })
  }

  if (appStore.activeRepoPath) {
    const repoPath = appStore.activeRepoPath
    for (const b of branchStore.localBranches) {
      if (!b.isHead) {
        list.push({
          id: `checkout-${b.name}`,
          label: `检出本地分支：${b.name}`,
          category: '分支',
          run: async () => {
            try {
              await gitApi.checkoutBranch(repoPath, b.name, false)
              appStore.pushToast('success', '已切换分支', b.name)
              branchStore.focusedBranchFullName = b.fullName
              appStore.activeView = 'history'
              emit('refresh-all')
              void historyStore.locateCommit(repoPath, b.targetSha)
            } catch (e) {
              appStore.pushToast('error', '切换分支失败', extractErrorMessage(e))
            }
          },
        })
      }
    }
  }

  return list
})

const filteredCommands = computed(() => {
  const q = query.value.trim().toLowerCase()
  if (!q) return allCommands.value
  return allCommands.value.filter(
    (c) => c.label.toLowerCase().includes(q) || c.category.toLowerCase().includes(q),
  )
})

async function execute(item: CmdItem) {
  appStore.showCommandPalette = false
  await item.run()
}

function runFirst() {
  if (filteredCommands.value.length > 0) {
    void execute(filteredCommands.value[0])
  }
}

onMounted(() => {
  inputRef.value?.focus()
})
</script>
