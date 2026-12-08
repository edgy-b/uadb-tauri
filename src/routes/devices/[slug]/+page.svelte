<script>
	import { liveDevicesStore, selectedDeviceStore } from '$lib/devices/stores';
	import SearchPackages from '$lib/packages/SearchPackages.svelte';
	import PackagesList from '$lib/packages/PackagesList.svelte';

	export const deviceId = '';

	let renderPackages = true;

	liveDevicesStore.subscribe((store) => {
		if ($selectedDeviceStore && store[$selectedDeviceStore.device.id]) {
			renderPackages = true;
		} else {
			renderPackages = false;
		}
	});
</script>

<div class="w-full">
	<div class="flex items-baseline gap-x-2 justify-between mb-2">
		<h2 class="text-gray-700 font-semibold">Packages</h2>
		<SearchPackages />
	</div>

	{#if renderPackages}
		<PackagesList />
	{/if}
</div>
