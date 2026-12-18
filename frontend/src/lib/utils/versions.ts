// Albums présents en plusieurs qualités : le serveur rapproche les fichiers titre par titre,
// l'interface choisit lequel montrer et lire. Mêmes règles que le client de bureau.
import { khz, dsdLabel } from "$lib/utils/quality";
import type { AlbumGroup, AlbumListRow, AlbumOffer, AlbumVersionsData, Sound, SongVersions, Tone, TrackListRow, VersionBadge, VersionFile } from "$lib/types/response/library";

export type VersionPolicy = "best" | "cd" | "light";
type Translate = (key: string, vars?: Record<string, string | number>) => string;

/** La pastille de qualité d'une ligne : `several` ouvre le choix, `kept` la montre sans survol. */
export type VersionMark = { sound: Sound; several: boolean; kept: boolean };

export const readPolicy = (raw: string): VersionPolicy => (raw === "cd" || raw === "light" ? raw : "best");

// ─── Le son d'un fichier ───

const LOSSLESS = new Set(["FLAC", "ALAC", "WAV", "AIFF", "AIF", "APE", "WV", "WAVPACK", "TTA"]);

export const toneOf = (s: Sound): Tone => (s.rank === 6 ? "dsd" : s.rank === 5 ? "hires" : s.rank === 4 ? "lossless" : "lossy");
const isLossy = (s: Sound) => s.rank <= 3;

/** Le son d'un titre, comme le serveur le lit ; `null` si son format est inconnu. */
export function soundOf(x: Pick<TrackListRow, "audio_format" | "bits_per_sample" | "sample_rate" | "bitrate">): Sound | null {
    const format = (x.audio_format ?? "").trim().toUpperCase();
    const [bits, rate, kbps] = [x.bits_per_sample ?? 0, x.sample_rate ?? 0, x.bitrate ?? 0];
    if (!format) return null;
    if (bits === 1 || format === "DSF" || format === "DFF") return { rank: 6, format, bits: 1, rate, kbps };
    if (LOSSLESS.has(format)) return { rank: bits > 16 || rate > 48_000 ? 5 : 4, format, bits, rate, kbps };
    return kbps > 0 ? { rank: kbps >= 224 ? 3 : 2, format, bits: 0, rate: 0, kbps } : null;
}

export const soundKey = (s: Sound) => (isLossy(s) ? s.format : `${s.rank}|${s.format}|${s.bits}|${s.rate}`);

const localKhz = (rate: number, lang: string) => (rate / 1000).toLocaleString(lang, { maximumFractionDigits: 1, useGrouping: false });

/** « HR », « CD », « MP3 ». */
export const soundPlate = (s: Sound) => (isLossy(s) ? s.format : s.rank === 6 ? "DSD" : s.rank === 5 ? "HR" : "CD");
/** « Hi-Res », « Qualité CD », « MP3 ». */
export const soundName = (s: Sound, t: Translate) =>
    isLossy(s) ? s.format : t(s.rank === 6 ? "quality_view.tier_dsd" : s.rank === 5 ? "quality_view.tier_hires" : "quality_view.tier_cd");
/** « 24/96 », « DSD64 », « 320 kb/s ». */
export const soundShort = (s: Sound) => (s.rank === 6 ? dsdLabel(s.rate) : isLossy(s) ? `${s.kbps} kb/s` : `${s.bits}/${khz(s.rate)}`);
/** « FLAC 24 bits / 96 kHz », « DSF DSD64 », « 320 kb/s ». */
export const soundDetail = (s: Sound, t: Translate, lang: string) =>
    s.rank === 6 ? `${s.format} ${dsdLabel(s.rate)}` : isLossy(s) ? soundShort(s) : `${s.format} ${t("versions.depth", { b: s.bits, k: localKhz(s.rate, lang) })}`;

