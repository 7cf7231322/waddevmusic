// Chemin d'un morceau : un fichier, ou une piste dans un fichier plus long, image SACD
// (`Album.iso#sacd:stereo/3`) ou feuille CUE (`Album.flac#cue/3`).

const CUE = /^(.+)#cue\/(\d+)$/;
const SACD = /^(.+\.iso)#sacd:(\w+\/\d+)$/i;

/** Une piste découpée par une feuille CUE : son fichier contient tout l'album, rien ne s'y écrit. */
export function isCueTrack(path: string | null | undefined): boolean {
    return CUE.test(path ?? "");
}

/** Le fichier sur le disque. */
export function filePath(path: string): string {
    return (CUE.exec(path) ?? SACD.exec(path))?.[1] ?? path;
}

/** Le dossier (séparateur final compris) et le nom du fichier. */
export function splitPath(path: string): { dossier: string; fichier: string } {
    const file = filePath(path);
    const i = Math.max(file.lastIndexOf("\\"), file.lastIndexOf("/"));
    return { dossier: file.slice(0, i + 1), fichier: file.slice(i + 1) };
}

/** Nom affiché : « Album.flac [03] », « Album.iso [stereo/3] », ou celui du fichier. */
export function fileLabel(path: string): string {
    const { fichier } = splitPath(path);
    const part = CUE.exec(path)?.[2].padStart(2, "0") ?? SACD.exec(path)?.[2];
    return part ? `${fichier} [${part}]` : fichier;
}
