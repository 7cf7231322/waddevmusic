import { describe, expect, it } from "vitest";

import type { AlbumListRow, AlbumVersionsData, Sound, TrackListRow, VersionFile } from "$lib/types/response/library";
import { AlbumVersions, offerBadges, readPolicy, soundDetail, soundKey, soundOf, soundPlate, soundShort } from "$lib/utils/versions";

const HIRES: Sound = { rank: 5, format: "FLAC", bits: 24, rate: 96_000, kbps: 3000 };
const CD: Sound = { rank: 4, format: "FLAC", bits: 16, rate: 44_100, kbps: 900 };
const DSD: Sound = { rank: 6, format: "DSF", bits: 1, rate: 2_822_400, kbps: 5645 };
const MP3: Sound = { rank: 3, format: "MP3", bits: 0, rate: 0, kbps: 320 };

const id = (album: string, n: number, s: Sound) => `${album}-${n}-${s.format}${s.bits}`;
const file = (album: string, n: number, sound: Sound, size: number): VersionFile => ({
    id: id(album, n, sound), path: `/${id(album, n, sound)}`, album_id: album, key: soundKey(sound), sound, duration: 200, size, picked: false,
});
function track(album: string, n: number, s: Sound, rating: number | null = null): TrackListRow {
    return {
        id: id(album, n, s), path: `/${id(album, n, s)}`, album_id: album, title: `Titre ${n}`, rating,
        audio_format: s.format, bits_per_sample: s.bits || null, sample_rate: s.rate || 44_100, bitrate: s.kbps,
    } as TrackListRow;
}

/** « In Utero » : la fiche `hd` (24/96) et la fiche `cd`, trois titres communs ; `cd` en a un quatrième. */
function data(): AlbumVersionsData {
    return {
        albums: [{
            main: "hd", cards: ["hd", "cd"], songs: 4, duration: 800, choice: null,
            offers: [{ key: soundKey(HIRES), sound: HIRES, tracks: 3, size: 300 }, { key: soundKey(CD), sound: CD, tracks: 4, size: 120 }],
        }],
        songs: [1, 2, 3].map((n) => ({ album: 0, files: [file("hd", n, HIRES, 100), file("cd", n, CD, 30)] })),
    };
}
const tracks = [1, 2, 3].map((n) => track("hd", n, HIRES)).concat([1, 2, 3, 4].map((n) => track("cd", n, CD)));
const paths = (rows: TrackListRow[]) => rows.map((x) => x.path);

const t = (key: string, vars: Record<string, string | number> = {}) => (key === "versions.depth" ? `${vars.b} bits / ${vars.k} kHz` : key);

describe("son d'un titre", () => {
    it("mêmes rangs et mêmes clés que le serveur", () => {
        expect(soundKey(soundOf(track("a", 1, HIRES))!)).toBe("5|FLAC|24|96000");
        expect(soundKey(soundOf(track("a", 1, DSD))!)).toBe("6|DSF|1|2822400");
        expect(soundKey(soundOf(track("a", 1, MP3))!)).toBe("MP3");
        expect(soundOf({ audio_format: null, bits_per_sample: null, sample_rate: null, bitrate: null })).toBeNull();
        expect(soundOf({ audio_format: "AAC", bits_per_sample: null, sample_rate: 44_100, bitrate: 0 })).toBeNull();
    });

    it("libellés", () => {
        expect([HIRES, CD, DSD, MP3].map(soundPlate)).toEqual(["HR", "CD", "DSD", "MP3"]);
        expect([HIRES, CD, DSD, MP3].map(soundShort)).toEqual(["24/96", "16/44.1", "DSD64", "320 kb/s"]);
        expect(soundDetail(CD, t, "fr")).toBe("FLAC 16 bits / 44,1 kHz");
        expect(soundDetail(DSD, t, "fr")).toBe("DSF DSD64");
    });

    it("deux badges du même nom disent leur résolution", () => {
        const offer = (sound: Sound) => ({ key: soundKey(sound), sound, tracks: 1, size: 1 });
        expect(offerBadges([offer(HIRES), offer(CD)])).toEqual([{ tone: "hires", text: "Hi-Res" }, { tone: "lossless", text: "CD" }]);
        expect(offerBadges([offer({ ...HIRES, rate: 192_000 }), offer(HIRES), offer(CD)]).map((b) => b.text)).toEqual(["24/192", "24/96", "CD"]);
    });
});

