import { describe, expect, it } from "vitest";

import { commonArtist, moveTracks, windowOrder, yearSpan } from "$lib/utils/albumSplit";
import type { TrackListRow } from "$lib/types/response/library";

const track = (id: string, artist: string, n: number, year: string | null = null) =>
    ({ id, artist, album_artist: null, track_number: n, disc_number: 1, year, filename: `${id}.flac` }) as TrackListRow;

const tracks = [track("u2", "U2", 2, "1983"), track("q1", "Queen", 1, "1977-10-28"), track("u1", "U2", 1, "1983"), track("q2", "Queen", 2, "1977")];
const ids = (list: TrackListRow[]) => list.map((x) => x.id);

describe("fenêtre « Séparer l'album »", () => {
    it("range les titres album par album", () => {
        expect(ids(windowOrder(tracks, [["q1", "q2"], ["u1", "u2"]]))).toEqual(["q1", "q2", "u1", "u2"]);
        // Un titre isolé : l'ordre du disque.
        expect(ids(windowOrder(tracks, [["q1", "q2", "u1"], ["u2"]])).map((x) => x.slice(1))).toEqual(["1", "1", "2", "2"]);
    });

    it("déplace les titres cochés et retire l'album vidé", () => {
        const order = ["q1", "q2", "u1", "u2"];
        const groups = moveTracks([["q1", "q2"], ["u1", "u2"]], new Set(["u1"]), 0, order);
        expect(groups).toEqual([["q1", "q2", "u1"], ["u2"]]);
        expect(moveTracks(groups, new Set(["u2"]), 0, order)).toEqual([order]);
        expect(moveTracks([order], new Set(["u2", "u1"]), null, order)).toEqual([["q1", "q2"], ["u1", "u2"]]);
    });

    it("nomme chaque album d'après ses titres", () => {
        expect(commonArtist([tracks[1], tracks[3]])).toBe("Queen");
        expect(commonArtist(tracks)).toBeNull();
        expect(commonArtist([{ ...tracks[1], album_artist: "Queen; Queen" } as TrackListRow, tracks[3]])).toBe("Queen");
        expect(yearSpan(tracks)).toBe("1977-1983");
        expect(yearSpan([tracks[1], tracks[3]])).toBe("1977");
        expect(yearSpan([track("x", "X", 1)])).toBeNull();
    });
});
