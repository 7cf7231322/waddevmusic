import { redirect } from "@sveltejs/kit";
import type { PageLoad } from "./$types";

import { sendJson } from "$lib/api/json";
import { versions } from "$lib/stores/library/versions.store";
import type { AlbumDetailRow } from "$lib/types/response/library";

// L'album et ses titres ; ce qui l'entoure (autres albums, artistes voisins) se
// charge ensuite dans la page, pour ne pas retarder l'affichage.
export const load: PageLoad = async ({ params, fetch }) => {
    const base = `/api/libraries/${params.id}`;
    // Une autre qualité du même album : la fiche qui les réunit.
    const main = (await versions.load(fetch)).mainOf(params.albumId);
    if (main !== params.albumId) redirect(307, `/library/${params.id}/albums/${main}`);

    const [album, files] = await Promise.all([
        sendJson<AlbumDetailRow>(`${base}/albums/${params.albumId}`, "GET", undefined, fetch),
        versions.albumFiles(params.id, params.albumId, fetch),
    ]);

    // Album introuvable : la page affiche son état d'erreur et le lien de retour (0.4).
    return {
        album: album.result?.data ?? null,
        /** Tous les fichiers, toutes qualités : la page n'en montre qu'un par titre. */
        files,
    };
};
