<script lang="ts">
  let { artist = "", class: className = "" }: { artist?: string; class?: string } = $props();
  const initial = $derived(Array.from(artist.trim() || "?")[0].toUpperCase());
</script>

<div class="flex items-center justify-center bg-linear-to-br from-sky-700 via-indigo-600 to-violet-800 text-white font-semibold {className}" role="img" aria-label={artist}>
  {initial}
</div>
