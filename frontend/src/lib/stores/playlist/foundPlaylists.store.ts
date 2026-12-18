import { writable } from "svelte/store";

/** La bibliothèque dont la fenêtre « Playlists trouvées » est ouverte (montée par le layout). */
const library = writable<number | null>(null);

export const foundPlaylists = {
    subscribe: library.subscribe,
    open: (id: number) => library.set(id),
    close: () => library.set(null),
};
