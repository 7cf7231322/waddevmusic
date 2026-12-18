<script lang="ts">
  // Badge de qualité (0.4) ; couleurs : `.teinte` (views.css).
  import type { PalierPiste } from "$lib/utils/audioFormat";

  let { palier, texte, mono = true, class: classes = "" }: { palier: PalierPiste; texte: string; mono?: boolean; class?: string } = $props();
</script>

<span class="teinte teinte-{palier} whitespace-nowrap text-[11px] rounded-md border {mono ? 'font-mono normal-case tracking-[0.02em]' : 'font-bold uppercase tracking-[0.06em]'} {classes}">{texte}</span>
