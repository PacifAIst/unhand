//! Starting together with Windows.
//!
//! Unhand runs as administrator, so a program that takes its place would do so
//! too. That is why it first moves into `Program Files`, where only an
//! administrator can change it, and starts from there.

use std::error::Error;
use std::path::PathBuf;
use std::{env, fs, io};

use crate::system::quietly;

const PROGRAM: &str = "unhand.exe";
const PLAN: &str = "start.xml";
const TASK: &str = "Unhand";

/// Whether Unhand starts together with Windows.
pub fn is_on() -> bool {
    home().is_ok_and(|home| home.join(PLAN).exists())
}

pub fn turn_on() -> Result<(), Box<dyn Error>> {
    let home = home()?;
    fs::create_dir_all(&home)?;
    let (here, program) = (env::current_exe()?, home.join(PROGRAM));
    if here != program {
        fs::copy(here, &program)?;
    }
    let plan = home.join(PLAN);
    // The task planner reads UTF-16, starting with this mark.
    let text = plan_for(&program.display().to_string());
    let bytes: Vec<u8> = ['\u{FEFF}']
        .into_iter()
        .chain(text.chars())
        .collect::<String>()
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    fs::write(&plan, bytes)?;
    let done = quietly("schtasks.exe")
        .args(["/Create", "/F", "/TN", TASK, "/XML"])
        .arg(&plan)
        .status()?;
    if done.success() {
        return Ok(());
    }
    let _ = fs::remove_file(plan);
    Err("Windows refused the task".into())
}

/// Puts this Unhand in the place of an older one that starts with Windows.
pub fn refresh() {
    let is_elsewhere = || Some(!env::current_exe().ok()?.starts_with(home().ok()?));
    if is_on() && is_elsewhere() == Some(true) {
        // If it can't be replaced, the older one goes on guarding.
        let _ = turn_on();
    }
}

pub fn turn_off() -> Result<(), Box<dyn Error>> {
    quietly("schtasks.exe")
        .args(["/Delete", "/F", "/TN", TASK])
        .status()?;
    let home = home()?;
    fs::remove_file(home.join(PLAN))?;
    if !env::current_exe()?.starts_with(&home) {
        let _ = fs::remove_file(home.join(PROGRAM));
        let _ = fs::remove_dir(home);
    }
    Ok(())
}

fn home() -> io::Result<PathBuf> {
    env::var_os("ProgramFiles")
        .map(|folder| PathBuf::from(folder).join("Unhand"))
        .ok_or_else(|| io::ErrorKind::NotFound.into())
}

/// Windows' own defaults would stop Unhand when a laptop runs on its battery,
/// and after three days. A guard has to stay, and to come back if it falls over.
fn plan_for(program: &str) -> String {
    let name = |part: &str| env::var(part).unwrap_or_default();
    let user = escape(&format!("{}\\{}", name("USERDOMAIN"), name("USERNAME")));
    let program = escape(program);
    format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <Triggers>
    <LogonTrigger><Enabled>true</Enabled><UserId>{user}</UserId></LogonTrigger>
  </Triggers>
  <Principals>
    <Principal id="Author">
      <UserId>{user}</UserId>
      <LogonType>InteractiveToken</LogonType>
      <RunLevel>HighestAvailable</RunLevel>
    </Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <AllowHardTerminate>true</AllowHardTerminate>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <RestartOnFailure><Interval>PT1M</Interval><Count>999</Count></RestartOnFailure>
    <Priority>4</Priority>
  </Settings>
  <Actions Context="Author">
    <Exec><Command>{program}</Command><Arguments>--quiet</Arguments></Exec>
  </Actions>
</Task>
"#
    )
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
