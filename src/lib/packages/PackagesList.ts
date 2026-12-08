import { setErrorModal } from '$lib/error';
import { selectedUserStore } from '$lib/users/stores';
import { listen } from '@tauri-apps/api/event';
import { get, type Unsubscriber } from 'svelte/store';
import { notifications } from '../notifications/stores';
import {
	adbDisablePackage,
	adbEnablePackage,
	adb_install_package,
	adbListPackages,
	adbUninstallPackage
} from './adb';
import type { DeviceUserPackage, Package } from './models';
import { packagesStore } from './stores';

export function fetchPackagesIfEmptySubscription(): Unsubscriber {
	const unsub = selectedUserStore.subscribe((sub) => {
		if (sub) {
			if (!packagesStore.hasPackages(sub.device_id, sub.id)) {
				adbListPackages(sub.device_id, sub.id)
					.then((pkgs) => {
						notifications.info(`fetched packages for ${sub?.name}`);
						packagesStore.setPackages(pkgs.device_id, pkgs.user_id, pkgs.packages);
					})
					.catch(setErrorModal);
			}
		}
	});
	return unsub;
}

export async function packageEventListener() {
	await listen('package_event', (event) => {
		let ep = event.payload as DeviceUserPackage;
		packagesStore.addPackage(ep.device_id, ep.user_id, ep.package);
	});
}

export function disablePackage(pkg: string) {
	let user = get(selectedUserStore);
	console.log(user, ' selecte user ');
	if (!user) {
		return setErrorModal('user is not selected');
	}

	notifications.info(`disabling package: {pkg} - ${user.name} ${pkg}`);

	adbDisablePackage(user.device_id, user.id, pkg)
		.then(() => {
			notifications.success(`${pkg} successfully disabled`);
		})
		.catch((e) => {
			notifications.error(`error disabling ${pkg} - ${JSON.stringify(e)}`);
		});
}

export function uninstallPackage(pkg: string) {
	let user = get(selectedUserStore);
	console.log(user, ' selecte user ', pkg);
	if (!user) {
		return setErrorModal('user is not selected');
	}

	adbUninstallPackage(user.device_id, user.id, pkg)
		.then(() => {
			notifications.success(`${pkg} successfully uninstalled`);
		})
		.catch((e) => {
			notifications.error(`error uninstalling ${pkg} - ${JSON.stringify(e)}`);
		});
}

export function enablePackage(pkg: string) {
	let user = get(selectedUserStore);
	if (!user) {
		return setErrorModal('user is not selected');
	}
	notifications.info(`enabling package: {pkg} - ${user.name} ${pkg}`);

	adbEnablePackage(user.device_id, user.id, pkg)
		.then(() => {
			notifications.success(`${pkg} successfully enabled`);
		})
		.catch((e) => {
			notifications.error(`error enabling ${pkg} - ${JSON.stringify(e)}`);
		});
}

export function installPackage(pkg: string) {
	let user = get(selectedUserStore);
	console.log(user, ' selecte user ', pkg);
	if (!user) {
		return setErrorModal('user is not selected');
	}
	notifications.info(`installing package: {pkg} - ${user.name} ${pkg}`);

	adb_install_package(user.device_id, user.id, pkg)
		.then(() => {
			notifications.success(`${pkg} successfully installed`);
		})
		.catch((e) => {
			notifications.error(`error installing ${pkg} - ${JSON.stringify(e)}`);
		});
}
