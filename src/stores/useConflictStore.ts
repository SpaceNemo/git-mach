import { defineStore } from 'pinia'
import { ref } from 'vue'
import { gitApi, extractErrorMessage } from '@/api/tauri'
import { useAppStore } from './useAppStore'
import type { ConflictFile } from '@/types/git'

export const useConflictStore = defineStore('conflict', () => {
  const conflicts = ref<ConflictFile[]>([])
  const loading = ref(false)
  const activeFilePath = ref<string | null>(null)

  async function loadConflicts(repoPath: string) {
    const app = useAppStore()
    loading.value = true
    try {
      conflicts.value = await gitApi.getConflicts(repoPath)
      if (conflicts.value.length > 0 && !activeFilePath.value) {
        activeFilePath.value = conflicts.value[0].path
      }
    } catch (e) {
      app.pushToast('error', '读取冲突列表失败', extractErrorMessage(e))
    } finally {
      loading.value = false
    }
  }

  async function resolveFile(repoPath: string, filePath: string, content: string) {
    const app = useAppStore()
    try {
      await gitApi.resolveConflictFile(repoPath, filePath, content)
      app.pushToast('success', '已保存并标记为已解决', filePath)
      await loadConflicts(repoPath)
      await app.refreshActiveSummary()
    } catch (e) {
      app.pushToast('error', '保存冲突解决失败', extractErrorMessage(e))
    }
  }

  return {
    conflicts,
    loading,
    activeFilePath,
    loadConflicts,
    resolveFile,
  }
})
