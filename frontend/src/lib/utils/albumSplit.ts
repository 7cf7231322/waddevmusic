// Séparer un album qui en contient plusieurs (#108) : les groupes de la fenêtre.
// Le serveur propose le découpage ; tout le reste se calcule sur les titres.

import { sortKey, discOrder } from "$lib/utils/sortKey";
import type { TrackListRow } from "$lib/types/response/library";

/** Les titres de la fenêtre : groupés par album proposé si chacun en a plusieurs, sinon l'ordre du disque. */
export function windowOrder(tracks: TrackListRow[], groups: string[][]): TrackListRow[] {
    const sorted = [...tracks].sort(discOrder);
    if (groups.some((g) => g.length < 2)) return sorted;
    const byId = new Map(sorted.map((x) => [x.id, x]));
    const ordered = groups.flat().flatMap((id) => byId.get(id) ?? []);
    return ordered.length === sorted.length ? ordered : sorted;
}

/** Envoie les titres cochés dans le groupe `to`, ou dans un nouveau ; un groupe vidé disparaît. */
export function moveTracks(groups: string[][], moving: Set<string>, to: number | null, order: string[]): string[][] {
    const next = groups.map((g) => g.filter((id) => !moving.has(id)));
    if (to === null) next.push([...moving]);
    else next[to].push(...moving);
    const rank = new Map(order.map((id, i) => [id, i]));
    return next.filter((g) => g.length).map((g) => g.sort((a, b) => (rank.get(a) ?? 0) - (rank.get(b) ?? 0)));
}

const firstArtist = (x: TrackListRow) => (x.album_artist || x.artist || "").split(/\0|;| \/ /)[0].trim();

/** L'artiste de ces titres (celui de l'album, sinon celui du titre) ; `null` s'ils diffèrent. */
export function commonArtist(tracks: TrackListRow[]): string | null {
    const first = tracks.length ? firstArtist(tracks[0]) : "";
    return first && tracks.every((x) => sortKey(firstArtist(x)) === sortKey(first)) ? first : null;
}

/** « 1981 », « 1981-1984 », ou `null`. */
export function yearSpan(tracks: TrackListRow[]): string | null {
    const years = tracks.map((x) => Number(x.year?.trim().slice(0, 4))).filter((y) => y > 0);
    if (!years.length) return null;
    const [min, max] = [Math.min(...years), Math.max(...years)];
    return min === max ? `${min}` : `${min}-${max}`;
}
