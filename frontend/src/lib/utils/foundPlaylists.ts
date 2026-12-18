// Playlists trouvées pendant l'analyse (#116) : ce que l'import envoie et ce qu'il annonce.
import type { FoundList, M3uImport } from "$lib/types/response/playlist";

/** Cochées à l'ouverture : celles qui ont des titres et n'ont pas déjà été laissées de côté. */
export function offered(lists: FoundList[]): number[] {
    return lists.filter((l) => l.found > 0 && !l.refused).map((l) => l.id);
}

/** Les listes sans titre retrouvé restent en attente : leurs fichiers arriveront peut-être. */
export function importChoice(lists: FoundList[], checked: Set<number>): { chosen: number[]; refused: number[] } {
    const usable = lists.filter((l) => l.found > 0).map((l) => l.id);
    return { chosen: usable.filter((id) => checked.has(id)), refused: usable.filter((id) => !checked.has(id)) };
}

export function importTotals(imported: M3uImport[]): { added: number; missing: number } {
    return { added: imported.reduce((s, l) => s + l.added, 0), missing: imported.reduce((s, l) => s + l.missing, 0) };
}
