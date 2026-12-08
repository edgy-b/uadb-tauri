<script>
    import '../app.css';
    import Navbar from '../main/components/Navbar.svelte';
	import { configStore } from '$lib/config/stores';
	import { onMount } from 'svelte';
	import { attachConsole } from '@tauri-apps/plugin-log';

	onMount(async () => {
		await attachConsole();
		configStore.init();
	});
</script>
<div class="mx-auto">
	<main class="px-4 lg:px-8">
		<Navbar />
		<slot />
	</main>
</div>