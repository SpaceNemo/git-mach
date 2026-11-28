<template>
  <svg
    :width="widthPx"
    :height="rowHeight"
    class="shrink-0 overflow-visible select-none block"
    style="clip-path: inset(-2px 0 -2px 0)"
  >
    <g v-if="row">
      <!-- 1. 旁路活跃轨道：从顶部贯穿到底部，严丝合缝 -->
      <line
        v-for="pt in row.passThroughLanes"
        :key="`pt-${pt.lane}`"
        :x1="cx(pt.lane)"
        :y1="-0.5"
        :x2="cx(pt.lane)"
        :y2="rowHeight + 0.5"
        :stroke="laneColor(pt.colorIndex)"
        :stroke-width="laneStyle.strokeWidth"
        stroke-linecap="butt"
      />

      <!-- 2. 顶部汇入当前节点的线段（同列竖线或跨列平滑合并曲线） -->
      <path
        v-for="(inc, idx) in row.incomingLinks"
        :key="`in-${idx}`"
        :d="incomingPath(inc.fromLane, inc.toLane)"
        fill="none"
        :stroke="laneColor(inc.colorIndex)"
        :stroke-width="laneStyle.strokeWidth"
        stroke-linecap="butt"
      />

      <!-- 3. 当前节点通往底部父提交的线段（同列竖线或跨列分叉曲线） -->
      <path
        v-for="(out, idx) in row.outgoingLinks"
        :key="`out-${idx}`"
        :d="outgoingPath(out.fromLane, out.toLane)"
        fill="none"
        :stroke="laneColor(out.colorIndex)"
        :stroke-width="laneStyle.strokeWidth"
        stroke-linecap="butt"
      />

      <!-- 4. 提交节点圆点 -->
      <circle
        :cx="cx(row.lane)"
        :cy="cy"
        :r="isSelected ? laneStyle.selectedRadius : laneStyle.nodeRadius"
        :fill="isSelected ? 'var(--gm-accent)' : 'var(--gm-bg)'"
        :stroke="laneColor(row.colorIndex)"
        :stroke-width="laneStyle.nodeStrokeWidth"
      />
      <circle
        v-if="row.isMerge"
        :cx="cx(row.lane)"
        :cy="cy"
        :r="laneStyle.mergeInnerRadius"
        :fill="laneColor(row.colorIndex)"
      />
    </g>
  </svg>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { GRAPH_PALETTE, type CommitGraphRow } from '@/utils/graphLayout'

const props = withDefaults(
  defineProps<{
    row?: CommitGraphRow
    maxLanes: number
    rowHeight?: number
    isSelected?: boolean
  }>(),
  {
    rowHeight: 34,
    isSelected: false,
  },
)

const effectiveLanes = computed(() => Math.max(props.maxLanes, props.row?.maxLanes ?? 1))

const laneStyle = computed(() => {
  const lanes = effectiveLanes.value
  if (lanes <= 8) {
    return { laneWidth: 15, strokeWidth: 2, nodeRadius: 4.2, selectedRadius: 5.2, nodeStrokeWidth: 2.4, mergeInnerRadius: 1.8 }
  }
  if (lanes <= 14) {
    return { laneWidth: 12, strokeWidth: 1.8, nodeRadius: 3.8, selectedRadius: 4.6, nodeStrokeWidth: 2.2, mergeInnerRadius: 1.6 }
  }
  if (lanes <= 22) {
    return { laneWidth: 10, strokeWidth: 1.6, nodeRadius: 3.4, selectedRadius: 4.2, nodeStrokeWidth: 2.0, mergeInnerRadius: 1.4 }
  }
  return { laneWidth: 8, strokeWidth: 1.5, nodeRadius: 3.0, selectedRadius: 3.8, nodeStrokeWidth: 1.8, mergeInnerRadius: 1.2 }
})

const leftPad = 10
const rightPad = 12
const cy = computed(() => props.rowHeight / 2)
const widthPx = computed(() => {
  const rawWidth = leftPad + Math.max(0, effectiveLanes.value - 1) * laneStyle.value.laneWidth + rightPad
  return Math.min(340, Math.max(32, rawWidth))
})

function cx(lane: number) {
  return leftPad + lane * laneStyle.value.laneWidth
}

function laneColor(idx: number) {
  return GRAPH_PALETTE[Math.abs(idx) % GRAPH_PALETTE.length]
}

function incomingPath(fromLane: number, toLane: number) {
  const x1 = cx(fromLane)
  const x2 = cx(toLane)
  const y1 = -0.5
  const y2 = cy.value
  if (fromLane === toLane) {
    return `M ${x1} ${y1} L ${x2} ${y2}`
  }
  const midY = (y1 + y2) / 2
  return `M ${x1} ${y1} C ${x1} ${midY}, ${x2} ${midY}, ${x2} ${y2}`
}

function outgoingPath(fromLane: number, toLane: number) {
  const x1 = cx(fromLane)
  const x2 = cx(toLane)
  const y1 = cy.value
  const y2 = props.rowHeight + 0.5
  if (fromLane === toLane) {
    return `M ${x1} ${y1} L ${x2} ${y2}`
  }
  const midY = (y1 + y2) / 2
  return `M ${x1} ${y1} C ${x1} ${midY}, ${x2} ${midY}, ${x2} ${y2}`
}
</script>