/** Les mini badges d'un album ; deux du même nom (« Hi-Res ») disent leur résolution. */
export function offerBadges(offers: AlbumOffer[]): VersionBadge[] {
    const name = (s: Sound) => (s.rank === 5 ? "Hi-Res" : soundPlate(s));
    return offers.map(({ sound }) => {
        const twice = offers.filter((o) => name(o.sound) === name(sound)).length > 1;
        const alike = offers.filter((o) => soundShort(o.sound) === soundShort(sound)).length > 1;
        return { tone: toneOf(sound), text: !twice ? name(sound) : alike ? sound.format : soundShort(sound) };
    });
}

// ─── Le fichier à lire ───

/** Le rang à lire parmi ces (son, poids), le meilleur son d'abord. */
function preferred(policy: VersionPolicy, list: { sound: Sound; size: number }[]): number {
    const lightest = () => list.reduce((best, x, i) => (x.size < list[best].size ? i : best), 0);
    if (policy === "best") return 0;
    if (policy === "light") return lightest();
    const cd = list.findIndex((x) => x.sound.rank <= 4);
    return cd < 0 ? lightest() : cd;
}

export class AlbumVersions {
    readonly albums: AlbumGroup[];
    readonly songs: SongVersions[];
    readonly policy: VersionPolicy;
    private readonly byAlbum = new Map<string, number>();
    private readonly byPath = new Map<string, number>();

    constructor(data: AlbumVersionsData = { albums: [], songs: [] }, policy: VersionPolicy = "best") {
        this.albums = data.albums;
        this.songs = data.songs;
        this.policy = policy;
        this.albums.forEach((g, i) => g.cards.forEach((c) => this.byAlbum.set(c, i)));
        this.songs.forEach((s, i) => s.files.forEach((f) => this.byPath.set(f.path, i)));
    }

    /** Le titre de ce fichier, s'il existe en plusieurs qualités. */
    song(path: string | null | undefined): SongVersions | null {
        const i = path == null ? undefined : this.byPath.get(path);
        return i === undefined ? null : this.songs[i];
    }

    album(id: string | null | undefined): AlbumGroup | null {
        const i = id == null ? undefined : this.byAlbum.get(id);
        return i === undefined ? null : this.albums[i];
    }

    /** La fiche qui représente cet album, et toutes celles réunies avec lui. */
    mainOf = (id: string) => this.album(id)?.main ?? id;
    cardsOf = (id: string) => this.album(id)?.cards ?? [id];
    /** Les fichiers du même titre (identifiants), celui-ci compris. */
    twins = (id: string) => this.songs.find((s) => s.files.some((f) => f.id === id))?.files.map((f) => f.id) ?? [id];
    /** Les chemins du même titre, celui-ci compris. */
    pathsOf = (path: string) => this.song(path)?.files.map((f) => f.path) ?? [path];

    sameSong(a: string | null | undefined, b: string | null | undefined): boolean {
        if (a == null || b == null) return false;
        return a === b || (this.byPath.has(a) && this.byPath.get(a) === this.byPath.get(b));
    }

    /** La qualité lue pour l'album : la sienne, sinon la préférée. */
    current(group: AlbumGroup): AlbumOffer | null {
        // Par titre : un album plus complet dans une qualité n'y paraît pas plus lourd.
        const list = group.offers.map((o) => ({ sound: o.sound, size: o.size / Math.max(1, o.tracks) }));
        return group.offers.find((o) => o.key === group.choice) ?? group.offers[preferred(this.policy, list)] ?? null;
    }

    private choose(song: SongVersions, present: (f: VersionFile) => boolean): VersionFile | null {
        const files = song.files.filter(present);
        const wanted = this.current(this.albums[song.album])?.key;
        return files.find((f) => f.picked) ?? files.find((f) => f.key === wanted) ?? files[preferred(this.policy, files)] ?? null;
    }

    /** Le fichier lu pour ce titre. */
    chosen(path: string): VersionFile | null {
        const song = this.song(path);
        return song && this.choose(song, () => true);
    }

