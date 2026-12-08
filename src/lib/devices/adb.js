import { invoke } from '@tauri-apps/api/core';
import { info } from '@tauri-apps/plugin-log';

export async function listDevicesWithUsers() {
	info(`invoking devices and users`);
	const cmdOutpt = await invoke('listDevicesWithUsers');
	return cmdOutpt;
}
