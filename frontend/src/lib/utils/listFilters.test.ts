import { describe, expect, it } from "vitest";

import {
    artistMatches, comboMatches, countFilters, filtersQuery, genreCounts, matchesGenres, matchesYear, NO_FILTERS, readListFilters, trackMatches,
    writeListFilters, type ListFilters,
} from "$lib/utils/listFilters";
import type { AlbumListRow, ArtistCombo, TrackCombo, TrackListRow } from "$lib/types/response/library";

const f = (x: Partial<ListFilters>): ListFilters => ({ ...NO_FILTERS, ...x });

describe("adresse des filtres", () => {
    it("relit ce qu'elle écrit, genres séparés par « | »", () => {
        const filtres = f({ genres: ["Rock, Pop", "Jazz"], decades: [0, 1990], tiers: ["cd"], formats: ["FLAC"], min: 3, flags: ["no_cover"] });
        const q = filtersQuery(filtres);
        expect(readListFilters(new URLSearchParams(q.slice(1)))).toEqual(filtres);
        expect(filtersQuery(NO_FILTERS)).toBe("");
        expect(countFilters(filtres)).toBe(8);
    });

    it("ignore les valeurs inconnues", () => {
        const r = readListFilters(new URLSearchParams("decades=1995,abc,1980&tiers=cd,nope&formats=M P3,flac&min=-2&flags=x,favorites"));
        expect(r).toEqual(f({ decades: [1980], tiers: ["cd"], formats: ["FLAC"], flags: ["favorites"] }));
    });

    it("comprend les anciens liens", () => {
        expect(readListFilters(new URLSearchParams("genre=__sans__&annee=1990s&quality=hires&missing_cover=1")))
            .toEqual(f({ decades: [1990], tiers: ["hires"], flags: ["untagged", "no_cover"] }));
        expect(readListFilters(new URLSearchParams("genre=Rock&annee=1991")).years).toEqual([1991]);
        // L'ancien interrupteur « Compilations seulement » devient un type.
        expect(readListFilters(new URLSearchParams("flags=compilations&types=ep,x"))).toEqual(f({ types: ["ep", "compilation"] }));
    });

    it("efface les anciennes clés, sauf demande", () => {
        const p = new URLSearchParams("annee=1991&mode=x");
        expect(writeListFilters(new URLSearchParams(p), f({ genres: ["Rock"] })).toString()).toBe("mode=x&genres=Rock");
        expect(writeListFilters(new URLSearchParams(p), f({}), true).get("annee")).toBe("1991");
    });
});

describe("tests des filtres", () => {
    it("genres sans la casse, et « sans genre »", () => {
        expect(matchesGenres(" rock ", f({ genres: ["Rock"] }))).toBe(true);
        expect(matchesGenres(null, f({ genres: ["Rock"] }))).toBe(false);
        expect(matchesGenres("", f({ flags: ["untagged"] }))).toBe(true);
        expect(matchesGenres("Rock", f({ flags: ["untagged"] }))).toBe(false);
    });

    it("une combinaison de titres passe chaque filtre choisi", () => {
        const c: TrackCombo = { genre: "Rock", decade: 1990, tier: "cd", format: "FLAC", favorite: true, no_cover: false, tracks: 4 };
        expect(comboMatches(c, f({ decades: [1980, 1990], tiers: ["cd"] }))).toBe(true);
        expect(comboMatches(c, f({ formats: ["MP3"] }))).toBe(false);
        expect(comboMatches(c, f({ flags: ["favorites"] }))).toBe(true);
        expect(comboMatches(c, f({ flags: ["no_cover"] }))).toBe(false);
    });

    it("un artiste : taille, portrait, puis un de ses titres", () => {
        const a = { total_albums: 2, thumbnail_path: null };
        const combos: ArtistCombo[] = [[0, 1990, "cd", "FLAC", 3], [null, 2000, "high", "MP3", 1]];
        const avec = { list: combos, genres: ["Rock"] };
        expect(artistMatches(a, f({ min: 3 }), avec)).toBe(false);
        expect(artistMatches(a, f({ min: 3 }), avec, true)).toBe(true);
        expect(artistMatches({ ...a, total_albums: 0 }, f({}))).toBe(true);
        expect(artistMatches({ ...a, thumbnail_path: "x" }, f({ flags: ["no_portrait"] }))).toBe(false);
        expect(artistMatches(a, f({ genres: ["rock"], decades: [1990] }), avec)).toBe(true);
        // Les deux filtres doivent tenir sur un même titre.
        expect(artistMatches(a, f({ genres: ["rock"], decades: [2000] }), avec)).toBe(false);
        expect(artistMatches(a, f({ flags: ["untagged"] }), avec)).toBe(true);
        // Sans combinaisons (compositeurs), les filtres de titres sont ignorés.
        expect(artistMatches(a, f({ genres: ["Jazz"] }))).toBe(true);
    });

    it("compte les genres par orthographe la plus fréquente, avec des poids", () => {
        expect(genreCounts(["rock", "Rock", "Rock", "Jazz", null])).toEqual([{ key: "Rock", count: 3 }, { key: "Jazz", count: 1 }]);
        expect(genreCounts(["rock", "Rock"], [5, 1])).toEqual([{ key: "rock", count: 6 }]);
    });
});

describe("années et titres des fiches", () => {
    it("plusieurs années dans l'adresse, les plus récentes d'abord", () => {
        const r = readListFilters(new URLSearchParams("year=1991,2004,abc,1991"));
        expect(r.years).toEqual([2004, 1991]);
        expect(readListFilters(new URLSearchParams(filtersQuery(r).slice(1))).years).toEqual([2004, 1991]);
    });

    it("décennies et années : l'une ou l'autre suffit", () => {
        const filtres = f({ decades: [1990], years: [2004] });
        expect(matchesYear(1994, filtres)).toBe(true);
        expect(matchesYear(2004, filtres)).toBe(true);
        expect(matchesYear(2005, filtres)).toBe(false);
        expect(matchesYear(null, filtres)).toBe(false);
    });

    it("un titre prend l'année et la pochette de son album, sinon les siennes", () => {
        const x = { genre: "Rock", year: "1994-03-01", audio_format: "FLAC", thumbnail_path: null, favorite: false } as TrackListRow;
        const album = { year: 2001, cover_url: "c.jpg" } as AlbumListRow;
        expect(trackMatches(x, f({ years: [1994] }), undefined)).toBe(true);
        expect(trackMatches(x, f({ years: [1994] }), album)).toBe(false);
        expect(trackMatches(x, f({ flags: ["no_cover"] }), undefined)).toBe(true);
        expect(trackMatches(x, f({ flags: ["no_cover"] }), album)).toBe(false);
        expect(trackMatches(x, f({ flags: ["favorites"] }), undefined)).toBe(false);
        expect(trackMatches({ ...x, favorite: true }, f({ flags: ["favorites"] }), undefined)).toBe(true);
    });
});
