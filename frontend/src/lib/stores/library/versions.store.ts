import { derived, get, writable } from "svelte/store";

import { sendJson } from "$lib/api/json";
import { sendOrToast } from "$lib/api/notify";
import { player } from "$lib/stores/player/player.store";
import { settingsStore } from "$lib/stores/settings/settings.store";
import { discOrder } from "$lib/utils/sortKey";
import { AlbumVersions, readPolicy } from "$lib/utils/versions";
import type { AlbumGroup, AlbumListRow, AlbumVersionsData, TrackListRow, VersionFile } from "$lib/types/response/library";

// Les albums du profil présents en plusieurs qualités (GET /api/libraries/versions), et la
// qualité choisie pour chacun. Réglage éteint : rien à réunir, tout s'affiche fichier par fichier.

const EMPTY: AlbumVersionsData = { albums: [], songs: [] };
const raw = writable<AlbumVersionsData>(EMPTY);
const policy = derived(settingsStore, (s) => readPolicy(s.preferred_quality));
const merge = derived(settingsStore, (s) => s.merge_versions !== "false");
const view = derived([raw, policy, merge], ([$raw, $policy, $merge]) => new AlbumVersions($merge ? $raw : EMPTY, $policy));
// Toujours lu hors des composants : sans abonné, chaque `get` rebâtirait les index.
view.subscribe(() => {});

let pending: Promise<AlbumVersions> | null = null;

/** Relit les qualités ; les demandes simultanées (layout et page) partagent la même. */
function load(fetchFn: typeof fetch = fetch): Promise<AlbumVersions> {
    pending ??= sendJson<AlbumVersionsData>("/api/libraries/versions", "GET", undefined, fetchFn)
        .then(({ result }) => {
            if (result?.data) raw.set(result.data);
            return get(view);
        })
        .finally(() => (pending = null));
    return pending;
}

/** Une liste d'albums (GET), une seule fiche par album. */
async function albums(url: string, fetchFn: typeof fetch = fetch): Promise<AlbumListRow[]> {
    const [list, versions] = await Promise.all([sendJson<AlbumListRow[]>(url, "GET", undefined, fetchFn), load(fetchFn)]);
    return versions.groupAlbums(list.result?.data ?? []);
}

/** Tous les fichiers d'un album, ceux des fiches réunies avec lui compris. */
async function albumFiles(libraryId: number | string, albumId: string, fetchFn: typeof fetch = fetch): Promise<TrackListRow[]> {
    const base = `/api/libraries/${libraryId}`;
    const cards = get(view).cardsOf(albumId);
    const outcome = cards.length > 1
        ? await sendJson<TrackListRow[]>(`${base}/album-tracks`, "POST", { albums: cards }, fetchFn)
        : await sendJson<TrackListRow[]>(`${base}/albums/${albumId}/tracks`, "GET", undefined, fetchFn);
    const files = outcome.result?.data ?? [];
    // Servies fiche par fiche : remises dans l'ordre de l'album.
    return cards.length > 1 ? files.sort(discOrder) : files;
}

/** Ces titres de la file passent à ces fichiers ; celui en cours garde sa position. */
async function swapInQueue(files: Map<string, string>) {
    if (!files.size) return;
    const { result } = await sendJson<TrackListRow[]>("/api/playback/tracks", "POST", { paths: [...new Set(files.values())] });
    const rows = new Map((result?.data ?? []).map((x) => [x.path, x]));
    const swaps = [...files].flatMap(([from, to]): [string, TrackListRow][] => (rows.has(to) ? [[from, rows.get(to)!]] : []));
    if (swaps.length) player.swapFiles(new Map(swaps));
}

const currentPath = () => {
    const s = get(player);
    return s.media ? null : (s.queue[s.index]?.path ?? null);
};

/** L'album dans cette qualité ; s'il est en cours d'écoute, la file suit. */
async function setAlbum(group: AlbumGroup, key: string) {
    const before = get(view);
    const song = before.song(currentPath());
    const listening = song && before.albums[song.album] === group;
    raw.set(before.withAlbum(group, key));
    const after = get(view);
    if (listening) {
        const s = get(player);
        const files = new Map<string, string>();
        for (const x of s.queue.slice(s.index)) {
            const song = after.song(x.path);
            const file = song && after.albums[song.album].main === group.main ? after.chosen(x.path) : null;
            if (file && file.path !== x.path) files.set(x.path, file.path);
        }
        void swapInQueue(files);
    }
    await sendOrToast("/api/libraries/versions/album", "PUT", { albums: group.cards, sound: key });
}

/** Ce titre dans cette qualité ; s'il joue, il y passe tout de suite. */
async function setSong(path: string, file: VersionFile) {
    const before = get(view);
    const song = before.song(path);
    if (!song) return;
    const { data, picked } = before.withSong(song, file);
    raw.set(data);
    const playing = currentPath();
    if (playing && playing !== file.path && before.sameSong(playing, path)) void swapInQueue(new Map([[playing, file.path]]));
    await sendOrToast("/api/libraries/versions/song", "PUT", { files: song.files.map((f) => f.id), picked });
}

export const versions = { subscribe: view.subscribe, load, albums, albumFiles, setAlbum, setSong };
