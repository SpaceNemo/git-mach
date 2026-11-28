<template>
  <div class="fixed bottom-9 right-4 z-50 flex flex-col gap-2 w-[340px] pointer-events-none">
    <TransitionGroup name="toast">
      <div
        v-for="t in appStore.toasts"
        :key="t.id"
        class="pointer-events-auto flex items-start gap-2.5 px-3.5 py-2.5 rounded-lg border shadow-[var(--gm-shadow)] backdrop-blur-md"
        style="background: var(--gm-elevated); border-color: var(--gm-border-strong)"
      >
        <CheckCircle2
          v-if="t.type === 'success'"
          :size="16"
          class="shrink-0 mt-0.5 text-[var(--gm-success)]"
        />
        <AlertTriangle
          v-else-if="t.type === 'warning'"
          :size="16"
          class="shrink-0 mt-0.5 text-[var(--gm-warning)]"
        />
        <XCircle
          v-else-if="t.type === 'error'"
          :size="16"
          class="shrink-0 mt-0.5 text-[var(--gm-danger)]"
        />
        <Info v-else :size="16" class="shrink-0 mt-0.5 text-[var(--gm-info)]" />

        <div class="flex-1 min-w-0">
          <div class="text-[12.5px] font-medium text-[var(--gm-text)] leading-snug">
            {{ t.title }}
          </div>
          <div
            v-if="t.message"
            class="text-[11.5px] text-[var(--gm-text-secondary)] mt-0.5 break-all line-clamp-3"
          >
            {{ t.message }}
          </div>
        </div>
      </div>
    </TransitionGroup>
  </div>
</template>

<script setup lang="ts">
import { CheckCircle2, AlertTriangle, XCircle, Info } from 'lucide-vue-next'
import { useAppStore } from '@/stores/useAppStore'

const appStore = useAppStore()
</script>

<style scoped>
.toast-enter-active,
.toast-leave-active {
  transition: all 0.22s cubic-bezier(0.16, 1, 0.3, 1);
}
.toast-enter-from,
.toast-leave-to {
  opacity: 0;
  transform: translateY(10px) scale(0.96);
}
</style>
