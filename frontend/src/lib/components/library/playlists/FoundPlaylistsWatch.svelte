<script lang="ts">
  // Playlists trouvées (#116) : le message à l'arrivée et à la fin de chaque analyse, puis la fenêtre.
  import { page } from "$app/state";
  import { untrack } from "svelte";
  import { announceFoundPlaylists } from "$lib/actions/playlist/FoundPlaylistsAction";
  import { foundPlaylists } from "$lib/stores/playlist/foundPlaylists.store";
  import { libraryStore } from "$lib/stores/library/library.store";
  import FoundPlaylistsPopin from "$lib/components/library/playlists/FoundPlaylistsPopin.svelte";
  import type { Library } from "$lib/types/response/library";

  // Les bilans de fin changent aussi quand l'analyse tient entre deux relevés.
  const done = $derived(JSON.stringify([$libraryStore.tasks?.["import-complete"], $libraryStore.tasks?.["rescan-complete"], $libraryStore.isImporting]));

  $effect(() => {
    void done;
    untrack(() => {
      if ($libraryStore.isImporting || page.data.me?.user.must_change_password) return;
      void announceFoundPlaylists(((page.data.libraries ?? []) as Library[]).map((l) => l.id));
    });
  });
</script>

{#if $foundPlaylists !== null}
  {#key $foundPlaylists}
    <FoundPlaylistsPopin library={$foundPlaylists} onclose={foundPlaylists.close} />
  {/key}
{/if}
