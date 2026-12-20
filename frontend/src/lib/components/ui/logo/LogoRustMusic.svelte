<script lang="ts">
  let { width = 170 }: { width?: number } = $props();
</script>

<span style:width="{width}px" class="inline-flex shrink-0 items-center gap-2 whitespace-nowrap" style:font-size="{width / 10}px" style:line-height="1.2">
  <img src="/images/logo.svg" alt="" width={width / 5} height={width / 5} class="shrink-0" />
  <span class="font-bold tracking-tight">WaddevMusic</span>
</span>
