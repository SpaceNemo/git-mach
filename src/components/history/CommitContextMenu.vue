<template>
  <Teleport to="body">
  <!-- 7 组 21 项提交记录右键菜单 -->
  <div
    v-if="visible && commit"
    ref="menuRef"
    class="fixed z-50 w-[236px] max-h-[calc(100vh-16px)] overflow-y-auto rounded-lg border border-[var(--gm-border-strong)] bg-[var(--gm-elevated)] py-1.5 px-1 shadow-[var(--gm-shadow)] text-[12.5px] select-none"
    :style="menuStyle"
    @click.stop
  >
    <!-- 第 1 组：创建衍生对象 -->
    <button class="gm-ctx-item" @click="openBranchModal">创建分支</button>
    <button class="gm-ctx-item" @click="openTagModal">创建标签</button>
    <button class="gm-ctx-item" @click="doCreatePatch">创建补丁</button>

    <div class="gm-ctx-sep" />

    <!-- 第 2 组：历史改写与回退 -->
    <button class="gm-ctx-item" @click="doRevert(false)">回滚此提交 (Revert)</button>
    <button class="gm-ctx-item" @click="openResetModal">
      重置 {{ currentBranchLabel }} 到此版本 (Reset)
    </button>
    <button class="gm-ctx-item" @click="doCheckoutCommit">检出提交</button>
    <button class="gm-ctx-item" @click="openRewordModal">修改提交信息</button>
    <button
      class="gm-ctx-item"
      :disabled="!canSquash"
      @click="openSquashModal"
    >
      压缩提交{{ selectedShas.length > 1 ? ` (${selectedShas.length})` : '' }}
    </button>

    <div class="gm-ctx-sep" />

    <!-- 第 3 组：分支集成 -->
    <button class="gm-ctx-item" @click="doCherryPick">
      拣选到当前分支 (Cherry-pick){{ selectedShas.length > 1 ? ` (${selectedShas.length})` : '' }}
    </button>
    <button class="gm-ctx-item" @click="doMergeCommit">合并</button>
    <button class="gm-ctx-item" @click="doRebaseCommit">变基</button>

    <div class="gm-ctx-sep" />

    <!-- 第 4 组：同步与快照恢复 -->
    <button class="gm-ctx-item" @click="openSyncModal">提交同步</button>
    <button class="gm-ctx-item" @click="doArchiveDownload">历史版本回滚/下载</button>
    <button class="gm-ctx-item" @click="doRevert(true)">回滚该版本的变更</button>

    <div class="gm-ctx-sep" />

    <!-- 第 5 组：信息复制与导出 -->
    <button class="gm-ctx-item" @click="doCopySha">复制 SHA</button>
    <button class="gm-ctx-item" @click="doCopyMessage">复制提交信息</button>
    <button class="gm-ctx-item" @click="doExportChanges">导出变更信息</button>
    <button
      class="gm-ctx-item"
      :disabled="!commitWebUrl"
      @click="doOpenInBrowser"
    >
      在浏览器中查看
    </button>

    <div class="gm-ctx-sep" />

    <!-- 第 6 组：版本对比 -->
    <button class="gm-ctx-item" @click="doSelectCompareStart">选为起始版本</button>
    <button
      class="gm-ctx-item"
      :disabled="!canCompareEnd"
      @click="doCompareWithStart"
    >
      选为截止版本并比较
    </button>

    <div class="gm-ctx-sep" />

    <!-- 第 7 组：代码评审 -->
    <button class="gm-ctx-item" @click="doCreateCodeReview">创建代码评审</button>
  </div>

  <!-- 子弹窗 1：创建分支 -->
  <div
    v-if="activeDialog === 'branch'"
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/50 backdrop-blur-[2px]"
    @click.self="activeDialog = null"
  >
    <div class="w-[390px] rounded-xl border border-[var(--gm-border-strong)] bg-[var(--gm-elevated)] p-5 shadow-[var(--gm-shadow)]">
      <h3 class="text-[14px] font-semibold mb-1">从提交 {{ targetCommit?.shortSha }} 创建分支</h3>
      <p class="text-[11.5px] text-[var(--gm-text-muted)] mb-3 truncate">{{ targetCommit?.summary }}</p>
      <div class="space-y-3">
        <div>
          <label class="block text-[11.5px] text-[var(--gm-text-secondary)] mb-1">分支名称</label>
          <input
            v-model="branchForm.name"
            class="gm-input w-full h-8 px-2.5 text-[12.5px]"
            placeholder="例如 feat/from-commit"
            @keydown.enter="submitBranch"
          />
        </div>
        <label class="flex items-center gap-2 text-[12px] cursor-pointer">
          <input v-model="branchForm.checkout" type="checkbox" class="accent-[var(--gm-accent)]" />
          <span>创建后立即切换到该分支</span>
        </label>
      </div>
      <div class="flex justify-end gap-2 mt-4">
        <button class="gm-btn h-8 px-3 text-[12px] border border-[var(--gm-border)]" @click="activeDialog = null">取消</button>
        <button class="gm-btn h-8 px-4 text-[12px] bg-[var(--gm-accent)] text-[var(--gm-accent-text)]" @click="submitBranch">创建</button>
      </div>
    </div>
  </div>

  <!-- 子弹窗 2：创建标签 -->
  <div
    v-if="activeDialog === 'tag'"
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/50 backdrop-blur-[2px]"
    @click.self="activeDialog = null"
  >
    <div class="w-[390px] rounded-xl border border-[var(--gm-border-strong)] bg-[var(--gm-elevated)] p-5 shadow-[var(--gm-shadow)]">
      <h3 class="text-[14px] font-semibold mb-1">在提交 {{ targetCommit?.shortSha }} 上创建标签</h3>
      <p class="text-[11.5px] text-[var(--gm-text-muted)] mb-3 truncate">{{ targetCommit?.summary }}</p>
      <div class="space-y-3">
        <div>
          <label class="block text-[11.5px] text-[var(--gm-text-secondary)] mb-1">标签名称</label>
          <input v-model="tagForm.name" class="gm-input w-full h-8 px-2.5 text-[12.5px]" placeholder="例如 v1.2.0" />
        </div>
        <div>
          <label class="block text-[11.5px] text-[var(--gm-text-secondary)] mb-1">附注信息（可选）</label>
          <input v-model="tagForm.message" class="gm-input w-full h-8 px-2.5 text-[12.5px]" placeholder="版本说明" />
        </div>
      </div>
      <div class="flex justify-end gap-2 mt-4">
        <button class="gm-btn h-8 px-3 text-[12px] border border-[var(--gm-border)]" @click="activeDialog = null">取消</button>
        <button class="gm-btn h-8 px-4 text-[12px] bg-[var(--gm-accent)] text-[var(--gm-accent-text)]" @click="submitTag">创建标签</button>
      </div>
    </div>
  </div>

  <!-- 子弹窗 3：重置当前分支到此版本 -->
  <div
    v-if="activeDialog === 'reset'"
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/50 backdrop-blur-[2px]"
    @click.self="activeDialog = null"
  >
    <div class="w-[430px] rounded-xl border border-[var(--gm-border-strong)] bg-[var(--gm-elevated)] p-5 shadow-[var(--gm-shadow)]">
      <h3 class="text-[14px] font-semibold mb-1">
        重置 {{ currentBranchLabel }} 到 {{ targetCommit?.shortSha }}
      </h3>
      <p class="text-[11.5px] text-[var(--gm-text-muted)] mb-3 truncate">{{ targetCommit?.summary }}</p>
      <div class="space-y-2 text-[12px]">
        <label class="flex items-start gap-2 p-2.5 rounded-lg border border-[var(--gm-border)] cursor-pointer hover:bg-[var(--gm-surface-hover)]">
          <input v-model="resetMode" type="radio" value="soft" class="mt-0.5 accent-[var(--gm-accent)]" />
          <div>
            <div class="font-medium">Soft（软重置）</div>
            <div class="text-[11px] text-[var(--gm-text-muted)]">仅移动分支指针，保留所有改动在暂存区</div>
          </div>
        </label>
        <label class="flex items-start gap-2 p-2.5 rounded-lg border border-[var(--gm-border)] cursor-pointer hover:bg-[var(--gm-surface-hover)]">
          <input v-model="resetMode" type="radio" value="mixed" class="mt-0.5 accent-[var(--gm-accent)]" />
          <div>
            <div class="font-medium">Mixed（混合重置 · 默认）</div>
            <div class="text-[11px] text-[var(--gm-text-muted)]">移动指针并清空暂存区，改动保留在工作区</div>
          </div>
        </label>
        <label class="flex items-start gap-2 p-2.5 rounded-lg border border-[var(--gm-danger)]/40 cursor-pointer hover:bg-[var(--gm-danger-soft)]">
          <input v-model="resetMode" type="radio" value="hard" class="mt-0.5 accent-[var(--gm-danger)]" />
          <div>
            <div class="font-medium text-[var(--gm-danger)]">Hard（硬重置）</div>
            <div class="text-[11px] text-[var(--gm-text-muted)]">彻底丢弃之后的所有未提交工作区与暂存区改动</div>
          </div>
        </label>
      </div>
      <div class="flex justify-end gap-2 mt-4">
        <button class="gm-btn h-8 px-3 text-[12px] border border-[var(--gm-border)]" @click="activeDialog = null">取消</button>
        <button class="gm-btn h-8 px-4 text-[12px] bg-[var(--gm-accent)] text-[var(--gm-accent-text)]" @click="submitReset">确认重置</button>
      </div>
    </div>
  </div>

  <!-- 子弹窗 4：修改提交信息 (Reword) -->
  <div
    v-if="activeDialog === 'reword'"
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/50 backdrop-blur-[2px]"
    @click.self="activeDialog = null"
  >
    <div class="w-[460px] rounded-xl border border-[var(--gm-border-strong)] bg-[var(--gm-elevated)] p-5 shadow-[var(--gm-shadow)]">
      <h3 class="text-[14px] font-semibold mb-2">修改提交信息 ({{ targetCommit?.shortSha }})</h3>
      <textarea
        v-model="rewordText"
        rows="5"
        class="gm-input w-full p-2.5 text-[12.5px]"
        placeholder="输入新的提交消息..."
      />
      <div class="flex justify-end gap-2 mt-4">
        <button class="gm-btn h-8 px-3 text-[12px] border border-[var(--gm-border)]" @click="activeDialog = null">取消</button>
        <button class="gm-btn h-8 px-4 text-[12px] bg-[var(--gm-accent)] text-[var(--gm-accent-text)]" :disabled="busy" @click="submitReword">
          {{ busy ? '正在改写...' : '保存修改' }}
        </button>
      </div>
    </div>
  </div>

  <!-- 子弹窗 5：压缩提交 (Squash) -->
  <div
    v-if="activeDialog === 'squash'"
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/50 backdrop-blur-[2px]"
    @click.self="activeDialog = null"
  >
    <div class="w-[460px] rounded-xl border border-[var(--gm-border-strong)] bg-[var(--gm-elevated)] p-5 shadow-[var(--gm-shadow)]">
      <h3 class="text-[14px] font-semibold mb-1">压缩提交 (Squash)</h3>
      <p class="text-[11.5px] text-[var(--gm-text-muted)] mb-3">
        {{
          squashTargetShas.length > 1
            ? `将选中的 ${squashTargetShas.length} 条提交压缩合并为一条`
            : `将提交 ${targetCommit?.shortSha} 压缩合并到其父提交`
        }}
      </p>
      <textarea
        v-model="squashText"
        rows="4"
        class="gm-input w-full p-2.5 text-[12.5px]"
        placeholder="输入压缩后的最终提交信息..."
      />
      <div class="flex justify-end gap-2 mt-4">
        <button class="gm-btn h-8 px-3 text-[12px] border border-[var(--gm-border)]" @click="activeDialog = null">取消</button>
        <button class="gm-btn h-8 px-4 text-[12px] bg-[var(--gm-accent)] text-[var(--gm-accent-text)]" :disabled="busy" @click="submitSquash">
          {{ busy ? '正在压缩...' : '确认压缩' }}
        </button>
      </div>
    </div>
  </div>

  <!-- 子弹窗 6：提交同步 -->
  <div
    v-if="activeDialog === 'sync'"
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/50 backdrop-blur-[2px]"
    @click.self="activeDialog = null"
  >
    <div class="w-[420px] rounded-xl border border-[var(--gm-border-strong)] bg-[var(--gm-elevated)] p-5 shadow-[var(--gm-shadow)]">
      <h3 class="text-[14px] font-semibold mb-1">提交同步 ({{ targetCommit?.shortSha }})</h3>
      <p class="text-[11.5px] text-[var(--gm-text-muted)] mb-3">将当前提交快速同步至其他本地分支，或直接推送至远端</p>
      <div class="space-y-3">
        <div>
          <label class="block text-[11.5px] text-[var(--gm-text-secondary)] mb-1">同步到目标本地分支</label>
          <select v-model="syncTargetBranch" class="gm-input w-full h-8 px-2.5 text-[12px]">
            <option v-for="b in branchStore.localBranches.filter(x => !x.isHead)" :key="b.fullName" :value="b.name">
              {{ b.name }}
            </option>
          </select>
        </div>
      </div>
      <div class="flex justify-between items-center mt-5">
        <button
          class="gm-btn h-8 px-3 text-[12px] border border-[var(--gm-border-strong)]"
          :disabled="busy"
          @click="pushCurrentBranch"
        >
          推送当前分支到远端
        </button>
        <div class="flex gap-2">
          <button class="gm-btn h-8 px-3 text-[12px] border border-[var(--gm-border)]" @click="activeDialog = null">取消</button>
          <button
            class="gm-btn h-8 px-4 text-[12px] bg-[var(--gm-accent)] text-[var(--gm-accent-text)]"
            :disabled="busy || !syncTargetBranch"
            @click="submitSyncBranch"
          >
            {{ busy ? '同步中...' : '同步到分支' }}
          </button>
        </div>
      </div>
    </div>
  </div>
  </Teleport>
