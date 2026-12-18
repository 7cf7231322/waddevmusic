import type { PageLoad } from "./$types";

import { versions } from "$lib/stores/library/versions.store";

// Tous les albums de la bibliothèque : recherche, filtres et tri se font à
// l'écran (comme la 0.4), y compris « sans pochette » (`?missing_cover=1`).
export const load: PageLoad = async ({ params, fetch }) => {
    return { albums: await versions.albums(`/api/libraries/${params.id}/albums`, fetch) };
};
