import { derived, get, writable } from "svelte/store";

import { sendJson } from "$lib/api/json";
import { toastFailure } from "$lib/api/notify";
import { versions } from "$lib/stores/library/versions.store";

// Les titres aimés du profil, par chemin : un cœur se lit en O(1) partout (lecteur,
// hero, listes, menus). Un « J'aime » vaut pour toutes les qualités du titre.

/** Les chemins aimés, tels que le serveur les garde. */
const raw = writable<Set<string>>(new Set());

const view = derived([raw, versions], ([$raw, $versions]) => {
    const paths = new Set($raw);
    for (const song of $versions.songs) {
        if (song.files.some((f) => $raw.has(f.path))) song.files.forEach((f) => paths.add(f.path));
    }
    return { paths, count: $raw.size };
});

/** Charge les titres aimés du profil. */
async function load(fetchFn: typeof fetch = fetch) {
    const { result } = await sendJson<{ path: string }[]>("/api/playlists/liked", "GET", undefined, fetchFn);
    if (result?.valid) raw.set(new Set((result.data ?? []).map((r) => r.path)));
}

/** Aime ou n'aime plus un morceau ; l'écran n'attend pas le serveur. */
async function toggle(path: string) {
    const before = get(raw);
    const on = !get(view).paths.has(path);
    const changed = on ? [path] : get(versions).pathsOf(path).filter((p) => before.has(p));
    const apply = (add: boolean) => raw.update((set) => {
        const paths = new Set(set);
        for (const p of changed) {
            if (add) paths.add(p);
            else paths.delete(p);
        }
        return paths;
    });
    apply(on);
    const outcomes = await Promise.all(changed.map((p) => sendJson(on ? "/api/playlists/liked" : "/api/playlists/liked/remove", "POST", { path: p })));
    if (!outcomes.every((o) => toastFailure(o))) apply(!on);
}

export const liked = {
    subscribe: view.subscribe,
    load,
    toggle,
};