</template>

<script setup lang="ts">
import { computed, nextTick, reactive, ref, watch } from 'vue'
import { save } from '@tauri-apps/plugin-dialog'
import { openUrl } from '@tauri-apps/plugin-opener'
import { gitApi, extractErrorMessage } from '@/api/tauri'
import { useAppStore } from '@/stores/useAppStore'
import { useBranchStore } from '@/stores/useBranchStore'
import { useHistoryStore } from '@/stores/useHistoryStore'
import { buildCodeReviewUrl, buildCommitWebUrl } from '@/utils/remoteUrl'
import type { CommitItem } from '@/types/git'

const props = defineProps<{
  visible: boolean
  x: number
  y: number
  commit: CommitItem | null
  selectedShas: string[]
}>()

const emit = defineEmits<{
  (e: 'close'): void
  (e: 'refresh-all'): void
}>()

const appStore = useAppStore()
const branchStore = useBranchStore()
const historyStore = useHistoryStore()

const menuRef = ref<HTMLElement | null>(null)
const adjustedPos = reactive({ x: 0, y: 0 })
const busy = ref(false)

const targetCommit = ref<CommitItem | null>(null)
const activeDialog = ref<'branch' | 'tag' | 'reset' | 'reword' | 'squash' | 'sync' | null>(null)

