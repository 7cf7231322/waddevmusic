<script lang="ts">
  // Bouton « ⋯ » des options d'affichage d'une liste de titres : densité des lignes et, si fourni, les jaquettes.
  import Icon from "@iconify/svelte";
  import { t } from "$lib/i18n/i18n";
  import { rowDensity, type RowDensity } from "$lib/stores/library/rowDensity.store";
  import Menu from "./Menu.svelte";

  let { jaquettes = null, onjaquettes }: {
    /** État de l'interrupteur des jaquettes ; `null` : pas d'interrupteur. */
    jaquettes?: boolean | null;
    onjaquettes?: () => void;
  } = $props();

  let open = $state(false);
  const densites: { value: RowDensity; label: string }[] = $derived([
    { value: "compact", label: $t("display_menu.compact") },
    { value: "standard", label: $t("display_menu.standard") },
    { value: "airy", label: $t("display_menu.airy") },
  ]);
  // Miniature : longueur du titre de chaque rangée (%), puis tailles par densité.
  const rangs = [86, 62, 74];
  const mini: Record<RowDensity, { pile: string; rang: string; pochette: string; barre: string }> = {
    compact: { pile: "gap-0.75", rang: "h-2.25 gap-1.25", pochette: "w-2.25 h-2.25 rounded-[2px]", barre: "h-1" },
    standard: { pile: "gap-1.5", rang: "h-3.25 gap-1.5", pochette: "w-3.25 h-3.25 rounded-[3px]", barre: "h-1.25" },
    airy: { pile: "gap-2.5", rang: "h-4 gap-1.75", pochette: "w-4 h-4 rounded-[3px]", barre: "h-1.5" },
  };
</script>

<div class="relative">
  <button type="button" aria-expanded={open} aria-haspopup="menu" title={$t("display_menu.more")} aria-label={$t("display_menu.more")}
          class="w-8.5 h-8.5 shrink-0 flex items-center justify-center rounded-[10px] border cursor-pointer transition-colors
                 {open ? 'bg-(--rg-s2) border-(--rg-bd2) text-(--rg-tx)' : 'bg-(--rg-carte) border-(--rg-bd) text-(--rg-tx2) hover:border-(--rg-bd2) hover:text-(--rg-tx)'}"
          onclick={() => (open = !open)}>
    <Icon icon="material-symbols:more-horiz" width="20" />
  </button>
  <Menu bind:open class="w-88 p-2! rounded-[18px]! bg-(--rg-carte)! border-(--rg-bd2)! shadow-[0_20px_48px_rgba(40,30,10,0.16)]! dark:shadow-[0_24px_56px_rgba(0,0,0,0.5)]!">
    <div class="px-2 pt-1.5 pb-3">
      <p class="text-[14px] font-semibold leading-[1.3] text-(--rg-tx)">{$t("display_menu.display")}</p>
      <p class="mt-0.5 text-[12px] leading-[1.35] text-(--rg-mu)">{$t("display_menu.density")}</p>
    </div>
    <div class="grid grid-cols-3 gap-2" role="radiogroup" aria-label={$t("display_menu.density")}>
      {#each densites as d (d.value)}
        {@const actif = d.value === $rowDensity}
        {@const m = mini[d.value]}
        <button type="button" role="radio" aria-checked={actif}
                class="flex flex-col gap-1.5 p-1.25 rounded-[10px] border transition-colors
                       {actif ? 'border-(--rg-g) bg-(--rg-creux-on) shadow-[0_6px_16px_rgba(0,0,0,0.16)]'
                              : 'cursor-pointer border-(--rg-bd) bg-(--rg-creux) hover:border-(--rg-bd2) hover:bg-(--rg-hover)'}"
                onclick={() => rowDensity.set(d.value)}>
          <span class="h-19 px-2 flex flex-col justify-center rounded-[5px] border bg-(--rg-carte)
                       {actif ? 'border-(--rg-gbd) text-(--rg-g)' : 'border-(--rg-bd) text-(--rg-mu2)'}">
            <span class="flex flex-col {m.pile}">
              {#each rangs as largeur, i (i)}
                <span class="flex items-center {m.rang}">
                  {#if jaquettes}<span class="shrink-0 bg-current opacity-60 {m.pochette}"></span>{/if}
                  <span class="flex-1 min-w-0"><span class="block rounded-full bg-current opacity-50 {m.barre}" style="width: {largeur}%"></span></span>
                  <span class="w-2.5 shrink-0 rounded-full bg-current opacity-30 {m.barre}"></span>
                </span>
              {/each}
            </span>
          </span>
          <span class="pb-0.5 flex items-center justify-center gap-1 text-[12.5px] font-semibold whitespace-nowrap {actif ? 'text-(--rg-gtx)' : 'text-(--rg-tx2)'}">
            {#if actif}<Icon icon="material-symbols:check-rounded" width="15" />{/if}{d.label}
          </span>
        </button>
      {/each}
    </div>
    {#if jaquettes !== null}
      <div class="h-px mx-1 mt-3 mb-1.5 bg-(--rg-bd)"></div>
      <button type="button" role="menuitemcheckbox" aria-checked={jaquettes}
              class="w-full flex items-center gap-3 px-2 py-2 rounded-[10px] text-left cursor-pointer transition-colors hover:bg-(--rg-hover)"
              onclick={() => onjaquettes?.()}>
        <span class="w-8 h-8 shrink-0 flex items-center justify-center rounded-lg bg-(--rg-s2) text-(--rg-tx2)">
          <Icon icon="material-symbols:image-outline-rounded" width="18" />
        </span>
        <span class="flex-1 min-w-0">
          <span class="block text-[13.5px] font-semibold leading-[1.3] text-(--rg-tx)">{$t("album_view.covers")}</span>
          <span class="block text-[12px] leading-[1.35] text-(--rg-mu) truncate">{$t("display_menu.covers_hint")}</span>
        </span>
        <span class="relative w-10 h-6 shrink-0 rounded-full overflow-hidden bg-(--rg-off) shadow-[inset_0_0_0_1px_var(--rg-bd2)]">
          <span class="absolute inset-0 bg-(--rg-g) transition-transform duration-200 motion-reduce:transition-none {jaquettes ? '' : '-translate-x-full'}"></span>
          <span class="absolute top-0.75 left-0.75 w-4.5 h-4.5 rounded-full bg-white shadow-[0_1px_3px_rgba(0,0,0,0.35)] transition-transform duration-200 motion-reduce:transition-none {jaquettes ? 'translate-x-4' : ''}"></span>
        </span>
      </button>
    {/if}
  </Menu>
</div>
