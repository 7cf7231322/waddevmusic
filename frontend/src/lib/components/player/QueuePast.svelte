<script lang="ts">
    // Les titres précédents de la file (#111), au-dessus de celui en cours : un clic y revient.
    import Icon from "@iconify/svelte";

    import { lang, t } from "$lib/i18n/i18n";
    import CoverImg from "$lib/components/ui/image/CoverImg.svelte";
    import { player } from "$lib/stores/player/player.store";
    import { minutesSeconds } from "$lib/utils/audioChain";

    let { onplay }: { onplay: (index: number) => void } = $props();

    // Les plus proches d'abord : un lot, les plus anciens à la demande.
    const LOT = 150;
    let shown = $state(LOT);
    const total = $derived(Math.max(0, $player.index));
    const from = $derived(Math.max(0, total - shown));
    const rows = $derived($player.queue.slice(from, total));
</script>

<div class="flex flex-col w-full gap-0.5 pt-1">
    {#if from > 0}
        <button type="button" class="mb-1 w-full rounded-xl py-2.5 text-[12px] font-semibold cursor-pointer text-white/65 hover:text-white hover:bg-white/6 transition-colors"
                onclick={() => (shown += LOT)}>
            {$t("server.show_more").replace("{n}", Math.min(LOT, from).toLocaleString($lang))}
        </button>
    {/if}
    {#each rows as track, i (from + i + ":" + track.id)}
        {@const index = from + i}
        <div class="group relative flex items-center gap-3 rounded-xl p-2.5 opacity-60 hover:opacity-100 focus-within:opacity-100 transition-[background-color,opacity] duration-200 hover:bg-white/6">
            <span class="ml-2 w-5 text-center text-[11px] font-semibold tabular-nums text-white/60">{"\u2212"}{total - index}</span>
            <button type="button" class="flex min-w-0 flex-1 items-center gap-3 text-left cursor-pointer" onclick={() => onplay(index)} title={track.title}>
                <span class="h-11 w-11 shrink-0 overflow-hidden rounded-sm bg-white/10 ring-1 ring-white/10 shadow-[0_2px_8px_rgba(0,0,0,0.25)]">
                    <CoverImg path={track.thumbnail_path} alt={track.title} class="h-full w-full" />
                </span>
                <span class="min-w-0 flex-1 flex flex-col justify-center gap-0.5">
                    <span class="truncate text-[13px] font-semibold text-white/90">{track.title}</span>
                    <span class="truncate text-[11px] font-medium text-white/60">{track.artist ?? $t("common.unknown_artist")}</span>
                </span>
            </button>
            <div class="flex shrink-0 items-center gap-2">
                <span class="w-10 text-right text-[11px] font-semibold tabular-nums text-white/60 transition-opacity duration-200 group-hover:opacity-0">{minutesSeconds(track.duration)}</span>
                <button type="button" onclick={() => player.remove(index)} title={$t("queue_panel.remove")} aria-label={$t("queue_panel.remove")}
                        class="flex h-7 w-7 items-center justify-center rounded-lg cursor-pointer opacity-0 group-hover:opacity-100 focus-visible:opacity-100
                               bg-white/8 text-white/70 hover:bg-red-500/20 hover:text-red-300 transition-all duration-200">
                    <Icon icon="mynaui:trash" width="13" height="13" />
                </button>
            </div>
        </div>
    {/each}
</div>
