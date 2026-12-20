<script lang="ts">
	// Polices importées ici plutôt que par layout.css : Tailwind y réécrit leurs adresses en
	// chemins absolus, que le serveur de dev de Vite ne sert pas sous Windows (404).
	import '@fontsource-variable/inter';
	import '@fontsource-variable/sora';
	import '@fontsource-variable/figtree';
	import '@fontsource-variable/jetbrains-mono';
	import './layout.css';

	let { children } = $props();
</script>

<svelte:head><title>WaddevMusic</title><link rel="icon" href="/icons/icon.svg" /></svelte:head>
<main class="w-screen h-screen flex flex-col bg-gray-50/50 dark:bg-zinc-950 text-gray-900 dark:text-gray-100 overflow-hidden">
    {@render children()}
</main>

