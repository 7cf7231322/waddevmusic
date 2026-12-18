<script lang="ts">
  // La phrase sous l'en-tête de « Séparer l'album » : découpage sûr, doute, ou simple consigne.
  import Icon from "@iconify/svelte";

  let { kind, title, text, action = null }: {
    kind: "sure" | "doubt" | "plain";
    title: string;
    text: string;
    action?: { label: string; run: () => void } | null;
  } = $props();

  const cadre = $derived({ sure: "border-(--rg-gbd) bg-(--rg-gbg)", doubt: "border-(--rg-ambd) bg-(--rg-ambg)", plain: "border-(--rg-bd) bg-(--rg-carte)" }[kind]);
  const pastille = $derived({ sure: "bg-(--rg-g) text-(--rg-on-g)", doubt: "text-(--rg-am)", plain: "bg-(--rg-s2) text-(--rg-tx2)" }[kind]);
  const couleur = $derived({ sure: "text-(--rg-gtx)", doubt: "text-(--rg-am)", plain: "text-(--rg-tx)" }[kind]);
  const icone = $derived({ sure: "lucide:check", doubt: "lucide:triangle-alert", plain: "lucide:list-music" }[kind]);
</script>

<div class="shrink-0 mx-7 max-sm:mx-4 mb-4.5 py-2 pl-2.5 pr-3 min-h-13 flex max-sm:flex-wrap items-center gap-3 rounded-[14px] border {cadre}">
  <span class="shrink-0 w-7 h-7 rounded-[9px] flex items-center justify-center {pastille}"><Icon icon={icone} width={16} /></span>
  <p class="flex-1 min-w-0 max-sm:basis-[70%] text-[13.5px] text-(--rg-tx2)"><b class="font-bold {couleur}">{title}</b> {text}</p>
  {#if action}
    <button type="button" class="shrink-0 max-sm:w-full h-8.5 px-3.5 rounded-[9px] border border-(--rg-bd2) bg-(--rg-carte) text-(--rg-tx) text-[13px] font-semibold whitespace-nowrap cursor-pointer hover:bg-(--rg-s2) transition-colors"
            onclick={action.run}>{action.label}</button>
  {/if}
</div>
