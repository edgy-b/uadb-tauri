<script>
	import { appLogDir } from '@tauri-apps/api/path';
	import { getVersion } from '@tauri-apps/api/app';
	let logDir = '';
	appLogDir().then((v) => {
		logDir = v;
	});
	const appVersion = getVersion();
</script>

<div class="flex flex-col gap-y-5 pt-10">
	<p>
        This tool is aimed to be beginner friendly, but user precaution is required. Uninstalling system apps can lead to bricked device if not done correctly.
        <br/>
		Android Debug Bridge toolkit is a project to enable/disable or install/uninstall unwanted system apps that
		phone manufacturers install on your mobile phone.
	</p>
	<span>
		Logs Directory
		<p class="text-xs pt-3">{logDir}</p>
	</span>
	{#await appVersion then version}
		<span class="pt-3">Version: {version}</span>
	{/await}
</div>