const branchForm = reactive({ name: '', checkout: true })
const tagForm = reactive({ name: '', message: '' })
const resetMode = ref<'soft' | 'mixed' | 'hard'>('mixed')
const rewordText = ref('')
const squashText = ref('')
const squashTargetShas = ref<string[]>([])
const syncTargetBranch = ref('')

const currentBranchLabel = computed(() => {
  const b = appStore.activeSummary?.headBranch
  return b && !b.startsWith('HEAD (') ? b : '当前分支'
})

const canSquash = computed(() => {
  if (props.selectedShas.length >= 2) return true
  return (props.commit?.parents.length ?? 0) > 0
})

const primaryRemoteUrl = computed(() => {
  const origin = branchStore.remotes.find((r) => r.name === 'origin') ?? branchStore.remotes[0]
  return origin?.fetchUrl ?? ''
})

const commitWebUrl = computed(() => {
  if (!props.commit || !primaryRemoteUrl.value) return null
  return buildCommitWebUrl(primaryRemoteUrl.value, props.commit.sha)
})

const canCompareEnd = computed(() => {
  if (!historyStore.compareStartSha || !props.commit) return false
  return historyStore.compareStartSha !== props.commit.sha
})

const menuStyle = computed(() => ({
  left: `${adjustedPos.x}px`,
  top: `${adjustedPos.y}px`,
}))

