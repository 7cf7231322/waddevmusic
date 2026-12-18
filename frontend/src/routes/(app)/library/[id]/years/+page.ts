import { redirect } from "@sveltejs/kit";
import type { PageLoad } from "./$types";

import { versions } from "$lib/stores/library/versions.store";

// Années : les albums datés, regroupés par décennie dans la page.
export const load: PageLoad = async ({ params, url, fetch }) => {
    // Anciennes adresses (`?decade=1990`, `?year=1997`) : la page de la période.
    const decade = Number(url.searchParams.get("decade"));
    const year = Number(url.searchParams.get("year"));
    if (year >= 1900) redirect(307, `/library/${params.id}/years/${Math.floor(year / 10) * 10}?annee=${year}`);
    if (decade >= 1900) redirect(307, `/library/${params.id}/years/${Math.floor(decade / 10) * 10}`);

    return { albums: await versions.albums(`/api/libraries/${params.id}/albums`, fetch) };
};
