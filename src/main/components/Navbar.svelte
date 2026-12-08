<script lang="ts">
    import { Navbar, NavBrand, Button, NavUl, NavHamburger, Label, Select } from 'flowbite-svelte';
    import { page } from '$app/stores';
	import { sadErrorStore } from '$lib/error/stores';
	import { selectedUserIDStore, selectedUserStore } from '$lib/users/stores';
	import { listen } from '@tauri-apps/api/event';
	import { onDestroy, onMount } from 'svelte';
	import type { DeviceWithUsers } from '$lib/devices/models';
	import { devicesWithUsersStore, liveDevicesStore, selectedDeviceStore } from '$lib/devices/stores';

	onMount(async () => {
		listen('device_event', (event) => {
			let du = event.payload as DeviceWithUsers;
			devicesWithUsersStore.insertDevice(du);
		});
	});

	const unsubSelectedDeviceStore = selectedDeviceStore.subscribe((sd) => {
		if (sd) {
			if (!sd.users || sd.users.length < 1) {
				return sadErrorStore.setError('UserDetails not found');
			}

			if ($selectedUserIDStore === '') {
				selectedUserIDStore.set(sd.users[0].id);
			}
		}
	});

	onDestroy(unsubSelectedDeviceStore);

	$: activeUrl = $page.url.pathname;

	let defaultClass =
		'text-sm p-1 grid grid-rows-2 grid-cols-none grid-flow-col items-center border';

	let disconnectedClass = defaultClass + " text-gray-300 dark:text-gray-500 dark:border-gray-500"

	let activeClass =
		'grid grid-rows-2 grid-cols-none grid-flow-col items-center text-base font-normal text-gray-900 bg-primary-200 dark:bg-transparent dark:border-primary-500 rounded-lg dark:text-white hover:bg-primary-100 dark:hover:bg-gray-700';
	let nonActiveClass =
		'grid grid-rows-2 grid-cols-none grid-flow-col items-center text-base font-normal text-gray-900 rounded-lg dark:text-white hover:bg-gray-100 dark:hover:bg-gray-700';

	export let divClass = '';

	function getInitials(name: string): string {
		return name
			.split(' ')
			.map((n) => n[0])
			.join('');
	}

    let selected = '';

	$: userMap =
		$selectedDeviceStore?.users.map((u) => ({
			name: u.name,
			value: u.id,
			initials: getInitials(u.name)
		})) || [];

    console.log(userMap, $selectedDeviceStore, selected);
    
	$: selectedUserInitials = $selectedUserStore?.name ? getInitials($selectedUserStore?.name) : ':/';
</script>

<Navbar>
    <NavBrand href="/">
        <span class="self-center whitespace-nowrap text-xl font-semibold dark:text-white">ADB toolkit</span>
    </NavBrand>
    <NavHamburger  />
    <NavUl >
        {#if Object.keys($devicesWithUsersStore).length > 0}
            {#each Object.entries($devicesWithUsersStore) as [_, d]}
            {@const dev = d.device}
            {@const hrefUrl = `/devices/${dev.id}`}
            {@const isLive = $liveDevicesStore[dev.id]}
                <Button color="light" href={hrefUrl}>
                    <span class="col-span-8 text-xxE">
                        {dev.model}
                        {#if !isLive}
                            Disconnected: {dev.state}
                        {/if}
                    </span>
                </Button>
            {/each}
        {:else}
			<span class="flex self-center">No device connected</span>
        {/if}
        <Button size="sm" color="light" href="/settings">Settings</Button>
        <Button size="sm" color="light" href="/about">About</Button>
    </NavUl>
</Navbar>
