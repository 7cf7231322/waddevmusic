<script lang="ts">
  // Ligne d'état : la qualité du titre en cours, quand il en a plusieurs ; son menu s'ouvre au-dessus.
  import Icon from "@iconify/svelte";
  import { t } from "$lib/i18n/i18n";
  import VersionMenu from "$lib/components/library/quality/VersionMenu.svelte";
  import { versions } from "$lib/stores/library/versions.store";
  import { soundName, toneOf } from "$lib/utils/versions";

  let { path }: { path: string } = $props();

  let ancre = $state<DOMRect | null>(null);
  const sound = $derived($versions.song(path)?.files.find((f) => f.path === path)?.sound ?? null);
</script>

{#if sound}
  <button type="button" title={$t("versions.change_song")} aria-label={$t("versions.change_song")} aria-haspopup="menu" aria-expanded={!!ancre}
          class="teinte teinte-{toneOf(sound)} shrink-0 h-5.5 pl-2 pr-1 flex items-center gap-0.5 rounded-full border whitespace-nowrap text-[10.5px] font-semibold
                 cursor-pointer transition-colors hover:border-(--q)"
          onclick={(e) => (ancre = e.currentTarget.getBoundingClientRect())}>
    {soundName(sound, $t)}<Icon icon="material-symbols:keyboard-arrow-up-rounded" width="14" />
  </button>
{/if}

{#if ancre}
  <VersionMenu {ancre} {path} playing onclose={() => (ancre = null)} />
{/if}
