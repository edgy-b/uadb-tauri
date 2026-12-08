use crate::adb_commands::{self, AdbCommand, AdbShell};
use anyhow::{anyhow, Error, Result};
use lazy_static::lazy_static;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::{fmt::Display, str::FromStr};
use log::info;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PackageState {
    Disabled,
    Enabled,
    Hidden,
    Uninstalled,
}

impl Display for PackageState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PackageState::Disabled => write!(f, "disabled"),
            PackageState::Enabled => write!(f, "enabled"),
            PackageState::Hidden => write!(f, "hidden"),
            PackageState::Uninstalled => write!(f, "uninstalled"),
        }
    }
}

impl FromStr for PackageState {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let lowercased = s.to_ascii_lowercase();
        match lowercased.as_str() {
            "disabled" => Ok(Self::Disabled),
            "enabled" => Ok(Self::Enabled),
            "hidden" => Ok(Self::Hidden),
            "uninstalled" => Ok(Self::Uninstalled),
            _ => Err(anyhow!("unknown package state {}", lowercased)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PackageType {
    System,
    ThirdParty,
    Unknown,
}

impl Display for PackageType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PackageType::System => write!(f, "system"),
            PackageType::ThirdParty => write!(f, "thirdparty"),
            PackageType::Unknown => write!(f, "unknown"),
        }
    }
}

