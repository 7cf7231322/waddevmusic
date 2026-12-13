<script lang="ts" generics="T">
  // Liste de titres en colonnes lues de haut en bas : trois en très grand écran, une quand la place manque (#25).
  import type { Snippet } from "svelte";
  import { splitColumns, trackColumns } from "$lib/utils/grid";

  let {
    items,
    key,
    row,
  }: {
    items: T[];
    key: (item: T) => string | number;
    /** Une ligne, avec sa position dans `items`. */
    row: Snippet<[T, number]>;
  } = $props();

  let width = $state(0);

  const columns = $derived.by(() => {
    let start = 0;
    return splitColumns(items, trackColumns(width)).map((list) => {
      const offset = start;
      start += list.length;
      return { offset, list };
    });
  });
</script>

<div bind:clientWidth={width} class="flex gap-x-7">
  {#each columns as column, c (c)}
    <div class="flex-1 min-w-0 flex flex-col gap-y-0.5">
      {#each column.list as item, j (key(item))}{@render row(item, column.offset + j)}{/each}
    </div>
  {/each}
</div>
