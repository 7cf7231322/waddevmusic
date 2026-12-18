<script lang="ts" module>
  export type TriAlbums = "year" | "title" | "artist";
</script>

<script lang="ts">
  // Bas des pages de regroupement (genre, période, compositeur) : bascule entre albums,
  // morceaux et artistes, tris, puis la liste choisie en grille ou en tableau.
  // Les morceaux arrivent déjà triés (la page en a besoin pour « Tout lire ») ; le tri
  // choisi ici remonte par `bind:tri` et `bind:sens`. Les filtres vivent dans la page (son
  // adresse) qui donne les listes déjà filtrées ; ici, le bouton Filtres, son panneau et les pastilles.
  import { t } from "$lib/i18n/i18n";
  import { formatNumber } from "$lib/utils/format";
  import { selectionStore } from "$lib/stores/library/selection.store";
  import { viewMode } from "$lib/stores/library/viewMode.store";
  import { trackPrefs } from "$lib/stores/library/trackColumns.store";
  import { shownKeys, resolveColumns, readWidths, type SortDir } from "$lib/config/trackColumns";
  import ToolbarButton from "$lib/components/ui/button/ToolbarButton.svelte";
  import FilterBar from "$lib/components/library/filters/FilterBar.svelte";
  import CollectionFilterPanel from "$lib/components/library/common/CollectionFilterPanel.svelte";
  import { countFilters, listPills, NO_FILTERS, type Axis, type ListFilters } from "$lib/utils/listFilters";
  import { BEFORE, FIRST_DECADE } from "$lib/utils/genreFilter";
  import { shortDecade } from "$lib/utils/period";
  import SegmentedControl from "$lib/components/ui/input/SegmentedControl.svelte";
  import ModeSwitch from "$lib/components/ui/input/ModeSwitch.svelte";
  import TrackColumnsButton from "$lib/components/library/track/TrackColumnsButton.svelte";
  import LibraryTrackTable from "$lib/components/library/track/LibraryTrackTable.svelte";
  import AlbumTrackRow from "$lib/components/library/album/AlbumTrackRow.svelte";
  import TrackColumns from "$lib/components/library/common/TrackColumns.svelte";
  import AlbumListItem from "$lib/components/library/album/AlbumListItem.svelte";
  import AlbumListRow from "$lib/components/library/album/AlbumListRow.svelte";
  import ArtistListItem from "$lib/components/library/artist/ArtistListItem.svelte";
  import ArtistListRow from "$lib/components/library/artist/ArtistListRow.svelte";
  import type { AlbumListRow as Album, ArtistListRow as Artist, TrackListRow } from "$lib/types/response/library";

  type Vue = { value: string; label: string; icon: string; count: number };

  let {
    libraryId,
    vue,
    vues,
    onvue,
    bascule = "segments",
    vueArtistes = "artistes",
    albums,
    triAlbums = $bindable(null),
    artistes,
    artistesDesc,
    tracks,
    tri = $bindable(),
    sens = $bindable(),
    tris,
    triDescendant = ["year"],
    sansColonne = null,
    sousTitre = (track) => [track.artist, track.album].filter(Boolean).join(" · "),
    vide,
    cle,
    filtres = null,
  }: {
    libraryId: number;
    /** Vue affichée (`albums`, `morceaux`, ou la vue des artistes). */
    vue: string;
    vues: Vue[];
    onvue: (vue: string) => void;
    /** `segments` : libellés et nombres ; `onglets` : icônes, nombres en pastille. */
    bascule?: "segments" | "onglets";
    /** Nom de la vue des artistes dans l'adresse (`artistes`, `interpretes`). */
    vueArtistes?: string;
    albums: Album[];
    /** Tri des albums proposé (genre, période) ; `null` : ordre reçu. */
    triAlbums?: TriAlbums | null;
    artistes: Artist[];
    artistesDesc: string;
    /** Morceaux triés selon `tri` et `sens`. */
    tracks: TrackListRow[];
    tri: string;
    sens: SortDir;
    tris: { value: string; label: string }[];
    /** Tris qui partent du plus grand (années, dates d'ajout). */
    triDescendant?: string[];
    /** Colonne redondante avec la page (le genre d'une page de genre). */
    sansColonne?: string | null;
    sousTitre?: (track: TrackListRow) => string;
    /** Message quand la vue est vide. */
    vide: string;
    /** Change avec l'objet de la page (genre, période, compositeur) : la pagination repart. */
    cle: string;
    /** Filtres de la page ; `null` : pas de bouton Filtres. */
    filtres?: {
      value: ListFilters;
      onchange: (f: ListFilters) => void;
      /** Axe de la page, non proposé. */
      axis: Axis[];
      /** Albums et titres avant filtres (nombres du panneau). */
      albums: Album[];
      tracks: TrackListRow[];
      albumById: Map<string, Album>;
    } | null;
  } = $props();

  // ─── Filtres ───
  let panneau = $state(false);
  const actif = $derived(!!filtres && countFilters(filtres.value) > 0);
  const nomDecennie = (d: number) => (d === BEFORE ? $t("genres_view.before", { d: FIRST_DECADE }) : $t("home.decade_name", { d: shortDecade(d) }));
  const pastilles = $derived(filtres ? listPills(filtres.value, filtres.onchange, $t, nomDecennie) : []);

  // Des milliers de titres possibles : un lot d'abord, le reste à la demande.
  const LOT = 200;
  let affiches = $state(LOT);
  $effect(() => {
    void cle;
    void vue;
    void filtres?.value;
    affiches = LOT;
  });
  const visibles = $derived(tracks.slice(0, affiches));

  function changeSort(valeur: string) {
    if (tri === valeur) sens = sens === "asc" ? "desc" : "asc";
    else {
      tri = valeur;
      sens = triDescendant.includes(valeur) ? "desc" : "asc";
    }
  }
  const sortArrow = (valeur: string) =>
    tri === valeur ? (sens === "asc" ? "material-symbols:arrow-upward-rounded" : "material-symbols:arrow-downward-rounded") : null;

  const grille = $derived($viewMode !== "list");
  $effect(() => {
    if (vue === "morceaux" && grille) return selectionStore.setOrder(visibles.map((x) => ({ id: x.id, track: x })));
  });

  const colonnes = $derived(resolveColumns(shownKeys($trackPrefs.track_columns)).filter((c) => c.key !== sansColonne));
  const largeurs = $derived(readWidths($trackPrefs.track_column_widths));
  // Mêmes grilles que les pages Albums et Artistes (#86).
  const grilleCartes = "grid grid-cols-[repeat(auto-fill,minmax(180px,1fr))] gap-x-5 gap-y-6.5";
  const grilleArtistes = "grid grid-cols-[repeat(auto-fill,minmax(160px,1fr))] gap-x-5 gap-y-7";
