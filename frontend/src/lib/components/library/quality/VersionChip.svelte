<script lang="ts">
  // Qualité d'une ligne d'un album qui en a plusieurs : pastille à menu, au survol de la ligne
  // (`group`) ou toujours visible si ce titre ne se lit pas comme l'album ; simple plaque s'il
  // n'existe que dans cette qualité.
  import Icon from "@iconify/svelte";
  import { t } from "$lib/i18n/i18n";
  import QualityPlate from "$lib/components/ui/text/QualityPlate.svelte";
  import VersionMenu from "./VersionMenu.svelte";
  import { soundPlate, soundShort, toneOf, type VersionMark } from "$lib/utils/versions";

  let { mark, path }: { mark: VersionMark; path: string } = $props();

  let ancre = $state<DOMRect | null>(null);
  const tone = $derived(toneOf(mark.sound));
</script>

{#if mark.several}
  <!-- Cachée, elle ne prend pas de place : le titre garde toute sa largeur. -->
  <span class="flex {mark.kept || ancre ? '' : 'max-w-0 overflow-hidden opacity-0 group-hover:max-w-40 group-hover:opacity-100 focus-within:max-w-40 focus-within:opacity-100'}">
  <button type="button" title={$t("versions.change_song")} aria-label={$t("versions.change_song")} aria-haspopup="menu" aria-expanded={!!ancre}
          class="shrink-0 h-7 pl-1 pr-1.5 flex items-center gap-1.5 rounded-[9px] border text-xs font-bold whitespace-nowrap cursor-pointer transition-colors
                 text-(--rg-tx) border-(--rg-bd2) bg-(--rg-carte) hover:bg-(--rg-s2)"
          onclick={(e) => { e.stopPropagation(); ancre = e.currentTarget.getBoundingClientRect(); }} ondblclick={(e) => e.stopPropagation()}>
    <QualityPlate {tone} text={soundPlate(mark.sound)} />
    {soundShort(mark.sound)}
    <Icon icon="material-symbols:keyboard-arrow-down-rounded" width="14" class="text-(--rg-mu)" />
  </button>
  </span>
{:else}
  <span class="shrink-0 flex" title={$t("versions.only")}><QualityPlate {tone} text={soundPlate(mark.sound)} /></span>
{/if}

{#if ancre}
  <VersionMenu {ancre} {path} onclose={() => (ancre = null)} />
{/if}
