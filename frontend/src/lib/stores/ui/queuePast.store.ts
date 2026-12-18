import { writable } from "svelte/store";

import { readLocal, writeLocal } from "$lib/utils/storage";

const KEY = "rustmusic.queue_past";

/** Section « Précédents » de la file (#111), repliée par défaut, retenue par navigateur. */
export const queuePastOpen = writable(readLocal(KEY, "0") === "1");

export function toggleQueuePast() {
    queuePastOpen.update((open) => {
        writeLocal(KEY, open ? "0" : "1");
        return !open;
    });
}