watch(
  () => [props.visible, props.x, props.y],
  async () => {
    if (!props.visible) return
    adjustedPos.x = Math.min(props.x, window.innerWidth - 252)
    adjustedPos.y = props.y
    await nextTick()
    if (menuRef.value) {
      const rect = menuRef.value.getBoundingClientRect()
      if (rect.bottom > window.innerHeight - 10) {
        adjustedPos.y = Math.max(8, window.innerHeight - rect.height - 10)
      }
      if (rect.right > window.innerWidth - 10) {
        adjustedPos.x = Math.max(8, window.innerWidth - rect.width - 10)
      }
    }
  },
)

function closeAndCapture(): CommitItem | null {
  const c = props.commit
  targetCommit.value = c
  emit('close')
  return c
}

// 1. 创建分支
function openBranchModal() {
  if (!closeAndCapture()) return
  branchForm.name = ''
  branchForm.checkout = true
  activeDialog.value = 'branch'
}

async function submitBranch() {
  if (!appStore.activeRepoPath || !targetCommit.value || !branchForm.name.trim()) return
  try {
    await gitApi.createBranch(
      appStore.activeRepoPath,
      branchForm.name.trim(),
      targetCommit.value.sha,
      branchForm.checkout,
    )
    appStore.pushToast('success', '分支创建成功', branchForm.name.trim())
    const targetSha = targetCommit.value.sha
    const didCheckout = branchForm.checkout
    activeDialog.value = null
    emit('refresh-all')
    if (didCheckout && appStore.activeRepoPath) {
      appStore.activeView = 'history'
      void historyStore.locateCommit(appStore.activeRepoPath, targetSha)
    }
  } catch (e) {
    appStore.pushToast('error', '创建分支失败', extractErrorMessage(e))
  }
}

