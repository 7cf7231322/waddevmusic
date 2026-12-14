// Clés de tri des listes de bibliothèque (repris de la 0.4, helper/library/sortKey).

/** Clé de tri sans accents ni article de tête : « The Doors » se range à D, « L'essentiel » à E. */
export function sortKey(texte: string | null | undefined): string {
    // L'article seulement s'il est un mot : « Léa » et « The-Dream » gardent leur initiale.
    return (texte ?? "").normalize("NFD").replace(/[̀-ͯ]/g, "").trim().replace(/^(?:(?:the|le|la|les)\s+|l')/i, "").toLowerCase();
}

/** Lettre du rail A–Z ; chiffres et ponctuation sous « # ». */
export function sortLetter(texte: string | null | undefined): string {
    const c = sortKey(texte).charAt(0).toUpperCase();
    return /[A-Z]/.test(c) ? c : "#";
}

/** Comparaison « naturelle » : « 2-13 » avant « 10-13 », sans tenir compte de la casse ni des accents. */
export const comparerNaturel = new Intl.Collator(undefined, { numeric: true, sensitivity: "base" });

type PisteOrdonnable = { disc_number: number | null; track_number: number | null; filename: string };

/** Ordre d'un disque : disque, numéro, puis nom de fichier quand les tags n'ont pas de numéro. */
export function discOrder(x: PisteOrdonnable, y: PisteOrdonnable): number {
    return (x.disc_number || 1) - (y.disc_number || 1) || (x.track_number ?? 1e4) - (y.track_number ?? 1e4) || comparerNaturel.compare(x.filename, y.filename);
}

/** Par année dans le sens choisi ; les albums sans date restent en fin de liste. */
export function compareYears(a: number | null | undefined, b: number | null | undefined, asc: boolean): number {
    const x = a && a > 0 ? a : null;
    const y = b && b > 0 ? b : null;
    if (x === null || y === null) return x === y ? 0 : x === null ? 1 : -1;
    return asc ? x - y : y - x;
}

/** Un tri retenu (« asc:clé » ou « desc:clé »), ou `null` s'il est illisible. */
export function readSort(valeur: string | null): { key: string; dir: "asc" | "desc" } | null {
    const i = valeur?.indexOf(":") ?? -1;
    if (!valeur || i < 0) return null;
    const dir = valeur.slice(0, i);
    const key = valeur.slice(i + 1);
    return (dir === "asc" || dir === "desc") && key ? { key, dir } : null;
}
