import { describe, expect, it } from "vitest";

import { fitColumns, gridColumns, splitColumns, trackColumns } from "$lib/utils/grid";

describe("fitColumns", () => {
    it("autant de colonnes que la largeur en loge", () => {
        // (1000 + 16) / (200 + 16) = 4,7
        expect(fitColumns(1000, 200, 16)).toBe(4);
        // pile 5 colonnes : 5 × 200 + 4 × 16 = 1064
        expect(fitColumns(1064, 200, 16)).toBe(5);
        expect(fitColumns(1063, 200, 16)).toBe(4);
    });

    it("jamais moins que le plancher", () => {
        expect(fitColumns(100, 200, 16)).toBe(1);
        expect(fitColumns(100, 200, 16, 2)).toBe(2);
    });

    it("largeur nulle ou négative (pas encore mesurée) : le plancher", () => {
        expect(fitColumns(0, 200, 16, 3)).toBe(3);
        expect(fitColumns(-10, 200, 16)).toBe(1);
    });
});

describe("gridColumns", () => {
    it("colonnes égales", () => {
        expect(gridColumns(3)).toBe("repeat(3, minmax(0, 1fr))");
    });
});

describe("trackColumns", () => {
    it("deux colonnes, trois en très grand écran, une quand la place manque", () => {
        expect(trackColumns(1200)).toBe(2);
        expect(trackColumns(1699)).toBe(2);
        expect(trackColumns(1700)).toBe(3);
        expect(trackColumns(2400)).toBe(3);
        expect(trackColumns(900)).toBe(2);
        expect(trackColumns(899)).toBe(1);
    });

    it("pas encore mesurée : deux colonnes", () => {
        expect(trackColumns(0)).toBe(2);
    });
});

describe("splitColumns", () => {
    it("colonnes lues de haut en bas, les premières les plus longues", () => {
        expect(splitColumns([1, 2, 3, 4, 5, 6, 7], 3)).toEqual([[1, 2, 3], [4, 5], [6, 7]]);
        expect(splitColumns([1, 2, 3, 4], 3)).toEqual([[1, 2], [3], [4]]);
        expect(splitColumns([1, 2, 3, 4, 5], 2)).toEqual([[1, 2, 3], [4, 5]]);
    });

    it("toujours le nombre de colonnes demandé, même vides", () => {
        expect(splitColumns([1], 3)).toEqual([[1], [], []]);
        expect(splitColumns([], 2)).toEqual([[], []]);
    });

    it("une seule colonne garde l'ordre", () => {
        expect(splitColumns([1, 2, 3], 1)).toEqual([[1, 2, 3]]);
        expect(splitColumns([1, 2], 0)).toEqual([[1, 2]]);
    });
});