// 2. 创建标签
function openTagModal() {
  if (!closeAndCapture()) return
  tagForm.name = ''
  tagForm.message = ''
  activeDialog.value = 'tag'
}

async function submitTag() {
  if (!appStore.activeRepoPath || !targetCommit.value || !tagForm.name.trim()) return
  try {
    await gitApi.createTag(
      appStore.activeRepoPath,
      tagForm.name.trim(),
      targetCommit.value.sha,
      tagForm.message.trim() || null,
    )
    appStore.pushToast('success', '标签创建成功', tagForm.name.trim())
    activeDialog.value = null
    emit('refresh-all')
  } catch (e) {
    appStore.pushToast('error', '创建标签失败', extractErrorMessage(e))
  }
}

// 3. 创建补丁
async function doCreatePatch() {
  const c = closeAndCapture()
  if (!c || !appStore.activeRepoPath) return
  const out = await save({
    title: '保存补丁文件',
    defaultPath: `${c.shortSha}.patch`,
    filters: [{ name: 'Git 补丁', extensions: ['patch', 'diff'] }],
  })
  if (!out) return
  try {
    await gitApi.createPatch(appStore.activeRepoPath, c.sha, out)
    appStore.pushToast('success', '补丁创建成功', out)
  } catch (e) {
    appStore.pushToast('error', '创建补丁失败', extractErrorMessage(e))
  }
}

