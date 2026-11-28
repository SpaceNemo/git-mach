<template>
  <div class="shrink-0 border-t border-[var(--gm-border)] bg-[var(--gm-surface)] p-3 space-y-2.5">
    <!-- 顶部选项行：提交规范前缀 + 模板选择 -->
    <div class="flex flex-wrap items-center justify-between gap-1.5">
      <div class="flex items-center gap-1 flex-wrap">
        <button
          v-for="prefix in prefixes"
          :key="prefix"
          class="px-1.5 py-0.5 rounded text-[10.5px] font-mono border border-[var(--gm-border)] bg-[var(--gm-bg)] text-[var(--gm-text-secondary)] hover:border-[var(--gm-accent)] hover:text-[var(--gm-accent)] cursor-pointer transition-colors"
          @click="applyPrefix(prefix)"
        >
          {{ prefix }}
        </button>
      </div>

      <select
        v-if="appStore.settings.commitTemplates.length > 0"
        class="gm-input h-6 px-1.5 text-[11px]"
        @change="applyTemplate($event)"
      >
        <option value="">套用提交模板...</option>
        <option
          v-for="tpl in appStore.settings.commitTemplates"
          :key="tpl.id"
          :value="tpl.id"
        >
          {{ tpl.name }}
        </option>
      </select>
    </div>

    <!-- 分组提交提示（Changelist 乐观提交） -->
    <div
      v-if="activeGroup"
      class="flex items-center justify-between px-2.5 py-1 rounded bg-[var(--gm-accent-soft)] text-[11.5px] text-[var(--gm-accent)]"
    >
      <span>仅提交变更集「{{ activeGroup.name }}」({{ activeGroup.files.length }} 个文件)</span>
      <button class="underline cursor-pointer" @click="workspaceStore.activeCommitGroupId = null">
        切换为全部暂存区
      </button>
    </div>

    <!-- 单一提交信息输入框 -->
    <textarea
      v-model="message"
      rows="4"
      class="gm-input w-full px-2.5 py-2 text-[12.5px] leading-relaxed resize-y min-h-[84px] max-h-[200px]"
      placeholder="输入提交信息（首行为摘要，空一行后可填写详细说明，Ctrl+Enter 提交）"
      @keydown.ctrl.enter="submit"
    />

    <!-- 提交进度条（仅提交进行中展示） -->
    <div v-if="committing" class="space-y-1">
      <div class="flex items-center justify-between text-[11px] text-[var(--gm-text-secondary)]">
        <span>{{ commitStageText }}</span>
      </div>
      <div class="h-1.5 w-full rounded-full bg-[var(--gm-bg)] overflow-hidden">
        <div class="h-full w-full gm-mach-shimmer" />
      </div>
    </div>

    <!-- 底部开关与提交按钮 -->
    <div class="space-y-2.5 pt-0.5">
      <div class="grid grid-cols-2 gap-x-3 gap-y-1.5 text-[11.5px] text-[var(--gm-text-secondary)]">
        <label class="flex items-center gap-1.5 cursor-pointer whitespace-nowrap">
          <input v-model="amend" type="checkbox" class="accent-[var(--gm-accent)] shrink-0" />
          <span>修改上次 (Amend)</span>
        </label>
        <label class="flex items-center gap-1.5 cursor-pointer whitespace-nowrap">
          <input v-model="sign" type="checkbox" class="accent-[var(--gm-accent)] shrink-0" />
          <span>GPG 签名</span>
        </label>
        <label
          class="flex items-center gap-1.5 cursor-pointer whitespace-nowrap"
          title="跳过 pre-commit / commit-msg 提交钩子 (--no-verify)"
        >
          <input v-model="noVerify" type="checkbox" class="accent-[var(--gm-accent)] shrink-0" />
          <span>绕过提交钩子</span>
        </label>
        <label class="flex items-center gap-1.5 cursor-pointer whitespace-nowrap">
          <input v-model="pushAfter" type="checkbox" class="accent-[var(--gm-accent)] shrink-0" />
          <span>提交后推送</span>
        </label>
      </div>

      <div class="flex items-center justify-end">
        <button
          class="gm-btn h-8 px-4 text-[12px] bg-[var(--gm-accent)] text-[var(--gm-accent-text)] hover:bg-[var(--gm-accent-hover)]"
          :disabled="!canCommit || committing"
          @click="submit"
        >
          <Check :size="14" />
          <span>
            {{
              committing
                ? '正在提交...'
                : activeGroup
                  ? `提交变更集 (${activeGroup.files.length})`
                  : `提交 (${workspaceStore.status.staged.length})`
            }}
          </span>
        </button>
      </div>
    </div>

    <!-- Git 提交报错居中弹窗（允许复制，必须由用户手动关闭） -->
    <Teleport to="body">
      <div
        v-if="errorDialog.visible"
        class="fixed inset-0 z-50 flex items-center justify-center bg-black/60 backdrop-blur-[2px]"
      >
        <div class="w-[620px] max-w-[92vw] max-h-[80vh] flex flex-col rounded-xl border border-[var(--gm-danger)]/50 bg-[var(--gm-elevated)] shadow-[var(--gm-shadow)] overflow-hidden">
          <div class="px-5 py-3.5 border-b border-[var(--gm-border)] flex items-center justify-between shrink-0 bg-[var(--gm-danger-soft)]">
            <div class="flex items-center gap-2 text-[var(--gm-danger)] font-semibold text-[14px]">
              <AlertCircle :size="17" />
              <span>{{ errorDialog.title }}</span>
            </div>
            <button
              class="text-[var(--gm-text-secondary)] hover:text-[var(--gm-text)] cursor-pointer p-1"
              title="关闭"
              @click="errorDialog.visible = false"
            >
              <X :size="16" />
            </button>
          </div>

          <div class="p-4 flex-1 min-h-0 overflow-y-auto space-y-2">
            <div class="text-[12px] text-[var(--gm-text-secondary)]">
              以下是 Git 返回的完整错误详情，可选中或一键复制用于排查问题：
            </div>
            <pre class="p-3 rounded-lg border border-[var(--gm-border)] bg-[var(--gm-bg)] font-mono text-[12px] leading-relaxed text-[var(--gm-text)] whitespace-pre-wrap break-words select-text cursor-text max-h-[46vh] overflow-y-auto">{{ errorDialog.detail }}</pre>
          </div>

          <div class="px-5 py-3 border-t border-[var(--gm-border)] bg-[var(--gm-surface)] flex items-center justify-end gap-2 shrink-0">
            <button
              class="gm-btn h-8 px-3.5 text-[12px] border border-[var(--gm-border-strong)] bg-[var(--gm-bg)] text-[var(--gm-text)] hover:border-[var(--gm-accent)]"
              @click="copyErrorDetail"
            >
              <Copy :size="13" />
              <span>复制错误信息</span>
            </button>
            <button
              class="gm-btn h-8 px-4 text-[12px] bg-[var(--gm-accent)] text-[var(--gm-accent-text)]"
              @click="errorDialog.visible = false"
            >
              关闭
            </button>
          </div>
        </div>
      </div>
    </Teleport>
  </div>
