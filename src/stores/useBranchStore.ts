import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import { gitApi, extractErrorMessage } from '@/api/tauri'
import { useAppStore } from './useAppStore'
import type {
  BranchInfo,
  LfsStatus,
  ReflogEntry,
  RemoteInfo,
  StashItem,
  SubmoduleInfo,
  TagInfo,
} from '@/types/git'

export const useBranchStore = defineStore('branch', () => {
  const branches = ref<BranchInfo[]>([])
  const remotes = ref<RemoteInfo[]>([])
  const tags = ref<TagInfo[]>([])
  const stashes = ref<StashItem[]>([])
  const reflog = ref<ReflogEntry[]>([])
  const submodules = ref<SubmoduleInfo[]>([])
  const lfsStatus = ref<LfsStatus | null>(null)
  const focusedBranchFullName = ref<string | null>(null)

  const localBranches = computed(() => branches.value.filter((b) => !b.isRemote))
  const remoteBranches = computed(() => branches.value.filter((b) => b.isRemote))

  async function refreshSidebarData(repoPath: string) {
    try {
      const [b, r, t, s] = await Promise.all([
        gitApi.listBranches(repoPath),
        gitApi.listRemotes(repoPath),
        gitApi.listTags(repoPath),
        gitApi.listStashes(repoPath),
      ])
      branches.value = b
      remotes.value = r
      tags.value = t
      stashes.value = s
    } catch (e) {
      const app = useAppStore()
      app.pushToast('error', '刷新分支与远端数据失败', extractErrorMessage(e))
    }
  }

  async function refreshReflog(repoPath: string) {
    try {
      reflog.value = await gitApi.getReflog(repoPath, 200)
    } catch (e) {
      useAppStore().pushToast('error', '加载 Reflog 失败', extractErrorMessage(e))
    }
  }

  async function refreshSubmoduleAndLfs(repoPath: string) {
    try {
      const [subs, lfs] = await Promise.all([
        gitApi.listSubmodules(repoPath),
        gitApi.getLfsStatus(repoPath),
      ])
      submodules.value = subs
      lfsStatus.value = lfs
    } catch (e) {
      useAppStore().pushToast('error', '加载子模块与 LFS 状态失败', extractErrorMessage(e))
    }
  }

  return {
    branches,
    localBranches,
    remoteBranches,
    remotes,
    tags,
    stashes,
    reflog,
    submodules,
    lfsStatus,
    focusedBranchFullName,
    refreshSidebarData,
    refreshReflog,
    refreshSubmoduleAndLfs,
  }
})
