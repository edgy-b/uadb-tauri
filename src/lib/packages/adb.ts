import { invoke } from '@tauri-apps/api/core';
import { info } from '@tauri-apps/plugin-log';
import type { DeviceUserPackages, Package } from './models';

export async function adbListPackages(
	deviceId: string,
	userId: string
): Promise<DeviceUserPackages> {
	info(`invoking packages - ${deviceId} - ${userId}`);

	const cmdOutpt: Package[] = await invoke('adb_list_packages', {
		deviceId: deviceId,
		userId: userId
	});
	return { device_id: deviceId, user_id: userId, packages: cmdOutpt };
}

export async function adbDisablePackage(deviceId: string, userId: string, pkg: string) {
	info(`invoking disable - ${userId} - ${pkg}`);

	let dpkg: Package = await invoke('adb_disable_clear_and_stop_package', {
		deviceId: deviceId,
		userId: userId,
		pkg: pkg
	});

	return dpkg;
}

export async function adbUninstallPackage(deviceId: string, userId: string, pkg: string) {
	info(`invoking uninstall - ${userId} - ${pkg}`);

	let upkg: Package = await invoke('adb_uninstall_package', {
		deviceId: deviceId,
		userId: userId,
		pkg: pkg
	});

	return upkg;
}

export async function adbEnablePackage(deviceId: string, userId: string, pkg: string) {
	info(`invoking enable - ${userId} - ${pkg}`);

	let epkg: Package = await invoke('adb_enable_package', {
		deviceId: deviceId,
		userId: userId,
		pkg: pkg
	});

	return epkg;
}

export async function adb_install_package(deviceId: string, userId: string, pkg: string) {
	info(`invoking install - ${userId} - ${pkg}`);

	await invoke('adb_install_package', {
		deviceId: deviceId,
		userId: userId,
		pkg: pkg
	});
}
