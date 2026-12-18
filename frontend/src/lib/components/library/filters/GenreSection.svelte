<script lang="ts">
  // Section Genres du panneau Filtres : la liste à cocher, puis « Sans genre » en case à cocher
  // (le champ s'éteint quand elle est cochée : les deux s'excluent).
  import { t } from "$lib/i18n/i18n";
  import FilterSection from "$lib/components/library/filters/FilterSection.svelte";
  import Checklist from "$lib/components/library/filters/Checklist.svelte";
  import CheckRow from "$lib/components/library/filters/CheckRow.svelte";

  let {
    items,
    selected,
    ontoggle,
    untagged = null,
  }: {
    items: { key: string; count: number }[];
    selected: string[];
    ontoggle: (k: string) => void;
    /** « Sans genre » : son nombre, coché ou non ; `null` sans élément sans genre. */
    untagged?: { count: number; checked: boolean; ontoggle: () => void } | null;
  } = $props();
</script>

{#if items.length || untagged}
  <FilterSection title={$t("filters.genres")} aside={selected.length ? $t("filters.n_chosen", { n: selected.length }) : null} accent>
    {#if items.length}
      <div class={untagged?.checked ? "opacity-40 pointer-events-none" : ""}>
        <Checklist {items} {selected} {ontoggle} />
      </div>
    {/if}
    {#if untagged}
      <CheckRow label={$t("genres_view.untagged")} count={untagged.count} checked={untagged.checked} ontoggle={untagged.ontoggle} />
    {/if}
  </FilterSection>
{/if}
