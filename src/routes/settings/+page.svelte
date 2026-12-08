<script lang="ts">
    import { Checkbox, Button, Label, Input } from "flowbite-svelte";
	import type { Config } from '$lib/config/models';
	import { configStore } from '$lib/config/stores';
    import { sleep } from '$lib/utils';

    let config: Config | null = null;
	$: {
		if (config == null && $configStore) {
			config = {
				id: $configStore?.id,
				prompt_disable_package: $configStore?.prompt_disable_package,
				custom_adb_path: $configStore?.custom_adb_path,
				expert_mode: $configStore?.expert_mode,
			};
		}
	}

    $: saving = false;
    let updateErr = '';

	function updateConfig() {
		saving = true;
		sleep(500).then(() => {
			if (config == null) {
				updateErr = 'config is null!!';
			} else {
				configStore.set(config);
			}
			saving = false;
		});
	}
</script>

<div class="flex flex-col gap-y-5 mt-10">
	{#if config}
        <Checkbox bind:checked={config.expert_mode} class="cursor:pointer">
			Allow uninstalling system packages
		</Checkbox>

		<div class="flex gap-x-5">
			<Button color="alternative" on:click={updateConfig} disabled={saving}>
				{#if saving}
					Saving...
				{:else}
					Save
				{/if}
			</Button>
		</div>
	{/if}
</div>