    /** Chaque titre une fois, dans la qualité à lire ; la note vaut pour toutes. */
    shown(tracks: TrackListRow[]): TrackListRow[] {
        if (!this.songs.length) return tracks;
        const present = new Map<number, TrackListRow[]>();
        for (const x of tracks) {
            const i = this.byPath.get(x.path);
            if (i !== undefined) present.set(i, [...(present.get(i) ?? []), x]);
        }
        const kept = new Map<string, number | null>();
        for (const [i, rows] of present) {
            const file = this.choose(this.songs[i], (f) => rows.some((x) => x.path === f.path));
            if (file) kept.set(file.path, rows.find((x) => x.rating != null)?.rating ?? null);
        }
        return tracks
            .filter((x) => !this.byPath.has(x.path) || kept.has(x.path))
            .map((x) => {
                const main = x.album_id == null ? x.album_id : this.mainOf(x.album_id);
                const rating = x.rating ?? kept.get(x.path) ?? null;
                return main === x.album_id && rating === x.rating ? x : { ...x, album_id: main, rating };
            });
    }

    /** Les mêmes titres, rattachés à la fiche qui représente leur album. */
    onMain(tracks: TrackListRow[]): TrackListRow[] {
        if (!this.albums.some((g) => g.cards.length > 1)) return tracks;
        return tracks.map((x) => (x.album_id && this.mainOf(x.album_id) !== x.album_id ? { ...x, album_id: this.mainOf(x.album_id) } : x));
    }

    /** Une fiche par album, avec ses qualités. */
    groupAlbums(albums: AlbumListRow[]): AlbumListRow[] {
        if (!this.albums.length) return albums;
        const listed = new Map(albums.map((a) => [a.id, a]));
        return albums.flatMap((a) => {
            const g = this.album(a.id);
            if (!g || (g.main !== a.id && !listed.has(g.main))) return [a];
            if (g.main !== a.id) return [];
            const cards = [a, ...g.cards.filter((c) => c !== a.id).flatMap((c) => listed.get(c) ?? [])];
            const best = (of: (x: AlbumListRow) => number | null) => Math.max(...cards.map((c) => of(c) ?? 0)) || null;
            const first = <T,>(of: (x: AlbumListRow) => T | null) => cards.map(of).find((v) => v != null) ?? null;
            return [{
                ...a,
                total_tracks: g.songs,
                total_duration: g.duration,
                versions: offerBadges(g.offers),
                max_bits: best((x) => x.max_bits),
                max_sample_rate: best((x) => x.max_sample_rate),
                year: first((x) => x.year),
                genre: first((x) => x.genre),
                cover_url: first((x) => x.cover_url),
                created_at: cards.map((c) => c.created_at).sort().at(-1) ?? a.created_at,
                participation: cards.every((c) => c.participation),
                qualities: cards.map((c) => c.qualities ?? "").filter(Boolean).join(";"),
            }];
        });
    }

    /** La pastille de qualité d'une ligne de cet album. */
    mark(x: TrackListRow): VersionMark | null {
        const group = this.album(x.album_id);
        const sound = group && soundOf(x);
        if (!group || !sound) return null;
        const offer = this.current(group);
        const differs = !!offer && offer.key !== soundKey(sound);
        const several = !!this.song(x.path);
        return several || differs ? { sound, several, kept: differs } : null;
    }

    // ─── Choix ───

    /** Les mêmes données, l'album dans cette qualité ; les choix faits titre par titre s'effacent. */
    withAlbum(group: AlbumGroup, key: string): AlbumVersionsData {
        const album = this.albums.indexOf(group);
        return {
            albums: this.albums.map((g) => (g === group ? { ...g, choice: key } : g)),
            songs: this.songs.map((s) => (s.album === album ? { ...s, files: s.files.map((f) => ({ ...f, picked: false })) } : s)),
        };
    }

    /** Les mêmes données, ce fichier pour le titre ; aucun choix retenu si c'est déjà celui de l'album. */
    withSong(song: SongVersions, file: VersionFile): { data: AlbumVersionsData; picked: string | null } {
        const bare = { ...song, files: song.files.map((f) => ({ ...f, picked: false })) };
        const picked = this.choose(bare, () => true)?.id === file.id ? null : file.id;
        const next = { ...bare, files: bare.files.map((f) => ({ ...f, picked: f.id === picked })) };
        return { data: { albums: this.albums, songs: this.songs.map((s) => (s === song ? next : s)) }, picked };
    }
}
