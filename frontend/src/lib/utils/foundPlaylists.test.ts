import { describe, expect, it } from "vitest";

import { importChoice, importTotals, offered } from "$lib/utils/foundPlaylists";
import type { FoundList } from "$lib/types/response/playlist";

const list = (id: number, found: number, refused = false): FoundList => ({ id, name: `Liste ${id}`, file: `${id}.m3u`, total: 10, found, covers: [], refused });
const lists = [list(1, 10), list(2, 4), list(3, 0), list(4, 7, true)];

describe("playlists trouvées pendant l'analyse", () => {
    it("coche les listes utiles, sauf celles déjà laissées de côté", () => {
        expect(offered(lists)).toEqual([1, 2]);
    });

    it("envoie les choix sans toucher aux listes sans titre", () => {
        expect(importChoice(lists, new Set([2, 3]))).toEqual({ chosen: [2], refused: [1, 4] });
    });

    it("additionne les titres de toutes les playlists créées", () => {
        const imported = [{ name: "A", playlist_id: 1, added: 3, missing: 1 }, { name: "B", playlist_id: 2, added: 5, missing: 0 }];
        expect(importTotals(imported)).toEqual({ added: 8, missing: 1 });
    });
});
