<template>
  <div
    ref="containerRef"
    class="flex w-full h-full overflow-hidden"
    :class="direction === 'horizontal' ? 'flex-row' : 'flex-col'"
  >
    <div
      class="overflow-hidden shrink-0"
      :style="
        direction === 'horizontal'
          ? { width: `${firstSize}px` }
          : { height: `${firstSize}px` }
      "
    >
      <slot name="first" />
    </div>

    <div
      class="shrink-0 relative group select-none transition-colors"
      :class="
        direction === 'horizontal'
          ? 'w-[4px] cursor-col-resize border-l border-[var(--gm-border)] hover:bg-[var(--gm-accent)]'
          : 'h-[4px] cursor-row-resize border-t border-[var(--gm-border)] hover:bg-[var(--gm-accent)]'
      "
      @mousedown.prevent="startDrag"
    />

    <div class="flex-1 min-w-0 min-h-0 overflow-hidden">
      <slot name="second" />
    </div>
    <slot />
  </div>
</template>

<script setup lang="ts">
import { ref, onBeforeUnmount } from 'vue'

const props = withDefaults(
  defineProps<{
    direction?: 'horizontal' | 'vertical'
    initialSize?: number
    minSize?: number
    maxSize?: number
  }>(),
  {
    direction: 'horizontal',
    initialSize: 280,
    minSize: 160,
    maxSize: 720,
  },
)

const containerRef = ref<HTMLElement | null>(null)
const firstSize = ref(props.initialSize)
let dragging = false

function onMouseMove(e: MouseEvent) {
  if (!dragging || !containerRef.value) return
  const rect = containerRef.value.getBoundingClientRect()
  const raw =
    props.direction === 'horizontal'
      ? e.clientX - rect.left
      : e.clientY - rect.top
  const dynamicMax =
    props.direction === 'horizontal'
      ? Math.min(props.maxSize, rect.width - 220)
      : Math.min(props.maxSize, rect.height - 160)
  firstSize.value = Math.max(props.minSize, Math.min(dynamicMax, raw))
}

function stopDrag() {
  dragging = false
  window.removeEventListener('mousemove', onMouseMove)
  window.removeEventListener('mouseup', stopDrag)
}

function startDrag() {
  dragging = true
  window.addEventListener('mousemove', onMouseMove)
  window.addEventListener('mouseup', stopDrag)
}

onBeforeUnmount(stopDrag)
</script>