// 4 & 14. 回滚此提交 (Revert) / 回滚该版本的变更 (no-commit)
async function doRevert(noCommit: boolean) {
  const c = closeAndCapture()
  if (!c || !appStore.activeRepoPath) return
  const tip = noCommit
    ? `确定将 ${c.shortSha} 的反向变更应用到工作区（暂不自动提交）吗？`
    : `确定生成反向提交来回滚 ${c.shortSha}（${c.summary}）吗？`
  if (!window.confirm(tip)) return
  try {
    await gitApi.revertCommit(appStore.activeRepoPath, c.sha, noCommit)
    appStore.pushToast('success', noCommit ? '已回滚该版本变更到工作区' : '已生成回滚提交 (Revert)')
    emit('refresh-all')
  } catch (e) {
    appStore.pushToast('warning', '回滚操作暂停或发生冲突', extractErrorMessage(e))
    emit('refresh-all')
  }
}

// 5. 重置当前分支到此版本 (Reset)
function openResetModal() {
  if (!closeAndCapture()) return
  resetMode.value = 'mixed'
  activeDialog.value = 'reset'
}

async function submitReset() {
  if (!appStore.activeRepoPath || !targetCommit.value) return
  try {
    await gitApi.resetToCommit(appStore.activeRepoPath, targetCommit.value.sha, resetMode.value)
    appStore.pushToast('success', `已执行 ${resetMode.value} 重置`)
    activeDialog.value = null
    emit('refresh-all')
  } catch (e) {
    appStore.pushToast('error', '重置失败', extractErrorMessage(e))
  }
}

// 6. 检出提交
async function doCheckoutCommit() {
  const c = closeAndCapture()
  if (!c || !appStore.activeRepoPath) return
  if (!window.confirm(`检出提交 ${c.shortSha} 将进入分离头指针 (Detached HEAD) 状态，确定继续？`)) {
    return
  }
  try {
    await gitApi.checkoutCommit(appStore.activeRepoPath, c.sha)
    appStore.pushToast('success', '已检出到指定提交', c.shortSha)
    emit('refresh-all')
  } catch (e) {
    appStore.pushToast('error', '检出提交失败', extractErrorMessage(e))
  }
}

// 7. 修改提交信息
async function openRewordModal() {
  const c = closeAndCapture()
  if (!c || !appStore.activeRepoPath) return
  rewordText.value = c.summary
  try {
    const detail = await gitApi.getCommitDetail(appStore.activeRepoPath, c.sha)
    rewordText.value = detail.message.trim()
  } catch {
    // 保留摘要兜底
  }
  activeDialog.value = 'reword'
}

async function submitReword() {
  if (!appStore.activeRepoPath || !targetCommit.value || !rewordText.value.trim()) return
  busy.value = true
  try {
    await gitApi.rewordCommit(appStore.activeRepoPath, targetCommit.value.sha, rewordText.value)
    appStore.pushToast('success', '提交信息修改成功')
    activeDialog.value = null
    emit('refresh-all')
  } catch (e) {
    appStore.pushToast('error', '修改提交信息失败', extractErrorMessage(e))
  } finally {
    busy.value = false
  }
}

// 8. 压缩提交
function openSquashModal() {
  const c = closeAndCapture()
  if (!c) return
  squashTargetShas.value = props.selectedShas.length >= 2 ? [...props.selectedShas] : [c.sha]
  squashText.value = c.summary
  activeDialog.value = 'squash'
}

async function submitSquash() {
  if (!appStore.activeRepoPath || !squashText.value.trim()) return
  busy.value = true
  try {
    await gitApi.squashCommits(
      appStore.activeRepoPath,
      squashTargetShas.value,
      squashText.value,
    )
    appStore.pushToast('success', '提交压缩成功')
    activeDialog.value = null
    emit('refresh-all')
  } catch (e) {
    appStore.pushToast('error', '压缩提交失败', extractErrorMessage(e))
  } finally {
    busy.value = false
  }
}

