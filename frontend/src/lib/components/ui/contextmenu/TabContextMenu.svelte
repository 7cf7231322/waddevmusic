<script lang="ts">
  // Clic droit sur un onglet de la rangée du haut : le déplacer, le masquer, ouvrir le
  // réglage. L'accueil (`cle` nul) ne bouge pas.
  import { get } from "svelte/store";
  import { goto } from "$app/navigation";

  import { t } from "$lib/i18n/i18n";
  import ContextMenuShell from "$lib/components/ui/contextmenu/ContextMenuShell.svelte";
  import MenuItem from "$lib/components/ui/menu/MenuItem.svelte";
  import { ONGLETS_CHOISISSABLES, readTabs } from "$lib/config/libraryLayout";
  import type { LibraryTabKey } from "$lib/config/libraryTabs";
  import { settingsStore } from "$lib/stores/settings/settings.store";
  import { toasts } from "$lib/stores/ui/popin/toast/toast.store";
  import { currentTabs, saveTabs, shiftTab, switchTab } from "$lib/utils/tabOrder.svelte";

  let { x, y, cle, onclose }: { x: number; y: number; cle: LibraryTabKey | null; onclose: () => void } = $props();

  const retenus = $derived(readTabs($settingsStore.library_tabs));

  function deplacer(pas: -1 | 1) {
    // Avant de fermer : le menu démonté n'a plus son onglet.
    if (cle) shiftTab(cle, pas);
    onclose();
  }

  function masquer() {
    if (!cle) return;
    const avant = currentTabs();
    const labelKey = ONGLETS_CHOISISSABLES.find((o) => o.key === cle)?.labelKey ?? "";
    switchTab(cle);
    const tr = get(t);
    toasts.push({ type: "info", title: tr("settings.tabs_hidden", { name: tr(labelKey) }), duration: 6000, action: { label: tr("album_split.undo"), run: () => saveTabs(avant) } });
    onclose();
  }

  function organiser() {
    onclose();
    void goto("/account/settings/appearance#onglets");
  }
</script>

<ContextMenuShell {x} {y} largeur={240} class="w-60 px-1.5" {onclose}>
  {#if cle}
    <MenuItem icon="material-symbols:arrow-back-rounded" disabled={retenus[0] === cle} onclick={() => deplacer(-1)}>{$t("settings.tabs_left")}</MenuItem>
    <MenuItem icon="material-symbols:arrow-forward-rounded" disabled={retenus.at(-1) === cle} onclick={() => deplacer(1)}>{$t("settings.tabs_right")}</MenuItem>
    <MenuItem icon="material-symbols:visibility-off-outline-rounded" disabled={retenus.length === 1} onclick={masquer}>{$t("settings.tabs_hide")}</MenuItem>
    <div class="h-px my-1 mx-2 bg-(--rg-bd)"></div>
  {/if}
  <MenuItem icon="material-symbols:tune-rounded" onclick={organiser}>{$t("settings.tabs_organize")}</MenuItem>
</ContextMenuShell>
