<script lang="ts">
	import { Input } from 'flowbite-svelte';

	import type { Package } from './models';
	import {
		currentPackagesStore,
		filteredPackages,
		searchTermStore
	} from './stores';

	$: {
		let filtPackages: Package[] = $currentPackagesStore;

		if ($searchTermStore) {
			filtPackages = filtPackages.filter(
				(pkg) => pkg.name.toLowerCase().indexOf($searchTermStore.toLowerCase()) !== -1
			);
		}

		$filteredPackages = filtPackages;
	}
</script>

<div class="flex items-center gap-x-2">
	<div>
		<div class="relative">
			<Input type="search" class="pl-10" placeholder="Search..." bind:value={$searchTermStore}>
				<svelte:fragment slot="left">
					<svg data-slot="icon" aria-hidden="true" fill="none" stroke-width="1.5" stroke="currentColor" viewBox="0 0 24 24" xmlns="http://www.w3.org/2000/svg">
						<path d="m21 21-5.197-5.197m0 0A7.5 7.5 0 1 0 5.196 5.196a7.5 7.5 0 0 0 10.607 10.607Z" stroke-linecap="round" stroke-linejoin="round"></path>
					</svg>
				</svelte:fragment>
			</Input>
		</div>
	</div>
</div>
