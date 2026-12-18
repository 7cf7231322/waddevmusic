import { motion } from "$lib/utils/motion";

/** Durée laissée à la vue pour glisser, et écart qui trahit un geste de l'utilisateur. */
const SETTLE_MS = 700;
const MOVED_PX = 24;

/**
 * Garde le titre en cours de la file à `gap()` pixels du haut de la zone défilante, tant
 * que l'utilisateur ne la fait pas défiler lui-même.
 */
export class FollowCurrent {
    box = $state<HTMLElement | null>(null);
    card = $state<HTMLElement | null>(null);
    private placedAt = 0;
    private top = 0;
    private moved = false;

    constructor(private gap: () => number) {}

    /** La vue va au titre en cours ; `force` : même après un défilement à la main. */
    place(smooth: boolean, force = false) {
        if (force) this.moved = false;
        if (this.moved || !this.box || !this.card) return;
        const delta = this.card.getBoundingClientRect().top - this.box.getBoundingClientRect().top;
        this.placedAt = Date.now();
        this.box.scrollTo({ top: Math.max(0, this.box.scrollTop + delta - this.gap()), behavior: smooth && motion(1) ? "smooth" : "instant" });
        this.top = this.box.scrollTop;
    }

    /** Vue en haut de la file (section repliée). */
    reset() {
        this.moved = false;
        this.placedAt = Date.now();
        this.box?.scrollTo({ top: 0, behavior: "instant" });
    }

    scrolled = () => {
        if (!this.box) return;
        if (Date.now() - this.placedAt < SETTLE_MS) this.top = this.box.scrollTop;
        else if (Math.abs(this.box.scrollTop - this.top) > MOVED_PX) this.moved = true;
    };
}
