<script lang="ts">
  // Badge d'un album présent en plusieurs qualités : celle qui se lit, et le menu pour en changer.
  import Icon from "@iconify/svelte";
  import { lang, t } from "$lib/i18n/i18n";
  import QualityPlate from "$lib/components/ui/text/QualityPlate.svelte";
  import VersionMenu from "./VersionMenu.svelte";
  import { versions } from "$lib/stores/library/versions.store";
  import { soundDetail, soundName, soundPlate, toneOf } from "$lib/utils/versions";
  import type { AlbumGroup } from "$lib/types/response/library";

  let { album, titre }: { album: AlbumGroup; titre: string } = $props();

  let ancre = $state<DOMRect | null>(null);
  const sound = $derived($versions.current(album)?.sound ?? null);
</script>

{#if sound}
  {@const tone = toneOf(sound)}
  <button type="button" title={$t("versions.change_album")} aria-label={$t("versions.change_album")} aria-haspopup="menu" aria-expanded={!!ancre}
          class="teinte-{tone} self-start mt-1 p-1.5 pr-3.5 flex items-center gap-3 rounded-[14px] border text-left cursor-pointer transition-colors
                 {ancre ? 'border-(--q) bg-(--q-bg)' : 'border-(--rg-bd2) bg-(--rg-carte) hover:bg-(--rg-s2)'}"
          onclick={(e) => (ancre = e.currentTarget.getBoundingClientRect())}>
    <QualityPlate {tone} text={soundPlate(sound)} size="lg" />
    <span class="flex flex-col">
      <b class="text-[14.5px] leading-[1.3] text-(--rg-tx)">{soundName(sound, $t)}</b>
      <span class="text-[12.5px] leading-[1.35] text-(--rg-tx2)">{soundDetail(sound, $t, $lang)}</span>
    </span>
    <Icon icon="material-symbols:keyboard-arrow-down-rounded" width="18" class="ml-1.5 text-(--rg-mu)" />
  </button>
{/if}

{#if ancre}
  <VersionMenu {ancre} {album} {titre} onclose={() => (ancre = null)} />
{/if}