impl FromStr for PackageType {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let lowercased = s.to_ascii_lowercase();
        match lowercased.as_str() {
            "system" => Ok(Self::System),
            "thirdparty" => Ok(Self::ThirdParty),
            "unknown" => Ok(Self::Unknown),
            _ => Err(anyhow!("unsupported package type {}", lowercased)),
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Package {
    pub name: String,
    state: PackageState,
    package_type: PackageType,
    package_prefix: String,
}

impl Package {
    pub fn set_state(&mut self, s: PackageState) {
        self.state = s;
    }
}

pub trait ListPackages {
    fn list_packages(&self, device_id: String, user_id: String) -> Result<Vec<Package>>;
}

pub trait DisablePackage {
    fn disable_package(
        &self,
        device_id: String,
        user_id: String,
        pkg: String,
        clear_pkg: bool,
    ) -> Result<()>;
}

pub trait EnablePackage {
    fn enable_package(&self, device_id: String, user_id: String, pkg: String) -> Result<()>;
}

const LIST_ALL_PACKAGES_INCLUDING_UNINSTALLED: &str = "pm list packages -u -f";
const LIST_SYSTEM_PACKAGES: &str = "pm list packages -u -s";
const LIST_THIRD_PARTY_PACKAGES: &str = "pm list packages -u -3";
const LIST_ENABLED_PACKAGES: &str = "pm list packages -e";
const LIST_DISABLED_PACKAGES: &str = "pm list packages -d";
const LIST_UNINSTALLED_DISABLED_PACKAGES: &str = "pm list packages -u";

#[derive(Debug)]
pub struct AdbTerminalImpl<F>
where
    F: AdbCommand + ?Sized, // TODO: Factory with closures?
{
    adb_command: F,
}

impl AdbTerminalImpl<AdbShell> {
    pub fn new(adb_path: String) -> Self {
        Self {
            adb_command: AdbShell::new(adb_path),
        }
    }
}

struct PackageAttribs {
    package_path: String,
}

impl PackageAttribs {
    fn package_prefix(&self) -> String {
        let splits: Vec<&str> = self.package_path.splitn(4, "/").collect();
        return splits[..3].join("/");
    }
}

lazy_static! {
    static ref PACKAGE_PARSE_REGEX: Regex = Regex::new(r"(.*)\.apk\=(.*)").unwrap();
}

impl AdbTerminalImpl<AdbShell> {
    pub fn list_packages(&self, device_id: String, user_id: String) -> Result<Vec<Package>> {
        let shell_command = adb_commands::for_device(&self.adb_command.clone(), device_id.to_owned());

        let (
            mut all_pkg,
            mut enabled_pkg,
            mut disabled_pkg,
            mut sys_pkg,
            mut tpp_pkg,
            mut uninstalled_disabled_pkg,
        ): (
            HashMap<String, PackageAttribs>,
            HashSet<String>,
            HashSet<String>,
            HashSet<String>,
            HashSet<String>,
            HashSet<String>,
        ) = (
            HashMap::new(),
            HashSet::new(),
            HashSet::new(),
            HashSet::new(),
            HashSet::new(),
            HashSet::new(),
        );

        let (
            cmd_enabled_pkg,
            cmd_disabled_pkg,
            cmd_system_pkg,
            cmd_tpp_pkg,
            cmd_uninstalled_disabled_pkg,
        ) = (
            shell_command
                .clone()
                .args(&[LIST_ENABLED_PACKAGES, "--user", &user_id]),
            shell_command
                .clone()
                .args(&[LIST_DISABLED_PACKAGES, "--user", &user_id]),
            shell_command
                .clone()
                .args(&[LIST_SYSTEM_PACKAGES, "--user", &user_id]),
            shell_command
                .clone()
                .args(&[LIST_THIRD_PARTY_PACKAGES, "--user", &user_id]),
            shell_command
                .clone()
                .args(&[LIST_UNINSTALLED_DISABLED_PACKAGES, "--user", &user_id]),
        );

        fn callback(container: &mut HashSet<String>) -> impl FnMut(String) -> Result<()> + '_ {
            let parser = |s: String| -> Result<()> {
                let ot = s.replace("package:", "");
                for l in ot.lines() {
                    container.insert(l.to_string());
                }
                return Ok(());
            };
            return parser;
        }

        let res =
            Self::execute_list_all_with_fallback(&shell_command, user_id.to_owned(), &mut all_pkg)
                .and_then(|_| {
                    Self::_execute_and_parse(&cmd_enabled_pkg, callback(&mut enabled_pkg))
                })
                .and_then(|_| {
                    Self::_execute_and_parse(&cmd_disabled_pkg, callback(&mut disabled_pkg))
                })
                .and_then(|_| Self::_execute_and_parse(&cmd_system_pkg, callback(&mut sys_pkg)))
                .and_then(|_| Self::_execute_and_parse(&cmd_tpp_pkg, callback(&mut tpp_pkg)))
                .and_then(|_| {
                    Self::_execute_and_parse(
                        &cmd_uninstalled_disabled_pkg,
                        callback(&mut uninstalled_disabled_pkg),
                    )
                });

        match res {
            Err(e) => {
                return Err(e.into());
            }
            Ok(_) => {}
        }

        let mut pkgs: Vec<Package> = vec![];

        for (pname, pattrib) in all_pkg.iter() {
            let mut pstate = PackageState::Hidden;

            if enabled_pkg.contains(pname) {
                pstate = PackageState::Enabled;
            } else if disabled_pkg.contains(pname) {
                pstate = PackageState::Disabled;
            } else if uninstalled_disabled_pkg.contains(pname) {
                pstate = PackageState::Uninstalled
            }

            let mut package_type: PackageType = PackageType::Unknown;
            if sys_pkg.contains(pname) {
                package_type = PackageType::System
            } else if tpp_pkg.contains(pname) {
                package_type = PackageType::ThirdParty
            }

            pkgs.push(Package {
                name: pname.to_string(),
                state: pstate,
                package_type: package_type,
                package_prefix: pattrib.package_prefix(),
            })
        }

        pkgs.sort_by(|a, b| a.name.cmp(&b.name));

        return Ok(pkgs);
    }

    pub fn disable_package(
        &self,
        device_id: String,
        user_id: String,
        pkg: String,
    ) -> Result<()> {
        let shell_command = adb_commands::for_device(&self.adb_command.clone(), device_id.to_owned());

        let (cmd_disable_pkg, cmd_fstop_pkg) = (
            shell_command
                .clone()
                .args(["pm disable-user", "--user", &user_id, &pkg.to_owned()]),
            shell_command
                .clone()
                .args(["am force-stop", "--user", &user_id, &pkg.to_owned()]),
        );

        Self::_execute_and_parse(&cmd_disable_pkg, |s| {
            if s.contains(&format!(
                "Package {} new state: disabled-user",
                pkg.to_owned()
            )) {
                return Ok(());
            }
            return Err(anyhow!(s));
        })
        .and_then(|_| {
            Self::_execute_and_parse(&cmd_fstop_pkg, |s| {
                if s.is_empty() {
                    return Ok(());
                }
                return Err(anyhow!(s));
            })
        })?;

        return Ok(());
    }

    pub fn enable_package(&self, device_id: String, user_id: String, pkg: String) -> Result<()> {
        let shell_command = adb_commands::for_device(&self.adb_command.clone(), device_id.to_owned());

        let cmd_enable_pkg = shell_command.args(["pm enable", "--user", &user_id, &pkg.to_owned()]);

        Self::_execute_and_parse(&cmd_enable_pkg, |s| {
            if s.contains(&format!("Package {} new state: enabled", pkg.to_owned())) {
                return Ok(());
            }
            return Err(anyhow!(s));
        })?;

        return Ok(());
    }

    pub fn uninstall_package(&self, device_id: String, user_id: String, pkg: String) -> Result<()> {
        let shell_command = adb_commands::for_device(&self.adb_command.clone(), device_id.to_owned());

        let cmd_uninstall_pkg = shell_command.args(["pm uninstall", "--user", &user_id, &pkg.to_owned()]);

        info!("cmd_uninstall_pkg {:?}", cmd_uninstall_pkg);

        Self::_execute_and_parse(&cmd_uninstall_pkg, |s| {
            if s.contains(&format!("Success")) {
                return Ok(());
            }
            return Err(anyhow!(s));
        })?;

        return Ok(());
    }

    pub fn install_package(&self, device_id: String, user_id: String, pkg: String) -> Result<()> {
        let shell_command = adb_commands::for_device(&self.adb_command.clone(), device_id.to_owned());

        let cmd_enable_pkg = shell_command.args([
            "cmd package install-existing",
            "--user",
            &user_id,
            &pkg.to_owned(),
        ]);

        Self::_execute_and_parse(&cmd_enable_pkg, |s| {
            if s.contains(&format!("Package {} new state: enabled", pkg.to_owned())) {
                return Ok(());
            }
            return Err(anyhow!(s));
        })?;

        return Ok(());
    }

    fn execute_list_all_with_fallback<'a, T: AdbCommand + Clone>(
        cmd: &'a T,
        user_id: String,
        mut container: &mut HashMap<String, PackageAttribs>,
    ) -> Result<()> {
        let (cmd_all_pkg, cmd_all_package_user0_fallback, cmd_all_package_user_fallback) = (
            cmd.clone().args([LIST_ALL_PACKAGES_INCLUDING_UNINSTALLED]),
            cmd.clone()
                .args([LIST_ALL_PACKAGES_INCLUDING_UNINSTALLED, "--user", "0"]),
            cmd.clone()
                .args([LIST_ALL_PACKAGES_INCLUDING_UNINSTALLED, "--user", &user_id]),
        );

        fn callback(
            container: &mut HashMap<String, PackageAttribs>,
        ) -> impl FnMut(String) -> Result<()> + '_ {
            let parser = |s: String| -> Result<()> {
                let ot = s.replace("package:", "");
                for l in ot.lines() {
                    let caps = PACKAGE_PARSE_REGEX.captures(l).unwrap();
                    container.insert(
                        caps.get(2).unwrap().as_str().to_string(),
                        PackageAttribs {
                            package_path: caps.get(1).unwrap().as_str().to_string(),
                        },
                    );
                }
                return Ok(());
            };
            return parser;
        }

        return Self::_execute_and_parse(&cmd_all_pkg, callback(&mut container))
            .or_else(|e| {
                if !e
                    .to_string()
                    .contains("Shell does not have permission to access user")
                {
                    return Err(e);
                }
                Self::_execute_and_parse(&cmd_all_package_user0_fallback, callback(&mut container))
            })
            .or_else(|e| {
                if !e
                    .to_string()
                    .contains("Shell does not have permission to access user")
                {
                    return Err(e);
                }
                Self::_execute_and_parse(&cmd_all_package_user_fallback, callback(&mut container))
            });
    }

    fn _execute_and_parse<'a, T: AdbCommand>(
        cmd: &'a T,
        mut parser: impl FnMut(String) -> Result<()>,
    ) -> Result<()> {
        let res = cmd.execute();
        match res {
            Err(e) => {
                return Err(e.into());
            }
            Ok(o) => {
                return parser(o);
            }
        }
    }
}