describe("titres d'un album en plusieurs qualités", () => {
    it("une ligne par titre, la meilleure par défaut, rattachée à la fiche réunie", () => {
        const shown = new AlbumVersions(data()).shown(tracks);
        expect(paths(shown)).toEqual(["/hd-1-FLAC24", "/hd-2-FLAC24", "/hd-3-FLAC24", "/cd-4-FLAC16"]);
        expect(shown.every((x) => x.album_id === "hd")).toBe(true);
    });

    it("qualité préférée : au plus CD, ou la plus légère", () => {
        expect(paths(new AlbumVersions(data(), "cd").shown(tracks))[0]).toBe("/cd-1-FLAC16");
        expect(paths(new AlbumVersions(data(), "light").shown(tracks))[0]).toBe("/cd-1-FLAC16");
        // Rien au niveau du CD : le plus léger de ce qui reste.
        const hires = data();
        hires.albums[0].offers[1].sound = { ...HIRES, rate: 48_000 };
        expect(new AlbumVersions(hires, "cd").current(hires.albums[0])?.key).toBe(soundKey(CD));
        expect([readPolicy("cd"), readPolicy("?")]).toEqual(["cd", "best"]);
    });

    it("le choix de l'album l'emporte sur la préférence et efface ceux des titres", () => {
        const v = new AlbumVersions(data());
        const picked = new AlbumVersions(v.withSong(v.songs[0], v.songs[0].files[1]).data);
        expect(paths(picked.shown(tracks)).slice(0, 2)).toEqual(["/hd-2-FLAC24", "/hd-3-FLAC24"]);
        expect(picked.chosen("/hd-1-FLAC24")?.path).toBe("/cd-1-FLAC16");
        const album = new AlbumVersions(picked.withAlbum(picked.albums[0], soundKey(CD)));
        expect(album.chosen("/hd-2-FLAC24")?.path).toBe("/cd-2-FLAC16");
        expect(album.songs.flatMap((s) => s.files).some((f) => f.picked)).toBe(false);
    });

    it("revenir à la qualité de l'album ne retient aucun choix", () => {
        const v = new AlbumVersions(data());
        const { data: next, picked } = v.withSong(v.songs[0], v.songs[0].files[1]);
        expect(picked).toBe("cd-1-FLAC16");
        const again = new AlbumVersions(next);
        expect(again.withSong(again.songs[0], again.songs[0].files[0]).picked).toBeNull();
    });

    it("une liste partielle garde le fichier qu'elle a ; la note vaut pour tous", () => {
        const v = new AlbumVersions(data());
        expect(paths(v.shown([track("cd", 1, CD)]))).toEqual(["/cd-1-FLAC16"]);
        expect(v.shown([track("hd", 1, HIRES), track("cd", 1, CD, 4)])[0].rating).toBe(4);
        expect(v.twins("cd-2-FLAC16")).toEqual(["hd-2-FLAC24", "cd-2-FLAC16"]);
        expect(v.sameSong("/hd-1-FLAC24", "/cd-1-FLAC16")).toBe(true);
        expect(v.sameSong("/hd-1-FLAC24", "/cd-2-FLAC16")).toBe(false);
    });

    it("pastille : au survol si le titre suit l'album, toujours s'il s'en écarte, plaque s'il n'a que cette qualité", () => {
        const v = new AlbumVersions(data());
        const mark = (x: TrackListRow) => { const m = v.mark(x)!; return [m.several, m.kept]; };
        expect(mark(track("hd", 1, HIRES))).toEqual([true, false]);
        expect(mark(track("hd", 1, CD))).toEqual([false, true]);
        expect(mark(track("cd", 1, CD))).toEqual([true, true]);
        expect(mark(track("cd", 4, CD))).toEqual([false, true]);
        expect(v.mark(track("autre", 1, CD))).toBeNull();
    });
});

describe("liste des albums", () => {
    const card = (album: string, q: Partial<AlbumListRow> = {}) => ({
        id: album, library_id: 1, title: "In Utero", album_type: "album", artist_id: "n", artist: "Nirvana", year: null, genre: null, cover_url: null,
        total_tracks: 3, total_duration: 600, participation: false, max_bits: 16, max_sample_rate: 44_100, created_at: "2026-01-01", ...q,
    }) as AlbumListRow;

    it("une seule fiche : titres comptés une fois, badges, qualités de toutes", () => {
        const list = [card("cd", { year: 1993, qualities: "4|FLAC|16|44100|900|4" }), card("autre"), card("hd", { max_bits: 24, max_sample_rate: 96_000, qualities: "5|FLAC|24|96000|3000|3" })];
        const [autre, hd] = new AlbumVersions(data()).groupAlbums(list);
        expect(autre).toBe(list[1]);
        expect(hd).toMatchObject({ id: "hd", total_tracks: 4, total_duration: 800, year: 1993, max_bits: 24, qualities: "5|FLAC|24|96000|3000|3;4|FLAC|16|44100|900|4" });
        expect(hd.versions?.map((b) => b.text)).toEqual(["Hi-Res", "CD"]);
    });

    it("sans la fiche principale dans la liste, l'autre reste ; sans rien à réunir, la liste est rendue telle quelle", () => {
        const list = [card("cd")];
        expect(new AlbumVersions(data()).groupAlbums(list)).toEqual(list);
        expect(new AlbumVersions().groupAlbums(list)).toBe(list);
    });
});
