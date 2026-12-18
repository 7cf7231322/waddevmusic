// Séparer un album et réunir ceux qui l'ont été (#108). Le serveur garde la dernière
// séparation de chaque album quelques minutes, pour « Annuler ».

import { get, writable } from "svelte/store";
import { goto, invalidateAll } from "$app/navigation";

import { sendJson } from "$lib/api/json";
import { toastFailure } from "$lib/api/notify";
import { t } from "$lib/i18n/i18n";
import { toasts } from "$lib/stores/ui/popin/toast/toast.store";
import type { AlbumSplitDone } from "$lib/types/response/library";

/** Change à chaque séparation ou réunion : la page d'album relit la liste des albums. */
export const albumsVersion = writable(0);

const url = (libraryId: number, albumId: string) => `/api/libraries/${libraryId}/albums/${albumId}`;

/** Relit tout ; la page d'un album disparu laisse place à celle de l'album qui reste. */
async function reload(libraryId: number, gone: string[] = [], kept = "") {
    albumsVersion.update((n) => n + 1);
    const here = window.location.pathname;
    if (gone.some((id) => id !== kept && here === `/library/${libraryId}/albums/${id}`)) {
        await goto(`/library/${libraryId}/albums/${kept}`, { replaceState: true, invalidateAll: true });
    } else {
        await invalidateAll();
    }
}

export async function splitAlbum(libraryId: number, albumId: string, title: string, groups: string[][]): Promise<boolean> {
    const outcome = await sendJson<AlbumSplitDone>(`${url(libraryId, albumId)}/split`, "POST", { groups });
    if (!toastFailure(outcome)) return false;
    const done = outcome.result?.data;
    await reload(libraryId);
    const tr = get(t);
    toasts.push({
        type: "success",
        title: tr("album_split.done", { title, n: groups.length }),
        message: tr("album_split.done_text"),
        duration: 10000,
        action: done ? { label: tr("album_split.undo"), run: () => void undoSplit(libraryId, done) } : undefined,
    });
    return true;
}

async function undoSplit(libraryId: number, done: AlbumSplitDone) {
    const outcome = await sendJson(`${url(libraryId, done.kept)}/split/undo`, "POST");
    if (!toastFailure(outcome)) return;
    await reload(libraryId, done.created, done.kept);
    toasts.push({ type: "success", title: get(t)("album_split.undone") });
}

export async function reuniteAlbum(libraryId: number, albumId: string, title: string) {
    const outcome = await sendJson<string>(`${url(libraryId, albumId)}/reunite`, "POST");
    if (!toastFailure(outcome)) return;
    await reload(libraryId, [albumId], outcome.result?.data ?? albumId);
    toasts.push({ type: "success", title: get(t)("album_split.reunited", { title }) });
}
