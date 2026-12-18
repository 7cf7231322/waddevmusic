<script lang="ts">
  // Ordre et sections affichées : on glisse une section pour la déplacer, « − » la
  // masque, « + » la remet. Au doigt, seule la poignée glisse : la page défile ailleurs.
  import Icon from "@iconify/svelte";
  import { flip } from "svelte/animate";

  import { t } from "$lib/i18n/i18n";
  import GhostButton from "$lib/components/ui/button/GhostButton.svelte";
  import { ONGLETS_CHOISISSABLES, readTabs, resolveTabs, sortTabs } from "$lib/config/libraryLayout";
  import type { LibraryTabKey } from "$lib/config/libraryTabs";
  import { settingsStore } from "$lib/stores/settings/settings.store";
  import { TabDrag, saveTabs, switchTab } from "$lib/utils/tabOrder.svelte";

  const drag = new TabDrag("data-onglet");
  const retenus = $derived(readTabs($settingsStore.library_tabs));
  const ordre = $derived(drag.brouillon ?? retenus);
  const masquees = $derived(ONGLETS_CHOISISSABLES.filter((o) => !ordre.includes(o.key)));
  const deplacees = $derived(sortTabs(retenus).join() !== retenus.join());

  function debut(e: PointerEvent, cle: LibraryTabKey) {
    if (e.pointerType === "touch" && !(e.target as Element).closest("[data-poignee]")) return;
    drag.debut(e, cle);
  }

  $effect(() => drag.stop);
</script>

<div class="flex items-start gap-4">
  <div class="flex-1 min-w-0">
    <p class="text-[15px] font-semibold text-(--rg-tx)">{$t("settings.tabs_order")}</p>
    <p class="mt-0.75 text-[13px] leading-[1.25] text-(--rg-mu) text-pretty">{$t("settings.tabs_order_note")}</p>
  </div>
  {#if deplacees}<GhostButton label={$t("settings.tabs_sort")} icon="material-symbols:undo-rounded" onclick={() => saveTabs(sortTabs(retenus))} />{/if}
</div>

<div class="mt-3.5 flex flex-wrap gap-2" role="group" aria-label={$t("settings.tabs_order")}>
  {#each resolveTabs(ordre) as onglet (onglet.key)}
    {@const nom = $t(onglet.labelKey)}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div data-onglet={onglet.key} animate:flip={{ duration: 180 }} onpointerdown={(e) => debut(e, onglet.key)}
         class="h-9 px-1 flex items-center gap-1.5 rounded-full border text-[13px] font-semibold whitespace-nowrap select-none cursor-grab active:cursor-grabbing
                bg-(--rg-gbg) border-(--rg-gbd) text-(--rg-gtx) {drag.glisse === onglet.key ? 'relative z-10 shadow-lg shadow-black/30' : ''}">
      <button type="button" data-poignee class="w-6 h-7 -mr-0.5 flex items-center justify-center rounded-full touch-none cursor-[inherit] opacity-70 hover:opacity-100
                     focus-visible:outline-2 focus-visible:outline-(--rg-g)"
              aria-label={$t("sidebar.edit_tile_move", { name: nom })} title={$t("sidebar.edit_tile_move", { name: nom })} onkeydown={(e) => drag.clavier(e, onglet.key)}>
        <Icon icon="material-symbols:drag-indicator" width="16" />
      </button>
      <Icon icon={onglet.icon} width="15" class="shrink-0" />
      {nom}
      <button type="button" class="w-6.5 h-6.5 flex items-center justify-center rounded-full transition-colors focus-visible:outline-2 focus-visible:outline-(--rg-g)
                     {ordre.length === 1 ? 'opacity-35 cursor-not-allowed' : 'cursor-pointer hover:bg-(--rg-g) hover:text-white'}"
              disabled={ordre.length === 1} onpointerdown={(e) => e.stopPropagation()} onclick={() => switchTab(onglet.key)}
              aria-label={$t("sidebar.edit_tile_hide", { name: nom })} title={ordre.length === 1 ? $t("settings.library_tabs_last") : $t("sidebar.edit_tile_hide", { name: nom })}>
        <Icon icon="material-symbols:remove-rounded" width="15" />
      </button>
    </div>
  {/each}
</div>

{#if masquees.length > 0}
  <div class="mt-4 pt-4 border-t border-(--rg-line) flex flex-wrap items-center gap-2">
    <span class="mr-1 text-[13px] text-(--rg-mu)">{$t("sidebar.edit_tiles_hidden")}</span>
    {#each masquees as onglet (onglet.key)}
      {@const nom = $t(onglet.labelKey)}
      <button type="button" class="h-9 pl-2.5 pr-3.5 flex items-center gap-1.5 rounded-full border cursor-pointer transition-colors text-[13px] font-semibold whitespace-nowrap
                     border-(--rg-off) text-(--rg-mu) hover:border-(--rg-gbd) hover:text-(--rg-gtx) focus-visible:outline-2 focus-visible:outline-(--rg-g)"
              onclick={() => switchTab(onglet.key)} aria-label={$t("sidebar.edit_tile_show", { name: nom })} title={$t("sidebar.edit_tile_show", { name: nom })}>
        <Icon icon="material-symbols:add-rounded" width="16" />
        {nom}
      </button>
    {/each}
  </div>
{/if}