// 9. 拣选到当前分支 (Cherry-pick)
function doCherryPick() {
  const c = closeAndCapture()
  if (!c) return
  if (!props.selectedShas.includes(c.sha)) {
    historyStore.selectedShas = [c.sha]
  }
  appStore.showBatchCherryPickModal = true
}

// 10. 合并
async function doMergeCommit() {
  const c = closeAndCapture()
  if (!c || !appStore.activeRepoPath) return
  if (!window.confirm(`确定将提交 ${c.shortSha}（${c.summary}）合并到当前分支吗？`)) return
  try {
    await gitApi.mergeBranch(appStore.activeRepoPath, c.sha, 'normal')
    appStore.pushToast('success', '合并完成', c.shortSha)
    emit('refresh-all')
  } catch (e) {
    appStore.pushToast('warning', '合并存在冲突或提示', extractErrorMessage(e))
    emit('refresh-all')
  }
}

// 11. 变基
async function doRebaseCommit() {
  const c = closeAndCapture()
  if (!c || !appStore.activeRepoPath) return
  if (!window.confirm(`确定将当前分支变基 (Rebase) 到 ${c.shortSha} 之上吗？`)) return
  try {
    await gitApi.rebaseBranch(appStore.activeRepoPath, c.sha)
    appStore.pushToast('success', '变基完成', c.shortSha)
    emit('refresh-all')
  } catch (e) {
    appStore.pushToast('warning', '变基暂停或存在冲突', extractErrorMessage(e))
    emit('refresh-all')
  }
}

// 12. 提交同步
function openSyncModal() {
  if (!closeAndCapture()) return
  const firstOther = branchStore.localBranches.find((b) => !b.isHead)
  syncTargetBranch.value = firstOther?.name ?? ''
  activeDialog.value = 'sync'
}

async function submitSyncBranch() {
  if (!appStore.activeRepoPath || !targetCommit.value || !syncTargetBranch.value) return
  busy.value = true
  try {
    const msg = await gitApi.syncCommitToBranch(
      appStore.activeRepoPath,
      targetCommit.value.sha,
      syncTargetBranch.value,
    )
    appStore.pushToast('success', '同步成功', msg)
    activeDialog.value = null
    emit('refresh-all')
  } catch (e) {
    appStore.pushToast('warning', '同步提示', extractErrorMessage(e))
    activeDialog.value = null
    emit('refresh-all')
  } finally {
    busy.value = false
  }
}

async function pushCurrentBranch() {
  if (!appStore.activeRepoPath || !appStore.activeSummary) return
  busy.value = true
  try {
    await gitApi.pushRemote(
      appStore.activeRepoPath,
      'origin',
      appStore.activeSummary.headBranch,
      false,
      false,
      false,
    )
    appStore.pushToast('success', '已推送当前分支到远端')
    activeDialog.value = null
    emit('refresh-all')
  } catch (e) {
    appStore.pushToast('error', '推送失败', extractErrorMessage(e))
  } finally {
    busy.value = false
  }
}

// 13. 历史版本回滚/下载 (zip)
async function doArchiveDownload() {
  const c = closeAndCapture()
  if (!c || !appStore.activeRepoPath) return
  const out = await save({
    title: '导出历史版本代码快照',
    defaultPath: `${appStore.activeSummary?.name || 'repo'}-${c.shortSha}.zip`,
    filters: [{ name: 'ZIP 压缩包', extensions: ['zip'] }],
  })
  if (!out) return
  try {
    await gitApi.archiveCommit(appStore.activeRepoPath, c.sha, out)
    appStore.pushToast('success', '历史版本已打包导出', out)
  } catch (e) {
    appStore.pushToast('error', '导出历史版本失败', extractErrorMessage(e))
  }
}

