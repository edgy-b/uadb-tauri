<script lang="ts">
	import {
		Badge,
		Button,
		Modal,
		Table,
		TableBody,
		TableBodyCell,
		TableBodyRow
	} from 'flowbite-svelte';

	import { onDestroy, onMount } from 'svelte';
	import type { Unsubscriber } from 'svelte/motion';
	import { filteredPackages } from './stores';

	import { sadErrorStore } from '$lib/error/stores';
	import { configStore } from '$lib/config/stores';
	import {
		disablePackage,
		enablePackage,
		fetchPackagesIfEmptySubscription,
		installPackage,
		uninstallPackage,
		packageEventListener
	} from './PackagesList';

	let unsubscriber: Unsubscriber = () => {};
	onMount(() => {
		unsubscriber = fetchPackagesIfEmptySubscription();
		packageEventListener();
	});
	onDestroy(unsubscriber);

	let tbCellClass = 'whitespace-nowrap font-small px-2 py-1';

	let disablePackageModal = false;
	let disablePackageName = '';
	function disablePackageButton(pkg: string) {
		console.log(pkg, ' pkg ', $configStore);
		if (!$configStore) {
			sadErrorStore.setError('config is not loaded yet');
			return;
		}
		if ($configStore.prompt_disable_package) {
			disablePackageName = pkg;
			disablePackageModal = true;
		} else {
			return disablePackage(pkg);
		}
	}

	$: selectedRowPkgName = '';

	function toggleSeletcedRowPkgName(pkg: string) {
		if (selectedRowPkgName !== pkg) {
			selectedRowPkgName = pkg;
		} else {
			selectedRowPkgName = '';
		}
	}
</script>

<div>
	<Modal bind:open={disablePackageModal} size="xs" autoclose>
		<div class="text-center">
			<h3 class="mb-5 text-lg font-normal text-gray-500 dark:text-gray-400">
				Are you sure you want to disable package {disablePackageName}?
			</h3>
			<Button
				color="red"
				class="mr-2"
				on:click={() => {
					disablePackage(disablePackageName);
				}}>Yes, I'm sure</Button
			>
			<Button color="alternative">No, cancel</Button>
		</div>
	</Modal>

	<Table>
		<TableBody>
			{#each $filteredPackages as pkg}
				{@const isPackageRowActive = selectedRowPkgName === pkg.name}
				{@const rowActiveClass = isPackageRowActive ? 'bg-gray-100': ''}
				<TableBodyRow class="cursor-pointer {rowActiveClass}" on:click={() => toggleSeletcedRowPkgName(pkg.name)}>
					<TableBodyCell tdClass={tbCellClass}>{pkg.name}</TableBodyCell>
					<TableBodyCell>
						{#if pkg.package_type == 'system'}
							<Badge rounded color="red">{pkg.package_type}</Badge>
						{:else}
							<Badge rounded color="primary">{pkg.package_type}</Badge>
						{/if}
					</TableBodyCell>
					<TableBodyCell>
						<p class="italic text-gray-300">{pkg.package_prefix}</p>
					</TableBodyCell>
					<TableBodyCell class="py-3" tdClass={tbCellClass}>
						{#if pkg.state == 'Enabled' && isPackageRowActive}
							<Button size="xs" color="red" outline class="rounded"
								on:click={() => disablePackageButton(pkg.name)}>Disable</Button>
							<Button size="xs" color="red" class="rounded"
								on:click={() => uninstallPackage(pkg.name)}>Uninstall</Button>
						{:else if pkg.state == 'Disabled' && isPackageRowActive}
							<Button size="xs" color="green" class="rounded"
								on:click={() => enablePackage(pkg.name)}>Enable</Button>
						{:else if pkg.state == 'Uninstalled' && isPackageRowActive}
							<Button size="xs" color="green" class="rounded"
								on:click={() => installPackage(pkg.name)}>Install</Button>
						{:else if isPackageRowActive}
							{@const hideID = `hide-${pkg.name}`}
							<Button disabled id={hideID} size="xs" color="alternative" class="rounded float-right"
								>Hidden</Button>
						{/if}
					</TableBodyCell>
				</TableBodyRow>
			{/each}
		</TableBody>
	</Table>
</div>
