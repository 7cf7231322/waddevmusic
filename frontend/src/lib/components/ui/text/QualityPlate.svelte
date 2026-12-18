<script lang="ts">
  // Plaque d'une qualité : « HR », « CD », « DSD », « MP3 ». Couleurs : `.teinte` (views.css).
  import type { Tone } from "$lib/types/response/library";

  let { tone, text, size = "xs" }: { tone: Tone; text: string; size?: "xs" | "sm" | "lg" } = $props();

  const TAILLES = {
    xs: "h-4.5 px-1.25 rounded-[5px] text-[10px]",
    sm: "min-w-8 h-6 px-1 rounded-md text-[10.5px]",
    lg: "w-11 h-11 rounded-[11px] text-[14.5px]",
  };
</script>

<span class="teinte teinte-{tone} shrink-0 inline-flex items-center justify-center border leading-none font-bold tracking-[0.04em] whitespace-nowrap {TAILLES[size]}">{text}</span>
