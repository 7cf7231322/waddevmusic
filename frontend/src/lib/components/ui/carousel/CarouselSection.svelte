<script lang="ts" generics="T">
  // Section titrée (0.4) : carrousel de cartes (flèches dans l'en-tête) en grille, lignes en liste.
  import Icon from "@iconify/svelte";
  import type { Snippet } from "svelte";
  import { t } from "$lib/i18n/i18n";
  import Carousel from "./Carousel.svelte";
  import ToolbarButton from "$lib/components/ui/button/ToolbarButton.svelte";

  let {
    titre,
    sousTitre = "",
    grille,
    items,
    cle,
    carte,
    ligne,
    extra,
    reinit = null,
    deplie = $bindable(),
    class: classes = "mt-12",
  }: {
    titre: string;
    sousTitre?: string;
    grille: boolean;
    items: T[];
    cle: (x: T) => string;
    carte: Snippet<[T]>;
    ligne: Snippet<[T]>;
    /** Contrôles placés avant les flèches (tri…). */
    extra?: Snippet;
    /** Change → carrousel recréé (sinon le défilement suit la carte accrochée quand l'ordre change). */
    reinit?: unknown;
    /** Donné → bouton « Tout voir » : le carrousel se déplie en grille. */
    deplie?: boolean;
    class?: string;
  } = $props();

  let carrousel = $state<ReturnType<typeof Carousel> | undefined>();
  let avant = $state(false);
  let apres = $state(false);
  // Largeur d'une carte du carrousel (clamp ci-dessous) et son écart : tout tient-il sur une rangée ?
  let largeur = $state(0);
  const deborde = $derived(items.length * (Math.min(200, Math.max(150, largeur * 0.16)) + 18) - 18 > largeur + 1);
  const enGrille = $derived(deplie === true && deborde);
  const fleche = "w-8.5 h-8.5 rounded-full border flex items-center justify-center cursor-pointer transition-colors border-(--rg-bd) text-(--rg-tx2) hover:border-(--rg-bd2) hover:text-(--rg-tx) disabled:opacity-30 disabled:cursor-default";
</script>

<section class={classes} bind:clientWidth={largeur}>
  <div class="flex flex-wrap items-end gap-3 mb-4">
    <div class="flex flex-col gap-1 min-w-0">
      <h2 class="text-[22px] font-extrabold tracking-[-0.01em] text-(--rg-tx)">{titre}</h2>
      {#if sousTitre}<span class="text-[13px] text-(--rg-mu)">{sousTitre}</span>{/if}
    </div>
    <span class="flex-1"></span>
    {@render extra?.()}
    {#if grille && deplie !== undefined && deborde}
      <ToolbarButton icon={enGrille ? "material-symbols:unfold-less-rounded" : "material-symbols:grid-view-outline-rounded"}
                     label={$t(enGrille ? "podcasts.show_less" : "home.see_all")} onclick={() => (deplie = !deplie)} />
    {/if}
    <!-- Sans débordement, pas de flèches. -->
    {#if grille && !enGrille && (avant || apres)}
      <button type="button" class={fleche} disabled={!avant} title={$t("common.previous")} aria-label={$t("common.previous")} onclick={() => carrousel?.slide(-1)}>
        <Icon icon="material-symbols:chevron-left-rounded" width="22" />
      </button>
      <button type="button" class={fleche} disabled={!apres} title={$t("common.next")} aria-label={$t("common.next")} onclick={() => carrousel?.slide(1)}>
        <Icon icon="material-symbols:chevron-right-rounded" width="22" />
      </button>
    {/if}
  </div>
  {#if grille && enGrille}
    <div class="grid grid-cols-[repeat(auto-fill,minmax(180px,1fr))] max-sm:grid-cols-[repeat(auto-fill,minmax(140px,1fr))] gap-x-5 gap-y-6.5">
      {#each items as x (cle(x))}<div class="min-w-0">{@render carte(x)}</div>{/each}
    </div>
  {:else if grille}
    {#key reinit}
      <Carousel bind:this={carrousel} fleches={false} bind:avant bind:apres class="gap-4.5 pb-1">
        {#each items as x (cle(x))}
          <div class="snap-start shrink-0 w-[clamp(150px,16%,200px)]">{@render carte(x)}</div>
        {/each}
      </Carousel>
    {/key}
  {:else}
    <div class="flex flex-col">
      {#each items as x (cle(x))}{@render ligne(x)}{/each}
    </div>
  {/if}
</section>
