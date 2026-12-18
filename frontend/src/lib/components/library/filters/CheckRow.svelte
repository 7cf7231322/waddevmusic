<script lang="ts">
  // Une case à cocher sur toute la largeur, avec son nombre (« Sans genre » sous les genres).
  import Icon from "@iconify/svelte";
  import { formatNumber } from "$lib/utils/format";

  let { label, count, checked, ontoggle, title }: { label: string; count: number; checked: boolean; ontoggle: () => void; title?: string } = $props();
</script>

<button type="button" role="checkbox" aria-checked={checked} {title} onclick={ontoggle}
        class="mt-1.5 w-full h-8.5 px-3 flex items-center gap-2.5 rounded-xl text-left text-[13px] cursor-pointer transition-colors
               {checked ? 'bg-(--rg-gbg) font-semibold text-(--rg-tx)' : 'text-(--rg-tx2) hover:bg-(--rg-hover)'}">
  <span class="w-4 h-4 shrink-0 rounded-[4px] flex items-center justify-center border-[1.5px]
               {checked ? 'bg-(--rg-g) border-(--rg-g) text-(--rg-on-g)' : 'border-(--rg-bd2)'}">
    {#if checked}<Icon icon="material-symbols:check-rounded" width="13" />{/if}
  </span>
  <span class="flex-1 truncate">{label}</span>
  <span class="text-[11px] tabular-nums text-(--rg-mu)">{formatNumber(count)}</span>
</button>
