import { describe, expect, it } from "vitest";

import { pipelineMode } from "$lib/utils/audioChain";
import { fileStem } from "$lib/utils/text";
import { fileLabel, filePath, isCueTrack, splitPath } from "$lib/utils/trackPath";
import type { TrackListRow } from "$lib/types/response/library";

describe("chemin d'une piste dans un fichier plus long", () => {
    it("retrouve le fichier d'une piste CUE", () => {
        const path = "S:\\Musique\\Orbite\\Album.flac#cue/3";
        expect(isCueTrack(path)).toBe(true);
        expect(filePath(path)).toBe("S:\\Musique\\Orbite\\Album.flac");
        expect(splitPath(path)).toEqual({ dossier: "S:\\Musique\\Orbite\\", fichier: "Album.flac" });
        expect(fileLabel(path)).toBe("Album.flac [03]");
        expect(fileStem("/m/Album.flac#cue/12")).toBe("Album");
    });

    it("retrouve l'image d'une piste SACD", () => {
        expect(splitPath("/m/Disque.iso#sacd:stereo/3")).toEqual({ dossier: "/m/", fichier: "Disque.iso" });
        expect(fileLabel("/m/Disque.iso#sacd:stereo/3")).toBe("Disque.iso [stereo/3]");
    });

    it("laisse les vrais fichiers tranquilles", () => {
        for (const path of ["/m/a.flac", "/m/a#cue/b.flac", "/m/a.flac#cue/3a", ""]) {
            expect(isCueTrack(path)).toBe(false);
            expect(filePath(path)).toBe(path);
        }
        expect(isCueTrack(null)).toBe(false);
    });

    it("annonce le passage converti, même dans un format que le navigateur lit", () => {
        const row = (path: string, audio_format: string) => ({ path, audio_format, extension: "opus", bits_per_sample: null }) as TrackListRow;
        expect(pipelineMode(row("/m/a.opus", "OPUS"))).toBe("shared");
        expect(pipelineMode(row("/m/a.opus#cue/1", "OPUS"))).toBe("cue");
        expect(pipelineMode(row("/m/a.dsf#cue/1", "DSF"))).toBe("dsd");
    });
});
