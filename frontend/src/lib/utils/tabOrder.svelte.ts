// Ordre et affichage des sections de la bibliothèque (`library_tabs`), partagés par
// l'édition des tuiles, le réglage d'Apparence et le menu d'un onglet.
import { get } from "svelte/store";

import { moveTab, readTabs, toggleTab } from "$lib/config/libraryLayout";
import type { LibraryTabKey } from "$lib/config/libraryTabs";
import { settingsStore } from "$lib/stores/settings/settings.store";

export const currentTabs = () => readTabs(get(settingsStore).library_tabs);

export function saveTabs(cles: LibraryTabKey[]) {
    void settingsStore.set("library_tabs", JSON.stringify(cles));
}

export function switchTab(cle: LibraryTabKey) {
    const suivant = toggleTab(currentTabs(), cle);
    if (suivant) saveTabs(suivant);
}

/** Déplace la section d'un rang ; `false` si elle est déjà au bout. */
export function shiftTab(cle: LibraryTabKey, pas: -1 | 1): boolean {
    const cles = currentTabs();
    const suivant = moveTab(cles, cles.indexOf(cle), cles.indexOf(cle) + pas);
    if (suivant === cles) return false;
    saveTabs(suivant);
    return true;
}

/**
 * Glisser une section, à la souris ou au doigt : celle qu'on survole cède sa place.
 * Les éléments portent leur clé dans l'attribut `attribut` (« data-… »).
 */
export class TabDrag {
    /** Ordre pendant le glisser ; enregistré au lâcher seulement. */
    brouillon = $state<LibraryTabKey[] | null>(null);
    glisse = $state<LibraryTabKey | null>(null);

    constructor(private attribut: string) {}

    debut = (e: PointerEvent, cle: LibraryTabKey) => {
        if (e.button !== 0) return;
        e.preventDefault();
        this.glisse = cle;
        this.brouillon = currentTabs();
        // Sur la fenêtre : l'élément change de place, il perdrait une capture du pointeur.
        window.addEventListener("pointermove", this.bouge);
        window.addEventListener("pointerup", this.fin);
        window.addEventListener("pointercancel", this.fin);
    };

    private bouge = (e: PointerEvent) => {
        if (!this.glisse || !this.brouillon) return;
        const sous = document.elementFromPoint(e.clientX, e.clientY)?.closest(`[${this.attribut}]`)?.getAttribute(this.attribut) as LibraryTabKey | null | undefined;
        if (!sous || sous === this.glisse || !this.brouillon.includes(sous)) return;
        this.brouillon = moveTab(this.brouillon, this.brouillon.indexOf(this.glisse), this.brouillon.indexOf(sous));
    };

    private fin = () => {
        this.stop();
        if (this.brouillon && this.brouillon.join() !== currentTabs().join()) saveTabs([...this.brouillon]);
        this.glisse = null;
        this.brouillon = null;
    };

    /** Composant démonté en plein glisser : plus d'écoute sur la fenêtre. */
    stop = () => {
        window.removeEventListener("pointermove", this.bouge);
        window.removeEventListener("pointerup", this.fin);
        window.removeEventListener("pointercancel", this.fin);
    };

    /** Flèches pour déplacer, Suppr pour masquer. */
    clavier = (e: KeyboardEvent, cle: LibraryTabKey) => {
        const pas = e.key === "ArrowLeft" || e.key === "ArrowUp" ? -1 : e.key === "ArrowRight" || e.key === "ArrowDown" ? 1 : 0;
        if (pas !== 0) {
            e.preventDefault();
            shiftTab(cle, pas);
            // La section garde le focus à sa nouvelle place.
            requestAnimationFrame(() => {
                const el = document.querySelector<HTMLElement>(`[${this.attribut}="${cle}"]`);
                (el?.matches("button") ? el : el?.querySelector<HTMLElement>("button"))?.focus();
            });
        } else if (e.key === "Delete" || e.key === "Backspace") {
            e.preventDefault();
            switchTab(cle);
        }
    };
}
