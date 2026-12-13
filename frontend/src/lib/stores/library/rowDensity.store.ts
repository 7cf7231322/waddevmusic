import { writable } from "svelte/store";
import { readLocal, writeLocal } from "$lib/utils/storage";

// Hauteur des lignes de titres des pages album et artiste (menu « ⋯ »), retenue.
export type RowDensity = "compact" | "standard" | "airy";

const DENSITIES: RowDensity[] = ["compact", "standard", "airy"];

function initial(): RowDensity {
    if (typeof window === "undefined") return "standard";
    const v = readLocal("titres:densite", "standard") as RowDensity;
    return DENSITIES.includes(v) ? v : "standard";
}

export const rowDensity = writable<RowDensity>(initial());

rowDensity.subscribe((value) => {
    if (typeof window !== "undefined") writeLocal("titres:densite", value);
});
