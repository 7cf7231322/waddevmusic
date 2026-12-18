<script lang="ts">
  // Rayons d'une vue (Tous les artistes · Artistes d'album · Compositeurs), dans le style des
  // onglets de la bibliothèque : l'actif en pastille verte, son nombre dans un badge.
  import Icon from "@iconify/svelte";

  let {
    value,
    options,
    label,
    onchange,
    class: classes = "",
  }: {
    value: string;
    options: { value: string; label: string; icon: string; count?: string }[];
    /** Nom du groupe pour les lecteurs d'écran. */
    label: string;
    onchange: (value: string) => void;
    class?: string;
  } = $props();
</script>

<div class="flex flex-wrap items-center gap-1 md:gap-2 {classes}" role="radiogroup" aria-label={label}>
  {#each options as option (option.value)}
    {@const actif = option.value === value}
    <button type="button" role="radio" aria-checked={actif} onclick={() => onchange(option.value)}
            class="h-9.5 pl-3.5 {option.count ? 'pr-2' : 'pr-3.5'} inline-flex items-center gap-2 rounded-full text-sm font-semibold whitespace-nowrap cursor-pointer transition-colors duration-200
                   focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-(--rg-g)
                   {actif ? 'bg-(--rg-gbg) text-(--rg-gtx) shadow-[0_0_0_1px_var(--rg-gbd)]' : 'text-(--rg-mu) hover:text-(--rg-tx) hover:bg-(--rg-s2)'}">
      <Icon icon={option.icon} width={17} />
      {option.label}
      {#if option.count}
        <span class="min-w-6 px-1.5 py-px rounded-full text-[11px] font-bold tabular-nums text-center {actif ? 'bg-(--rg-g) text-(--rg-on-g)' : 'bg-(--rg-s2) text-(--rg-mu)'}">{option.count}</span>
      {/if}
    </button>
  {/each}
</div>
