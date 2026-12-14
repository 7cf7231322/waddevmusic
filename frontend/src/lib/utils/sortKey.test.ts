import { describe, expect, it } from "vitest";
import { compareYears, readSort } from "./sortKey";

describe("compareYears", () => {
    it("suit le sens choisi", () => {
        expect([2001, 1983, 1990].sort((a, b) => compareYears(a, b, true))).toEqual([1983, 1990, 2001]);
        expect([2001, 1983, 1990].sort((a, b) => compareYears(a, b, false))).toEqual([2001, 1990, 1983]);
    });
    it("laisse les albums sans date à la fin dans les deux sens", () => {
        const l = [null, 1983, 0, 2001];
        expect([...l].sort((a, b) => compareYears(a, b, true))).toEqual([1983, 2001, null, 0]);
        expect([...l].sort((a, b) => compareYears(a, b, false))).toEqual([2001, 1983, null, 0]);
    });
});

describe("readSort", () => {
    it("relit un tri retenu", () => {
        expect(readSort("asc:album")).toEqual({ key: "album", dir: "asc" });
        expect(readSort("desc:tag:work")).toEqual({ key: "tag:work", dir: "desc" });
    });
    it("écarte une valeur abîmée", () => {
        expect(readSort(null)).toBeNull();
        expect(readSort("year")).toBeNull();
        expect(readSort("up:year")).toBeNull();
        expect(readSort("asc:")).toBeNull();
    });
});
