use std::process::Command;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

use log::info;

pub trait AdbCommand: Sized {
    fn execute(&self) -> Result<String, AdbError>;
    fn arg<S: AsRef<str>>(self, arg: S) -> Self;
    fn args<I, S>(self, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let mut shell = self;
        for arg in args {
            shell = shell.arg(arg);
        }
        shell
    }

    fn arg_prepend<S: AsRef<str>>(self, arg: S) -> Self;
    fn args_prepend<I, S>(self, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let mut shell = self;
        for arg in args {
            shell = shell.arg_prepend(arg);
        }
        shell
    }
}

#[derive(Debug, thiserror::Error)]
pub enum AdbError {
    #[error("ADB error, issue: {0}")]
    Unknown(String),
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct AdbRaw {
    cmd_str: String,
    argsv: Vec<String>,
}

impl AdbRaw {
    pub fn new(adb_path: String) -> Self {
        let mut cmd_str = "adb";
        if !adb_path.is_empty() {
            cmd_str = adb_path.as_str();
        }
        Self {
            cmd_str: cmd_str.to_string(),
            argsv: vec![],
        }
    }
}

impl AdbCommand for AdbRaw {
    fn arg<T: AsRef<str>>(self, arg: T) -> Self {
        let mut shell = self;
        shell.argsv.push(arg.as_ref().to_owned());
        return shell;
    }

    fn arg_prepend<T: AsRef<str>>(self, arg: T) -> Self {
        let mut shell = self;
        shell.argsv.insert(0, arg.as_ref().to_owned());
        return shell;
    }

    fn execute(&self) -> Result<String, AdbError> {
        let mut command = Command::new(self.cmd_str.to_owned());
        command.args(self.argsv.to_vec());

        info!("Command execute {:?}", command);

        // prevents cmd window opening
        #[cfg(target_os = "windows")]
        let command = command.creation_flags(0x08000000);

        match command.output() {
            Err(error) => Err(AdbError::Unknown(error.to_string())),
            Ok(ok) => {
                if ok.status.success() {
                    Ok(String::from_utf8(ok.stdout)
                        .map_err(|error| AdbError::Unknown(error.to_string()))?
                        .trim_end()
                        .to_string())
                } else {
                    let stdout = String::from_utf8(ok.stdout)
                        .map_err(|error| AdbError::Unknown(error.to_string()))?
                        .trim_end()
                        .to_string();
                    let stderr = String::from_utf8(ok.stderr)
                        .map_err(|err| AdbError::Unknown(err.to_string()))?
                        .trim_end()
                        .to_string();

                    let err = if stdout.is_empty() { stderr } else { stdout };
                    Err(AdbError::Unknown(err.to_string()))
                }
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct AdbShell {
    adb_raw: AdbRaw,
}

impl AdbShell {
    pub fn new(adb_path: String) -> Self {
        let adbr = AdbRaw::new(adb_path).arg("shell");
        Self { adb_raw: adbr }
    }
}

impl AdbCommand for AdbShell {
    fn arg<T: AsRef<str>>(self, arg: T) -> Self {
        let mut shell = self;
        shell.adb_raw = shell.adb_raw.arg(arg.as_ref());
        return shell;
    }

    fn arg_prepend<T: AsRef<str>>(self, arg: T) -> Self {
        let mut shell = self;
        shell.adb_raw = shell.adb_raw.arg_prepend(arg.as_ref());
        return shell;
    }

    fn execute(&self) -> Result<String, AdbError> {
        return self.adb_raw.execute();
    }
}

pub fn for_device<'a, T: AdbCommand + Clone>(adb_command: &'a T, device_id: String) -> T {
    return adb_command
        .clone()
        .args_prepend(vec!["-s", &device_id].into_iter().rev());
}