// 15. 复制 SHA
async function doCopySha() {
  const c = closeAndCapture()
  if (!c) return
  await navigator.clipboard.writeText(c.sha)
  appStore.pushToast('success', '已复制完整 SHA', c.shortSha)
}

// 16. 复制提交信息
async function doCopyMessage() {
  const c = closeAndCapture()
  if (!c || !appStore.activeRepoPath) return
  let msg = c.summary
  try {
    const detail = await gitApi.getCommitDetail(appStore.activeRepoPath, c.sha)
    msg = detail.message.trim()
  } catch {
    // 兜底用 summary
  }
  await navigator.clipboard.writeText(msg)
  appStore.pushToast('success', '已复制提交信息')
}

// 17. 导出变更信息
async function doExportChanges() {
  const c = closeAndCapture()
  if (!c || !appStore.activeRepoPath) return
  const out = await save({
    title: '导出变更信息',
    defaultPath: `${c.shortSha}-changes.txt`,
    filters: [{ name: '文本或补丁', extensions: ['txt', 'patch'] }],
  })
  if (!out) return
  try {
    await gitApi.exportCommitChanges(appStore.activeRepoPath, c.sha, out)
    appStore.pushToast('success', '已导出变更信息', out)
  } catch (e) {
    appStore.pushToast('error', '导出失败', extractErrorMessage(e))
  }
}

// 18. 在浏览器中查看
async function doOpenInBrowser() {
  const url = commitWebUrl.value
  closeAndCapture()
  if (!url) return
  try {
    await openUrl(url)
  } catch (e) {
    appStore.pushToast('error', '打开浏览器失败', extractErrorMessage(e))
  }
}

// 19. 选为起始版本
function doSelectCompareStart() {
  const c = closeAndCapture()
  if (!c) return
  historyStore.compareStartSha = c.sha
  appStore.pushToast('info', '已设为对比起始版本', `${c.shortSha} - ${c.summary}`)
}

// 20. 选为截止版本并比较
function doCompareWithStart() {
  const c = closeAndCapture()
  if (!c || !historyStore.compareStartSha) return
  appStore.openCompareWith(historyStore.compareStartSha, c.sha)
}

// 21. 创建代码评审
async function doCreateCodeReview() {
  const c = closeAndCapture()
  if (!c || !appStore.activeRepoPath) return
  const branchName =
    c.refs.find((r) => r.kind === 'branch')?.name || currentBranchLabel.value
  const url = primaryRemoteUrl.value
    ? buildCodeReviewUrl(primaryRemoteUrl.value, branchName)
    : null

  if (url) {
    try {
      await openUrl(url)
      return
    } catch {
      // 失败则走剪贴板摘要
    }
  }

  let filesSummary = ''
  try {
    const detail = await gitApi.getCommitDetail(appStore.activeRepoPath, c.sha)
    filesSummary = detail.files.map((f) => `- ${f.path} (+${f.additions}/-${f.deletions})`).join('\n')
  } catch {
    // ignore
  }
  const md = `## 代码评审请求\n- **提交**：\`${c.sha}\`\n- **作者**：${c.authorName}\n- **摘要**：${c.summary}\n\n### 变更文件\n${filesSummary || '（无）'}`
  await navigator.clipboard.writeText(md)
  appStore.pushToast('success', '已生成代码评审摘要并复制到剪贴板')
}
</script>

<style scoped>
.gm-ctx-item {
  width: 100%;
  display: block;
  text-align: left;
  padding: 6px 10px;
  border-radius: 5px;
  color: var(--gm-text);
  transition: background-color 0.1s ease, color 0.1s ease;
  cursor: pointer;
}
.gm-ctx-item:hover:not(:disabled) {
  background: var(--gm-menu-hover);
  color: var(--gm-accent);
}
.gm-ctx-item:disabled {
  color: var(--gm-text-muted);
  opacity: 0.45;
  cursor: not-allowed;
}
.gm-ctx-sep {
  height: 1px;
  background: var(--gm-border);
  margin: 4px 6px;
}
</style>
