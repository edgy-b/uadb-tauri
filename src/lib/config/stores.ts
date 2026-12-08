import { sadErrorStore } from '$lib/error/stores';
import { invoke } from '@tauri-apps/api/core';
import { writable, type Writable } from 'svelte/store';
import { info } from '@tauri-apps/plugin-log';
import type { Config } from '$lib/config/models';

export function createConfigStore() {
	let store: Writable<Config | null> = writable(null);

	const { subscribe, set: _set } = store;

	function set(c: Config) {
		console.log(c, ' set config ');
		
		info(`invoking update_config ${JSON.stringify(c)}`);

		invoke('update_config', { config: c })
			.then(() => {
				_set(c);
			})
			.catch((e) => {
				sadErrorStore.setError(`unable to update config: ${e}`);
			});
	}

	return {
		set,
		subscribe,
		init: async () => {
			console.log(' init config ');
			
			try {
				let res: Config = await invoke('get_config');
				console.log(res, ' res ');
				
				set(res);
			} catch (error) {
				console.error(error);
				sadErrorStore.setError(`unable to load config: ${error}`);
			}
		}
	};
}

export const configStore = createConfigStore();