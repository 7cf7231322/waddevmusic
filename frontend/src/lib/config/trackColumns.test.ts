import { describe, expect, it } from "vitest";

import { sortTracks } from "$lib/config/trackColumns";
import type { TrackListRow } from "$lib/types/response/library";

const piste = (id: string, artist: string, album: string, disc: number, track: number): TrackListRow =>
    ({ id, title: "T", artist, album, disc_number: disc, track_number: track, genre: "Rock" }) as unknown as TrackListRow;

describe("tri des morceaux", () => {
    it("à clé égale, l'artiste, l'album, le disque, la piste puis l'id départagent", () => {
        const liste = [
            piste("e", "B", "A", 1, 1),
            piste("d", "A", "B", 1, 1),
            piste("c", "A", "A", 2, 1),
            piste("b", "A", "A", 1, 2),
            piste("a", "A", "A", 1, 1),
        ];
        for (const dir of ["asc", "desc"] as const) {
            expect(sortTracks(liste, "genre", dir).map((t) => t.id)).toEqual(["a", "b", "c", "d", "e"]);
        }
    });
});