</script>

<div class="flex flex-wrap items-center gap-2.5 pb-4 border-t border-(--rg-line) pt-5">
  {#if bascule === "onglets"}
    <ModeSwitch label={$t("period_view.explore")} value={vue} onchange={onvue} labelClass="@max-[560px]:hidden"
                options={vues.map((v) => ({ value: v.value, label: v.label, icon: v.icon, count: formatNumber(v.count) }))} />
  {:else}
    <SegmentedControl label={$t("period_view.explore")} value={vue} onchange={onvue}
                      options={vues.map((v) => ({ value: v.value, label: `${v.label} · ${formatNumber(v.count)}` }))} />
  {/if}
  {#if filtres}
    {@const f = filtres}
    <FilterBar bind:open={panneau} count={countFilters(f.value)} pills={pastilles} clearable={actif} onclear={() => f.onchange(structuredClone(NO_FILTERS))}>
      {#snippet panel()}
        <CollectionFilterPanel albums={f.albums} tracks={f.tracks} albumById={f.albumById} onAlbums={vue === "albums"} axis={f.axis} filters={f.value}
                               onclose={() => (panneau = false)} onapply={(v) => { f.onchange(v); panneau = false; }} />
      {/snippet}
    </FilterBar>
  {/if}
  <span class="flex-1"></span>
  {#if vue === "albums" && triAlbums !== null}
    <SegmentedControl variant="discret" label={$t("common.sort")} value={triAlbums} onchange={(v) => (triAlbums = v as TriAlbums)}
                      options={[
                        { value: "year", label: $t("period_view.sort_year") },
                        { value: "title", label: $t("period_view.sort_title") },
                        { value: "artist", label: $t("period_view.sort_artist") },
                      ]} />
  {:else if vue === "morceaux"}
    <SegmentedControl variant="discret" label={$t("common.sort")} value={tri} onchange={changeSort}
                      options={tris.map((o) => ({ ...o, after: sortArrow(o.value) }))} />
    {#if !grille}<TrackColumnsButton {libraryId} avecLibelle />{/if}
  {/if}
</div>

{#if vue === "albums"}
  {#if albums.length === 0}
    <p class="py-10 text-center text-sm text-(--rg-mu)">{actif ? $t("albums_view.no_match") : vide}</p>
  {:else if grille}
    <div class={grilleCartes}>
      {#each albums as a (a.id)}<AlbumListItem {libraryId} album={a} />{/each}
    </div>
  {:else}
    <div class="flex flex-col">
      {#each albums as a (a.id)}<AlbumListRow {libraryId} album={a} />{/each}
    </div>
  {/if}

{:else if vue === vueArtistes}
  {#if artistes.length === 0}
    <p class="py-10 text-center text-sm text-(--rg-mu)">{actif ? $t("artists_view.no_match") : vide}</p>
  {:else}
    <p class="-mt-2 mb-4 text-[13px] text-(--rg-mu)">{artistesDesc}</p>
    {#if grille}
      <div class={grilleArtistes}>
        {#each artistes as a (a.id)}<ArtistListItem {libraryId} artist={a} />{/each}
      </div>
    {:else}
      <div class="flex flex-col">
        {#each artistes as a (a.id)}<ArtistListRow {libraryId} artist={a} />{/each}
      </div>
    {/if}
  {/if}

{:else}
  <section>
    {#if tracks.length === 0}
      <p class="py-10 text-center text-sm text-(--rg-mu)">{actif ? $t("tracks_view.no_match") : vide}</p>
    {:else if grille}
      <TrackColumns items={visibles} key={(x) => x.id}>
        {#snippet row(track, i)}
          <AlbumTrackRow {libraryId} {track} tracks={tracks} jaquette position={i + 1} numero={i + 1} sousTitre={sousTitre(track)} />
        {/snippet}
      </TrackColumns>
    {:else}
      <LibraryTrackTable {libraryId} tracks={visibles} columns={colonnes} {largeurs} barreHorizontale sortKey={tri} sortDir={sens} colle={60}
                         onsort={(valeur, dir) => { tri = valeur; sens = dir; }} />
    {/if}

    {#if tracks.length > affiches}
      <div class="flex justify-center mt-5">
        <ToolbarButton icon="material-symbols:expand-more-rounded" label={$t("server.lib_show_more", { n: formatNumber(Math.min(LOT, tracks.length - affiches)) })}
                       onclick={() => (affiches += LOT)} />
      </div>
    {/if}
  </section>
{/if}
