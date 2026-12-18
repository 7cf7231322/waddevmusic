import type { PageLoad } from "./$types";

import { versions } from "$lib/stores/library/versions.store";

// Qualité : les albums (avec leurs agrégats de qualité), rangés par niveau dans la page.
export const load: PageLoad = async ({ params, fetch }) => {
    return { albums: await versions.albums(`/api/libraries/${params.id}/albums`, fetch) };
};
