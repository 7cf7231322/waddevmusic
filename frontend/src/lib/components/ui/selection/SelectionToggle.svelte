<script lang="ts">
  // Entre et sort du mode sélection ; tout cocher et tout décocher sont dans la barre du bas.
  import { t } from "$lib/i18n/i18n";
  import { selectionStore } from "$lib/stores/library/selection.store";
  import ToolbarButton from "$lib/components/ui/button/ToolbarButton.svelte";
</script>

<ToolbarButton icon="material-symbols:select-check-box-rounded" pressed={$selectionStore.active}
               label={$t("albums_view.select")} title={$t("albums_view.select")}
               onclick={() => ($selectionStore.active ? selectionStore.stop() : selectionStore.start())} />
