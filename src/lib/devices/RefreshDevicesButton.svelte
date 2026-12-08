<script>
	import { setErrorModal } from '$lib/error';
	import { notifications } from '$lib/notifications/stores';
	import { RefreshOutline } from 'flowbite-svelte-icons';
	import Button from '$lib/components/button.svelte';
	import { listDevicesWithUsers } from './adb';
	import { devicesWithUsersStore } from './stores';

	function list_devices() {
		notifications.info('fetching devices and users');

		listDevicesWithUsers()
			.then((devices) => {
				for (let du of devices) {
					devicesWithUsersStore.insertDevice(du);
				}
			})
			.catch(setErrorModal);
	}
</script>

<Button styles="gap-x-2 text-gray-500 dark:hover:border-gray-400" on:click={list_devices}>
	Refresh Devices
	<RefreshOutline />
</Button>
