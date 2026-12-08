use crate::adb_commands::{self, AdbCommand, AdbRaw, AdbShell};
use anyhow::{anyhow, Error, Result};
use core::result::Result::Ok;
use serde::{Deserialize, Serialize};
use std::{fmt::Display, str::FromStr};
use log::info;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum DeviceState {
    Device,
    NoDevice,
    Offline,
    Unauthorized,
}

impl Display for DeviceState {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DeviceState::Device => write!(formatter, "device"),
            DeviceState::NoDevice => write!(formatter, "no device"),
            DeviceState::Offline => write!(formatter, "offline"),
            DeviceState::Unauthorized => write!(formatter, "unauthorized"),
        }
    }
}

impl FromStr for DeviceState {
    type Err = Error;

    fn from_str(string: &str) -> Result<Self, Self::Err> {
        let lowercase = string.to_ascii_lowercase();
        match lowercase.as_str() {
            "device" => Ok(Self::Device),
            "no device" => Ok(Self::NoDevice),
            "offline" => Ok(Self::Offline),
            "unauthorized" => Ok(Self::Unauthorized),
            _ => Err(anyhow!("unknown device state {}", lowercase)),
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Device {
    pub id: String,
    pub make: String,
    pub model: String,
    pub name: String,
    pub state: DeviceState,
}

pub struct AdbTerminalImpl {
    pub adb_path: String,
}

impl AdbTerminalImpl {
    pub fn list_devices(&self) -> Result<Vec<Device>> {
        let res = AdbRaw::new(self.adb_path.to_owned())
            .arg("devices")
            .execute();
        match res {
            Err(e) => {
                return Err(e.into());
            }
            Ok(o) => {
                let ot = o.replace("List of devices attached", "");
                let ots = ot.trim();

                let devices: Result<Vec<_>> = ots
                    .lines()
                    .map(|s| Self::_parse_device(s))
                    .map(|d| self._set_prop(d))
                    .collect();

                return devices;
            }
        }
    }

    fn _parse_device(s: &str) -> Result<Device> {
        let ss: Vec<&str> = s.split_whitespace().collect();
        if ss.len() < 2 {
            return Err(anyhow!("unable to parse device. input {}", s));
        }
        info!("ss: {:?}", ss);
        return Ok(Device {
            id: ss[0].to_string(),
            make: String::from(""),
            model: String::from(""),
            name: String::from(""),
            state: DeviceState::from_str(ss[1]).unwrap(),
        });
    }

    fn _set_prop(&self, device: Result<Device>) -> Result<Device> {
        match device {
            Err(e) => {
                return Err(e);
            }
            Ok(d) => {
                let shell_cmd: AdbShell = adb_commands::for_device(
                    &AdbShell::new(self.adb_path.to_owned()),
                    d.id.to_owned(),
                );
                let res = shell_cmd.arg("getprop").execute();
                match res {
                    Err(e) => {
                        return Err(e.into());
                    }
                    Ok(o) => {
                        // helper to extract the prop when a match is found
                        let parse_val = |v: &str| {
                            let split = v.split_once(":");

                            match split {
                                Some(s) => s.1
                                    .trim()
                                    .trim_matches(|c| c == '[' || c == ']')
                                    .to_string(),
                                None => String::from("parse err")
                            }
                        };

                        let (mut make, mut model, mut name) =
                            (String::from(""), String::from(""), String::from(""));

                        for l in o.lines() {
                            match l {
                                s if s.contains("ro.product.product.brand") => {
                                    make = parse_val(s);
                                }
                                s if s.contains("ro.product.model") => {
                                    model = parse_val(s);
                                }
                                s if s.contains("ro.product.odm.marketname") => {
                                    name = parse_val(s);
                                }
                                _ => (),
                            }
                        }

                        return Ok(Device {
                            id: d.id.to_owned(),
                            make,
                            model,
                            name,
                            state: d.state,
                        });
                    }
                }
            }
        }
    }
}