</template>

<script setup lang="ts">
import { computed, reactive, ref } from 'vue'
import { AlertCircle, Check, Copy, X } from 'lucide-vue-next'
import { gitApi, extractErrorMessage } from '@/api/tauri'
import { useAppStore } from '@/stores/useAppStore'
import { useWorkspaceStore } from '@/stores/useWorkspaceStore'

const emit = defineEmits<{
  (e: 'committed'): void
}>()

const appStore = useAppStore()
const workspaceStore = useWorkspaceStore()

const prefixes = ['feat:', 'fix:', 'perf:', 'refactor:', 'docs:', 'chore:']
const message = ref('')
const amend = ref(false)
const sign = ref(false)
const noVerify = ref(false)
const pushAfter = ref(false)
const committing = ref(false)
const commitStageText = ref('正在执行 Git 提交...')

const errorDialog = reactive({
  visible: false,
  title: 'Git 提交失败',
  detail: '',
})

const activeGroup = computed(() => {
  if (!workspaceStore.activeCommitGroupId) return null
  return (
    workspaceStore.changelists.find(
      (g) => g.id === workspaceStore.activeCommitGroupId && g.files.length > 0,
    ) ?? null
  )
})

const canCommit = computed(() => {
  if (!message.value.trim()) return false
  if (amend.value) return true
  if (activeGroup.value) return activeGroup.value.files.length > 0
  return workspaceStore.status.staged.length > 0
})

function applyPrefix(p: string) {
  const lines = message.value.split(/\r?\n/)
  const first = (lines[0] ?? '').trimStart().replace(
    /^(feat|fix|perf|refactor|docs|chore)(\([^)]*\))?:\s*/i,
    '',
  )
  lines[0] = `${p} ${first}`
  message.value = lines.join('\n')
}

function applyTemplate(ev: Event) {
  const select = ev.target as HTMLSelectElement
  const tpl = appStore.settings.commitTemplates.find((t) => t.id === select.value)
  if (!tpl) return
  message.value = tpl.content
  select.value = ''
}

async function copyErrorDetail() {
  try {
    await navigator.clipboard.writeText(errorDialog.detail)
    appStore.pushToast('success', '已复制错误信息')
  } catch (e) {
    appStore.pushToast('error', '复制失败', extractErrorMessage(e))
  }
}

async function submit() {
  if (!appStore.activeRepoPath || !canCommit.value || committing.value) return
  committing.value = true
  commitStageText.value = '正在执行 Git 提交与钩子校验...'
  const fullMessage = message.value.trim()

  try {
    const subset = activeGroup.value ? [...activeGroup.value.files] : null
    await gitApi.createCommit(
      appStore.activeRepoPath,
      fullMessage,
      amend.value,
      sign.value,
      noVerify.value,
      subset,
    )
    message.value = ''
    amend.value = false
    noVerify.value = false
    workspaceStore.activeCommitGroupId = null
    appStore.pushToast('success', '提交成功')

    if (pushAfter.value && appStore.activeSummary && !appStore.activeSummary.isDetached) {
      commitStageText.value = '提交完成，正在推送到远程仓库...'
      await gitApi.pushRemote(
        appStore.activeRepoPath,
        'origin',
        appStore.activeSummary.headBranch,
        false,
        false,
        false,
      )
      appStore.pushToast('success', '已自动推送到远端')
    }
    emit('committed')
  } catch (e) {
    errorDialog.title = 'Git 提交 / 推送失败'
    errorDialog.detail = extractErrorMessage(e)
    errorDialog.visible = true
  } finally {
    committing.value = false
  }
}
</script>
