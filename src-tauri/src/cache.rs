use anyhow::Ok;

use crate::config;
use crate::store;
use anyhow::anyhow;

#[derive(Debug)]
pub struct Cache {
    pub devices_store: store::Store,
    config: Option<config::Config>,
}

impl Cache {
    pub fn new() -> Self {
        return Self {
            devices_store: store::Store::new(),
            config: None,
        };
    }

    pub fn get_config(&mut self) -> anyhow::Result<config::Config> {
        if self.config.is_none() {
            let config = config::Config::load_configuration_file();
            self.set_config(config);
        }

        match &self.config {
            Some(c) => Ok(c.clone()),
            None => Err(anyhow!("cache: config not found")),
        }
    }

    pub fn set_config(&mut self, config: config::Config) {
        self.config = Some(config)
    }
}
