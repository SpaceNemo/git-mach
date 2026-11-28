import type { CommitItem } from '@/types/git'

export interface GraphLink {
  fromLane: number
  toLane: number
  colorIndex: number
}

export interface PassThroughLane {
  lane: number
  colorIndex: number
}

export interface CommitGraphRow {
  sha: string
  lane: number
  colorIndex: number
  isMerge: boolean
  passThroughLanes: PassThroughLane[]
  incomingLinks: GraphLink[]
  outgoingLinks: GraphLink[]
  maxLanes: number
}

export const GRAPH_PALETTE = [
  '#F59E0B',
  '#38BDF8',
  '#10B981',
  '#FB7185',
  '#EAB308',
  '#2DD4BF',
  '#F97316',
  '#60A5FA',
]

/**
 * 为 Commit 历史计算连续无断点的分支轨道图（O(N * L) 线性扫描）
 */
export function computeCommitGraph(commits: CommitItem[]): Map<string, CommitGraphRow> {
  const result = new Map<string, CommitGraphRow>()
  // lanes[i] 存放当前正在往下等待出现的 commit sha（null 表示空槽位）
  let lanes: (string | null)[] = []
  let laneColors: number[] = []
  let nextColor = 0

  for (const commit of commits) {
    const incomingLanes: number[] = []
    let assignedLane = -1

    for (let i = 0; i < lanes.length; i++) {
      if (lanes[i] === commit.sha) {
        incomingLanes.push(i)
        if (assignedLane === -1) {
          assignedLane = i
        }
      }
    }

    if (assignedLane === -1) {
      // 新分支顶点：优先复用空闲轨道
      const emptyIdx = lanes.findIndex((x) => x === null)
      if (emptyIdx !== -1) {
        assignedLane = emptyIdx
      } else {
        assignedLane = lanes.length
        lanes.push(null)
        laneColors.push(nextColor)
      }
      laneColors[assignedLane] = nextColor++
    }

    const nodeColor = laneColors[assignedLane] ?? 0

    // 记录所有从顶部汇入本节点的进线（保留各自的原始轨道颜色）
    const incomingLinks: GraphLink[] = incomingLanes.map((l) => ({
      fromLane: l,
      toLane: assignedLane,
      colorIndex: laneColors[l] ?? nodeColor,
    }))

    // 记录本行未参与提交但活跃的旁路穿透轨道（从行顶直接贯穿至行底）
    const passThroughLanes: PassThroughLane[] = []
    for (let i = 0; i < lanes.length; i++) {
      if (lanes[i] !== null && lanes[i] !== commit.sha) {
        passThroughLanes.push({
          lane: i,
          colorIndex: laneColors[i] ?? 0,
        })
      }
    }

    const nextLanes = [...lanes]
    const nextColors = [...laneColors]

    // 释放已被合并进当前节点的同 SHA 冗余轨道
    for (const l of incomingLanes) {
      if (l !== assignedLane) {
        nextLanes[l] = null
      }
    }

    const outgoingLinks: GraphLink[] = []
    const parents = commit.parents

    if (parents.length === 0) {
      nextLanes[assignedLane] = null
    } else {
      // 第一父提交优先继承当前轨道
      const firstParent = parents[0]
      const existingFirstIdx = nextLanes.findIndex(
        (s, idx) => idx !== assignedLane && s === firstParent,
      )
      if (existingFirstIdx !== -1) {
        nextLanes[assignedLane] = null
        outgoingLinks.push({
          fromLane: assignedLane,
          toLane: existingFirstIdx,
          colorIndex: nodeColor,
        })
      } else {
        nextLanes[assignedLane] = firstParent
        nextColors[assignedLane] = nodeColor
        outgoingLinks.push({
          fromLane: assignedLane,
          toLane: assignedLane,
          colorIndex: nodeColor,
        })
      }

      // 其余父提交（Merge Commit）连向已有或新建轨道
      for (let pIdx = 1; pIdx < parents.length; pIdx++) {
        const pSha = parents[pIdx]
        let targetIdx = nextLanes.findIndex((s) => s === pSha)
        if (targetIdx === -1) {
          const freeIdx = nextLanes.findIndex((s) => s === null)
          if (freeIdx !== -1) {
            targetIdx = freeIdx
          } else {
            targetIdx = nextLanes.length
            nextLanes.push(null)
            nextColors.push(nextColor)
          }
          nextLanes[targetIdx] = pSha
          nextColors[targetIdx] = nextColor++
        }
        outgoingLinks.push({
          fromLane: assignedLane,
          toLane: targetIdx,
          colorIndex: nextColors[targetIdx] ?? nodeColor,
        })
      }
    }

    const maxLanes = Math.max(lanes.length, nextLanes.length, assignedLane + 1, 1)

    // 裁剪尾部空槽
    while (nextLanes.length > 0 && nextLanes[nextLanes.length - 1] === null) {
      nextLanes.pop()
      nextColors.pop()
    }

    result.set(commit.sha, {
      sha: commit.sha,
      lane: assignedLane,
      colorIndex: nodeColor,
      isMerge: parents.length > 1,
      passThroughLanes,
      incomingLinks,
      outgoingLinks,
      maxLanes,
    })

    lanes = nextLanes
    laneColors = nextColors
  }

  return result
}
