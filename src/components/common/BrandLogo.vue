<template>
  <svg
    :width="size"
    :height="size"
    viewBox="0 0 1024 1024"
    fill="none"
    xmlns="http://www.w3.org/2000/svg"
    class="shrink-0 select-none"
    aria-label="GitMach Logo"
  >
    <defs>
      <linearGradient :id="`gm-plate-${uid}`" x1="96" y1="48" x2="928" y2="976" gradientUnits="userSpaceOnUse">
        <stop offset="0%" stop-color="#222938" />
        <stop offset="50%" stop-color="#141924" />
        <stop offset="100%" stop-color="#0B0E15" />
      </linearGradient>
      <linearGradient :id="`gm-rim-${uid}`" x1="120" y1="32" x2="904" y2="992" gradientUnits="userSpaceOnUse">
        <stop offset="0%" stop-color="#FFFFFF" stop-opacity="0.26" />
        <stop offset="45%" stop-color="#F59E0B" stop-opacity="0.32" />
        <stop offset="100%" stop-color="#FFFFFF" stop-opacity="0.06" />
      </linearGradient>
      <linearGradient :id="`gm-gold-${uid}`" x1="340" y1="220" x2="860" y2="780" gradientUnits="userSpaceOnUse">
        <stop offset="0%" stop-color="#FEF3C7" />
        <stop offset="32%" stop-color="#FBBF24" />
        <stop offset="100%" stop-color="#D97706" />
      </linearGradient>
      <linearGradient :id="`gm-steel-${uid}`" x1="210" y1="220" x2="540" y2="820" gradientUnits="userSpaceOnUse">
        <stop offset="0%" stop-color="#F8FAFC" />
        <stop offset="100%" stop-color="#CBD5E1" />
      </linearGradient>
    </defs>

    <rect x="20" y="20" width="984" height="984" rx="228" :fill="`url(#gm-plate-${uid})`" />
    <rect x="25" y="25" width="974" height="974" rx="223" :stroke="`url(#gm-rim-${uid})`" stroke-width="10" />

    <path
      d="M 244 764 L 244 292 L 512 560 L 796 276"
      :stroke="`url(#gm-steel-${uid})`"
      stroke-width="96"
      stroke-linecap="round"
      stroke-linejoin="round"
    />

    <path
      d="M 512 560 L 796 276 L 796 764"
      :stroke="`url(#gm-gold-${uid})`"
      stroke-width="96"
      stroke-linecap="round"
      stroke-linejoin="round"
    />
    <path
      d="M 624 276 L 796 276 L 796 448"
      stroke="#FFFBEB"
      stroke-width="88"
      stroke-linecap="round"
      stroke-linejoin="round"
    />

    <circle cx="244" cy="764" r="66" fill="#0D1119" stroke="#F8FAFC" stroke-width="30" />
    <circle cx="512" cy="560" r="56" fill="#FBBF24" stroke="#0D1119" stroke-width="22" />
  </svg>
</template>

<script setup lang="ts">
import { useId } from 'vue'

withDefaults(
  defineProps<{
    size?: number
  }>(),
  { size: 22 },
)

const uid = useId()
</script>
