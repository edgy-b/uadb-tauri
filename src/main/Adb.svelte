<script lang="js">
	import { devicesWithUsersStore } from '$lib/devices/stores';
</script>

<div class="flex items-center justify-center h-screen">
  {#if Object.keys($devicesWithUsersStore).length > 0}
    <span>Select a device in top menu to get started</span>
  {:else}
		<span class="flex self-center">No device connected</span>
  {/if}
</div>
