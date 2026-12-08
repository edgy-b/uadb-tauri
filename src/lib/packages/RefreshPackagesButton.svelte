<script>
	import { setErrorModal } from '$lib/error';
	import { notifications } from '$lib/notifications/stores';
	import { selectedUserStore } from '$lib/users/stores';
	import Button from '$lib/components/button.svelte';
	import { get } from 'svelte/store';
	import { adbListPackages } from './adb';
	import { packagesStore } from './stores';

	function list_packages() {
		let user = get(selectedUserStore);
		if (!user) {
			return setErrorModal('user is not selected');
		}

		adbListPackages(user.device_id, user.id)
			.then((pkgs) => {
				notifications.info(`fetched packages for ${user?.name}`);
				packagesStore.setPackages(pkgs.device_id, pkgs.user_id, pkgs.packages);
			})
			.catch(setErrorModal);
	}
</script>

<Button styles="gap-x-2 dark:hover:border-gray-400" on:click={list_packages}>
	Refresh Packages
</Button>
