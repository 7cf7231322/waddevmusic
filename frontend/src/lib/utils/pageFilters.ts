// Filtres d'une fiche (genre, période, compositeur, mix, qualité, playlist) : dans l'adresse,
// comme les listes, sans l'axe de la page ; ceux reçus d'une liste y sont déjà.
import { goto } from "$app/navigation";
import { page } from "$app/state";
import type { AlbumListRow, TrackListRow } from "$lib/types/response/library";
import { albumMatches, countFilters, readListFilters, trackMatches, writeListFilters, type Axis, type ListFilters } from "$lib/utils/listFilters";

export function readPageFilters(p: URLSearchParams, axis: Axis[]): ListFilters {
    const f = readListFilters(p);
    const genre = axis.includes("genre");
    const period = axis.includes("period");
    const quality = axis.includes("quality");
    return {
        ...f,
        min: 1,
        genres: genre ? [] : f.genres,
        flags: genre ? f.flags.filter((x) => x !== "untagged") : f.flags,
        decades: period ? [] : f.decades,
        years: period ? [] : f.years,
        tiers: quality ? [] : f.tiers,
        formats: quality ? [] : f.formats,
    };
}

/** Écrit les filtres dans l'adresse ; `keep` : clés gardées telles quelles (`min` du retour, `annee`). */
export function writePageFilters(f: ListFilters, keep: string[] = ["min"]) {
    const url = new URL(page.url.href);
    const gardees = keep.map((k) => [k, url.searchParams.get(k)] as const);
    writeListFilters(url.searchParams, f);
    for (const [k, v] of gardees) if (v != null) url.searchParams.set(k, v);
    goto(url.pathname + url.search, { replaceState: true, noScroll: true, keepFocus: true });
}

/** Les titres qui passent les filtres (année et pochette : celles de leur album). */
export function filterTracks(tracks: TrackListRow[], f: ListFilters, albumById: Map<string, AlbumListRow>): TrackListRow[] {
    if (!countFilters(f)) return tracks;
    return tracks.filter((x) => trackMatches(x, f, x.album_id ? albumById.get(x.album_id) : undefined));
}

export const filterAlbums = (albums: AlbumListRow[], f: ListFilters) => (countFilters(f) ? albums.filter((a) => albumMatches(a, f)) : albums);
