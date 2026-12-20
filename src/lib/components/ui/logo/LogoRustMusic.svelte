<script lang="ts">
  let { width = 140 }: { width?: number } = $props();
</script>

<svg {width} viewBox="0 0 220 28" fill="none" xmlns="http://www.w3.org/2000/svg" role="img" aria-label="WaddevMusic BETA">
  <image href="/images/waddevmusic-logo.svg" width="28" height="28" />
  <text x="33" y="21" font-family="Inter Variable, Inter, system-ui, sans-serif" font-size="22" font-weight="800" letter-spacing="-1.2">
    <tspan class="fill-[#1a1c1a] dark:fill-neutral-100">Waddev</tspan><tspan class="fill-accent-700 dark:fill-accent-400">Music</tspan>
  </text>
  <rect x="182" y="4" width="38" height="16" rx="4" class="fill-accent-700 dark:fill-accent-600" />
  <text x="201" y="15.5" text-anchor="middle" font-family="Inter Variable, Inter, system-ui, sans-serif" font-size="9" font-weight="700" fill="white" letter-spacing="0.5">BETA</text>
</svg>
