/**
 * Grilles à remplissage : autant de colonnes que la largeur en loge, chacune d'au moins
 * `min` px (écart `gap` entre elles), et jamais moins de `floor`. Sur un grand écran, une
 * grille montre ainsi plus d'éléments au lieu de les grossir ; l'appelant charge autant
 * d'éléments que de colonnes pour remplir des lignes entières.
 */
export function fitColumns(width: number, min: number, gap: number, floor = 1): number {
    if (width <= 0) return floor;
    return Math.max(floor, Math.floor((width + gap) / (min + gap)));
}

/** `grid-template-columns` de `columns` colonnes égales. */
export function gridColumns(columns: number): string {
    return `repeat(${columns}, minmax(0, 1fr))`;
}

/** Largeur de contenu dès laquelle les listes de titres passent à trois colonnes (#25). */
export const WIDE_CONTENT = 1700;
/** Largeur de contenu sous laquelle elles tiennent sur une seule colonne. */
export const NARROW_CONTENT = 900;

/** Colonnes d'une liste de titres selon sa largeur ; deux tant qu'elle n'est pas mesurée. */
export function trackColumns(width: number): number {
    if (width <= 0) return 2;
    if (width < NARROW_CONTENT) return 1;
    return width >= WIDE_CONTENT ? 3 : 2;
}

/**
 * Répartit `items` en `n` colonnes lues de haut en bas, les premières les plus longues ;
 * toujours `n` colonnes, pour des largeurs égales d'un groupe à l'autre (comme le bureau).
 */
export function splitColumns<T>(items: readonly T[], n: number): T[][] {
    const count = Math.max(1, Math.floor(n));
    const base = Math.floor(items.length / count);
    const extra = items.length % count;
    const columns: T[][] = [];
    let start = 0;
    for (let c = 0; c < count; c++) {
        const size = base + (c < extra ? 1 : 0);
        columns.push(items.slice(start, start + size));
        start += size;
    }
    return columns;
}
