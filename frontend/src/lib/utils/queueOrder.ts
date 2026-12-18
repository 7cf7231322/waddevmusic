// Ordre de la file en lecture aléatoire : mélangée pour de bon (« À suivre » montre ce qui
// va passer, « Précédent » revient au titre écouté), l'ordre d'origine rendu à la sortie.

type Item = { path: string };

/** La file mélangée, le titre `keep` en tête. */
export function shuffledQueue<T>(queue: T[], keep: number): T[] {
    const first = queue.slice(keep, keep + 1);
    const others = queue.filter((_, i) => i !== keep);
    for (let i = others.length - 1; i > 0; i--) {
        const j = Math.floor(Math.random() * (i + 1));
        [others[i], others[j]] = [others[j], others[i]];
    }
    return [...first, ...others];
}

/**
 * L'ordre d'avant l'aléatoire, pour les titres encore dans la file ; ceux ajoutés depuis
 * suivent. `index` : la place du titre en cours, une fois la file remise en ordre.
 */
export function unshuffledQueue<T extends Item>(original: T[], queue: T[], index: number): { queue: T[]; index: number } {
    const byPath = new Map<string, number[]>();
    queue.forEach((t, i) => byPath.set(t.path, [...(byPath.get(t.path) ?? []), i]));
    const order = original.map((t) => byPath.get(t.path)?.shift()).filter((i): i is number => i !== undefined);
    const kept = new Set(order);
    queue.forEach((_, i) => kept.has(i) || order.push(i));
    return { queue: order.map((i) => queue[i]), index: order.indexOf(index) };
}
