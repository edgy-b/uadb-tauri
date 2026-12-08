import { invoke } from '@tauri-apps/api/core';
import { writable } from 'svelte/store';

export function createConfigStore() {
	let store = writable(null);

	const { subscribe, set: _set } = store;

	/**
     * @param {null} c
     */
	function set(c) {
		invoke('update_config', { config: c })
			.then(() => {
				_set(c);
			})
			.catch((e) => {
			});
	}

	return {
		set,
		subscribe,
		init: async () => {
			try {
				let res = await invoke('get_config');
				set(res);
			} catch (error) {
				console.error(error);
			}
		}
	};
}

export const configStore = createConfigStore();