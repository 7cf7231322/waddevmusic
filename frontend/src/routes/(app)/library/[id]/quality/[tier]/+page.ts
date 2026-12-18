import type { PageLoad } from "./$types";
import { get } from "svelte/store";

import { sendJson } from "$lib/api/json";
import { versions } from "$lib/stores/library/versions.store";
import { t } from "$lib/i18n/i18n";
import { qualityLevels, soundsOf, tierByKey } from "$lib/utils/quality";
import type { ArtistListRow, TrackListRow } from "$lib/types/response/library";

// La fiche d'un niveau de qualité, ou d'un de ses groupes (`?group=24/96`) : les albums
// rangés comme dans la page Qualité, leurs titres de cette qualité (POST : un niveau peut compter des
// milliers d'albums), et les artistes de la bibliothèque pour présenter ceux du niveau.
// Seul `group` est lu dans l'adresse : changer de vue (`?vue=`) ne recharge rien.
export const load: PageLoad = async ({ params, url, fetch }) => {
    const base = `/api/libraries/${params.id}`;
    const tier = tierByKey(params.tier);
    const noFormat = get(t)("quality_view.no_format");
    const groupe = url.searchParams.get("group");

    const [albums, artists] = await Promise.all([
        versions.albums(`${base}/albums`, fetch),
        sendJson<ArtistListRow[]>(`${base}/artists`, "GET", undefined, fetch),
    ]);
    const niveau = tier ? qualityLevels(albums, noFormat).find((n) => n.tier.key === tier.key) ?? null : null;
    const choisis = niveau ? (groupe == null ? niveau.albums : niveau.groups.find((g) => g.label === groupe)?.albums ?? null) : null;

    const sounds = tier && choisis ? soundsOf(choisis, { tier: tier.key, group: groupe }, noFormat) : [];
    const tracks = choisis?.length
        ? await sendJson<TrackListRow[]>(`${base}/album-tracks`, "POST", { albums: choisis.flatMap((a) => get(versions).cardsOf(a.id)), sounds }, fetch)
        : null;

    return {
        tierKey: tier?.key ?? null,
        groupe,
        niveau,
        albums: choisis ?? [],
        sounds,
        allArtists: artists.result?.data ?? [],
        tracks: get(versions).onMain(tracks?.result?.data ?? []),
        erreur: !niveau || !choisis || (tracks !== null && !tracks.result?.valid),
    };
};
