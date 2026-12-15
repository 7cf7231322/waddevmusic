<script lang="ts">
  // La croix qui vide un champ de recherche, à montrer quand il est rempli.
  import Icon from "@iconify/svelte";
  import { t } from "$lib/i18n/i18n";

  let { onclear, class: classes = "" }: { onclear: () => void; class?: string } = $props();
</script>

<!-- L'appui ne retire pas le focus du champ : la frappe continue. -->
<button type="button" aria-label={$t("common.clear")} title={$t("common.clear")}
        onmousedown={(e) => e.preventDefault()} onclick={(e) => { e.preventDefault(); e.stopPropagation(); onclear(); }}
        class="shrink-0 w-6 h-6 flex items-center justify-center rounded-md cursor-pointer transition-colors text-(--rg-mu) hover:text-(--rg-tx) hover:bg-(--rg-hover) {classes}">
  <Icon icon="material-symbols:close-rounded" width="16" />
</button>
