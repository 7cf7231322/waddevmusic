<script lang="ts">
  // Choisir la qualité à lire (bureau, quality/VersionMenu.ui) : d'un album (`album`), ou d'un titre.
  import Icon from "@iconify/svelte";
  import { goto } from "$app/navigation";
  import { lang, t } from "$lib/i18n/i18n";
  import ContextMenuShell from "$lib/components/ui/contextmenu/ContextMenuShell.svelte";
  import QualityPlate from "$lib/components/ui/text/QualityPlate.svelte";
  import { versions } from "$lib/stores/library/versions.store";
  import { formatSize } from "$lib/utils/format";
  import { soundDetail, soundName, soundPlate, toneOf } from "$lib/utils/versions";
  import type { AlbumGroup, Sound } from "$lib/types/response/library";

  let {
    ancre,
    album = null,
    titre = "",
    path = null,
    playing = false,
    onclose,
  }: {
    /** Le bouton qui a ouvert le menu. */
    ancre: DOMRect;
    album?: AlbumGroup | null;
    titre?: string;
    /** Le titre dont on choisit le fichier ; `playing` : celui du lecteur. */
    path?: string | null;
    playing?: boolean;
    onclose: () => void;
  } = $props();

  type Option = { cle: string; sound: Sound; size: number; actif: boolean; choisir: () => void };
  const options = $derived.by((): Option[] => {
    if (album) {
      const g = album;
      const courant = $versions.current(g)?.key;
      return g.offers.map((o) => ({ cle: o.key, sound: o.sound, size: o.size, actif: o.key === courant, choisir: () => void versions.setAlbum(g, o.key) }));
    }
    if (!path) return [];
    const p = path;
    const courant = playing ? p : $versions.chosen(p)?.path;
    return ($versions.song(p)?.files ?? []).map((f) => ({ cle: f.id, sound: f.sound, size: f.size, actif: f.path === courant, choisir: () => void versions.setSong(p, f) }));
  });

  const largeur = $derived(album ? 356 : 280);
  const x = $derived(album || playing ? ancre.left : ancre.right - largeur);
  // Au-dessus de la barre d'état : un point d'ouverture hors de l'écran force le haut.
  const y = $derived(playing ? window.innerHeight : ancre.bottom + (album ? 8 : 6));
  const intitule = $derived($t(album ? "versions.album_in" : playing ? "versions.playing_in" : "versions.song_in"));
  // « la meilleure » après un deux-points ; un sigle garde ses capitales.
  const preferee = $derived($t(`versions.policy_${$versions.policy}`).replace(/^\p{Lu}(?=\p{Ll})/u, (c) => c.toLowerCase()));

  function choisir(o: Option) {
    onclose();
    if (!o.actif) o.choisir();
  }
</script>

<ContextMenuShell {x} {y} top={ancre.top - 8} {largeur} class="{album ? 'w-89 p-2! rounded-[18px]!' : 'w-70 p-1.25! rounded-[14px]!'} dark:border-(--rg-bd2)!" {onclose}>
  {#if album}
    <div class="px-2.5 pt-1.5 pb-3">
      <p class="truncate text-[15px] font-bold leading-[1.35] text-(--rg-tx)">{titre}</p>
      <p class="text-[12.5px] leading-[1.35] text-(--rg-mu)">{intitule}</p>
    </div>
  {:else}
    <p class="h-7 px-2 flex items-center text-[11.5px] text-(--rg-mu)">{intitule}</p>
  {/if}
  <div class="flex flex-col {album ? 'gap-1' : 'gap-0.5'}">
    {#each options as o (o.cle)}
      {@const tone = toneOf(o.sound)}
      <button type="button" role="menuitemradio" aria-checked={o.actif} onclick={() => choisir(o)}
              class="w-full flex items-center text-left cursor-pointer transition-colors hover:bg-(--rg-s2) dark:hover:bg-[#252b28] {o.actif ? 'bg-(--rg-s2) dark:bg-[#252b28]' : ''}
                     {album ? 'h-16 pl-2 pr-3.5 gap-3 rounded-[13px]' : 'h-11 pl-2 pr-2.5 gap-2.5 rounded-[10px]'}">
        <QualityPlate {tone} text={soundPlate(o.sound)} size={album ? "lg" : "sm"} />
        <span class="flex-1 min-w-0 flex flex-col">
          <b class="truncate leading-[1.35] text-(--rg-tx) {album ? 'text-[14.5px]' : 'text-[13px]'}">{soundName(o.sound, $t)}</b>
          <span class="truncate leading-[1.35] text-(--rg-tx2) {album ? 'text-[12.5px]' : 'text-[11.5px]'}">{soundDetail(o.sound, $t, $lang)}</span>
        </span>
        {#if o.size}<span class="shrink-0 tabular-nums text-(--rg-mu) {album ? 'text-[12.5px]' : 'text-[11.5px]'}">{formatSize(o.size)}</span>{/if}
        {#if o.actif}<Icon icon="material-symbols:check-rounded" width={album ? 20 : 16} class="shrink-0 teinte-{tone} text-(--q)" />{/if}
      </button>
    {/each}
  </div>
  {#if album}
    <div class="mt-2 pt-2 pl-2.5 pr-1 flex items-center justify-between gap-3 border-t border-(--rg-bd) text-[12.5px] text-(--rg-mu)">
      <span class="min-w-0 truncate">{$t("versions.preferred", { name: preferee })}</span>
      <button type="button" role="menuitem" class="shrink-0 h-8 px-3 rounded-[10px] font-semibold cursor-pointer transition-colors text-(--rg-gtx) hover:bg-(--rg-s2) dark:hover:bg-[#252b28]"
              onclick={() => { onclose(); goto("/account/settings/general#versions"); }}>{$t("versions.edit")}</button>
    </div>
  {/if}
</ContextMenuShell>
