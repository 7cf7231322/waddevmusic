import { describe, expect, it } from "vitest";

import { shuffledQueue, unshuffledQueue } from "$lib/utils/queueOrder";

const list = (paths: string) => paths.split("").map((path) => ({ path }));
const paths = (queue: { path: string }[]) => queue.map((t) => t.path).join("");

describe("file en lecture aléatoire", () => {
    it("garde chaque titre une fois, celui en cours en tête", () => {
        const mixed = shuffledQueue(list("abcdefgh"), 3);
        expect(mixed[0].path).toBe("d");
        expect(paths(mixed).split("").sort().join("")).toBe("abcdefgh");
    });

    it("sans titre en cours, mélange tout", () => {
        expect(shuffledQueue(list("abc"), -1)).toHaveLength(3);
        expect(shuffledQueue([], -1)).toEqual([]);
    });

    it("rend l'ordre d'origine, sans les titres retirés, les ajouts à la fin", () => {
        const back = unshuffledQueue(list("abcde"), list("dbzae"), 0);
        expect(paths(back.queue)).toBe("abdez");
        expect(back.index).toBe(2);
    });

    it("ne perd pas un titre présent deux fois", () => {
        const back = unshuffledQueue(list("aba"), list("aab"), 1);
        expect(paths(back.queue)).toBe("aba");
        expect(back.index).toBe(2);
    });

    it("laisse l'index à -1 sans titre en cours", () => {
        expect(unshuffledQueue(list("ab"), list("ba"), -1).index).toBe(-1);
    });
});
