<script lang="ts">
  // Décennies en puces, puis les années en liste à cocher (les plus récentes d'abord) :
  // une seule section pour le tri, l'une ou l'autre suffit à garder un élément.
  import { t } from "$lib/i18n/i18n";
  import FilterSection from "$lib/components/library/filters/FilterSection.svelte";
  import DecadeChips from "$lib/components/library/filters/DecadeChips.svelte";
  import Checklist from "$lib/components/library/filters/Checklist.svelte";
  import { toggleIn } from "$lib/utils/listFilters";

  let {
    decades,
    years,
    selectedDecades,
    selectedYears,
    onchange,
  }: {
    decades: { key: number; count: number }[];
    /** Années avec leur nombre. */
    years: Map<number, number>;
    selectedDecades: number[];
    selectedYears: number[];
    onchange: (decades: number[], years: number[]) => void;
  } = $props();

  // Les années choisies restent proposées, même sans élément.
  const annees = $derived(
    [...new Set([...years.keys(), ...selectedYears])].sort((a, b) => b - a).map((y) => ({ key: String(y), count: years.get(y) ?? 0 })),
  );
</script>

{#if decades.length}
  <FilterSection title={$t("filters.decades")}>
    <DecadeChips items={decades} selected={selectedDecades} ontoggle={(k) => onchange(toggleIn(selectedDecades, k), selectedYears)} />
  </FilterSection>
{/if}

{#if annees.length > 1 || selectedYears.length}
  <FilterSection title={$t("filters.years")} aside={selectedYears.length ? $t("filters.n_chosen", { n: selectedYears.length }) : null} accent>
    <Checklist items={annees} selected={selectedYears.map(String)} icon="material-symbols:calendar-month-outline-rounded"
               pick="filters.years_pick" search="filters.years_search_n" label="filters.years" none="filters.no_year_match"
               ontoggle={(k) => onchange(selectedDecades, toggleIn(selectedYears, Number(k)))} />
  </FilterSection>
{/if}
