//! Everything written outside the data folder: starting with Windows and the installed copy.
//! All of it belongs to the current user and can be undone.
use crate::win::{call, Call};
use smooth_core::i18n::tr;
use smooth_core::APP;
use smooth_platform::{apps, taskbar, util};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;
use windows::core::{w, Error, HSTRING};
use windows::Win32::Foundation::E_FAIL;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows::Win32::System::Registry::HKEY_CURRENT_USER;
use windows::Win32::System::Threading::CREATE_NO_WINDOW;
use windows::Win32::UI::WindowsAndMessaging::*;

type Done = windows::core::Result<()>;

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// Task Manager's switch for it.
const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
const REMOVE: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\HAXE";
const TASK: &str = "HAXE";

fn exe() -> PathBuf {
    std::env::current_exe().unwrap_or_default()
}
fn wrong(m: impl std::fmt::Display) -> Error {
    Error::new(E_FAIL, m.to_string())
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&apos;")
}

fn current_user() -> String {
    let user = std::env::var("USERNAME").unwrap_or_default();
    let domain = std::env::var("USERDOMAIN").unwrap_or_default();
    if user.is_empty() {
        String::new()
    } else if domain.is_empty() {
        user
    } else {
        format!("{domain}\\{user}")
    }
}

fn task_xml(target: &Path, user: &str) -> String {
    let cmd = xml_escape(&format!("\"{}\"", target.display()));
    let dir = target.parent().map(|p| xml_escape(&p.display().to_string())).unwrap_or_default();
    let user_tag = if user.is_empty() { String::new() } else { format!("      <UserId>{}</UserId>\r\n", xml_escape(user)) };
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-16\"?>\r\n\
<Task version=\"1.4\" xmlns=\"http://schemas.microsoft.com/windows/2004/02/mit/task\">\r\n\
  <Principals>\r\n\
    <Principal id=\"Author\">\r\n\
{user_tag}\
      <LogonType>InteractiveToken</LogonType>\r\n\
      <RunLevel>LeastPrivilege</RunLevel>\r\n\
    </Principal>\r\n\
  </Principals>\r\n\
  <Settings>\r\n\
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>\r\n\
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>\r\n\
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>\r\n\
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>\r\n\
    <Priority>5</Priority>\r\n\
    <StartWhenAvailable>true</StartWhenAvailable>\r\n\
    <UseUnifiedSchedulingEngine>true</UseUnifiedSchedulingEngine>\r\n\
  </Settings>\r\n\
  <Triggers>\r\n\
    <LogonTrigger>\r\n\
      <Enabled>true</Enabled>\r\n\
{user_tag}\
    </LogonTrigger>\r\n\
  </Triggers>\r\n\
  <Actions Context=\"Author\">\r\n\
    <Exec>\r\n\
      <Command>{cmd}</Command>\r\n\
      <WorkingDirectory>{dir}</WorkingDirectory>\r\n\
    </Exec>\r\n\
  </Actions>\r\n\
</Task>\r\n"
    )
}

fn encode_utf16le_bom(s: &str) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(2 + s.len() * 2);
    bytes.extend_from_slice(&[0xFF, 0xFE]);
    for u in s.encode_utf16() {
        bytes.extend_from_slice(&u.to_le_bytes());
    }
    bytes
}

fn create_task(target: &Path) -> Done {
    let tmp = std::env::temp_dir().join(format!("haxe-task-{}.xml", std::process::id()));
    std::fs::write(&tmp, encode_utf16le_bom(&task_xml(target, &current_user()))).map_err(wrong)?;
    let out = Command::new("schtasks.exe").args(["/Create", "/TN", TASK, "/XML"]).arg(&tmp).arg("/F").creation_flags(CREATE_NO_WINDOW.0).output();
    let _ = std::fs::remove_file(&tmp);
    let out = out.map_err(wrong)?;
    if out.status.success() {
        Ok(())
    } else {
        Err(wrong(String::from_utf8_lossy(&out.stderr).trim()))
    }
}

fn delete_task() {
    let _ = Command::new("schtasks.exe").args(["/Delete", "/TN", TASK, "/F"]).creation_flags(CREATE_NO_WINDOW.0).output();
}

fn task_enabled() -> bool {
    let Ok(out) = Command::new("schtasks.exe").args(["/Query", "/TN", TASK, "/FO", "LIST"]).creation_flags(CREATE_NO_WINDOW.0).output() else {
        return false;
    };
    if !out.status.success() {
        return false;
    }
    let text = String::from_utf8_lossy(&out.stdout).to_lowercase();
    !text.contains("disabled") && !text.contains("devre dışı")
}

fn reg_autostart() -> bool {
    let off = util::reg_bytes(HKEY_CURRENT_USER, APPROVED, APP).is_some_and(|b| b.first().is_some_and(|b| b & 1 != 0));
    !off && util::reg_text(HKEY_CURRENT_USER, RUN, APP).is_some()
}

pub fn autostart() -> bool {
    task_enabled() || reg_autostart()
}

fn set_autostart_for(target: &Path, on: bool) -> Done {
    util::reg_delete(HKEY_CURRENT_USER, APPROVED, APP);
    if on {
        if create_task(target).is_ok() {
            util::reg_delete(HKEY_CURRENT_USER, RUN, APP);
            Ok(())
        } else {
            util::reg_set_text(HKEY_CURRENT_USER, RUN, APP, &format!("\"{}\"", target.display()))
        }
    } else {
        delete_task();
        util::reg_delete(HKEY_CURRENT_USER, RUN, APP);
        Ok(())
    }
}

pub fn set_autostart(on: bool) -> Done {
    set_autostart_for(&exe(), on)
}

fn folder(var: &str, rest: &str) -> PathBuf {
    PathBuf::from(std::env::var_os(var).unwrap_or_default()).join(rest)
}
fn home() -> PathBuf {
    folder("LOCALAPPDATA", r"Programs\HAXE")
}
fn shortcut() -> PathBuf {
    folder("APPDATA", r"Microsoft\Windows\Start Menu\Programs\HAXE.lnk")
}

/// Ask the running copy to leave, and wait until its file is free.
fn stop(file: &Path) -> Done {
    call(Call::Quit);
    for _ in 0..60 {
        if !file.exists() || std::fs::OpenOptions::new().write(true).open(file).is_ok() {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Err(wrong(tr("HAXE is still running")))
}

/// Copy this program to the user's programs, with a shortcut and an entry in Installed apps.
pub fn install() -> Done {
    // Shortcuts are written by a COM object.
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()? };
    let (from, to) = (exe(), home().join("haxe.exe"));
    if from != to {
        stop(&to)?;
        std::fs::create_dir_all(home()).map_err(wrong)?;
        std::fs::copy(&from, &to).map_err(wrong)?;
    }
    let path = to.to_string_lossy();
    apps::write_link(&shortcut(), &path, "", tr("A shell for Windows 11"))?;
    let size = to.metadata().map(|m| m.len() / 1024).unwrap_or(0) as u32;
    for (k, v) in [
        ("DisplayName", APP),
        ("DisplayVersion", env!("CARGO_PKG_VERSION")),
        ("Publisher", env!("CARGO_PKG_AUTHORS")),
        ("DisplayIcon", &path),
        ("InstallLocation", &home().to_string_lossy()),
        ("UninstallString", &format!("\"{path}\" --uninstall")),
    ] {
        util::reg_set_text(HKEY_CURRENT_USER, REMOVE, k, v)?;
    }
    for (k, v) in [("EstimatedSize", size), ("NoModify", 1), ("NoRepair", 1)] {
        util::reg_set_u32(HKEY_CURRENT_USER, REMOVE, k, v)?;
    }
    if from != to {
        // From now on Windows starts the installed copy, not the downloaded one.
        if autostart() {
            let _ = set_autostart_for(&to, true);
        }
        Command::new(&to).spawn().map_err(wrong)?;
    }
    Ok(())
}

/// After an update: *Installed apps* in Windows should show the version that is there now.
#[allow(dead_code)]
pub fn refresh() {
    let to = home().join("haxe.exe");
    if exe() != to || util::reg_text(HKEY_CURRENT_USER, REMOVE, "DisplayVersion").is_none() {
        return;
    }
    let size = to.metadata().map(|m| m.len() / 1024).unwrap_or(0) as u32;
    let _ = util::reg_set_text(HKEY_CURRENT_USER, REMOVE, "DisplayVersion", env!("CARGO_PKG_VERSION"));
    let _ = util::reg_set_u32(HKEY_CURRENT_USER, REMOVE, "EstimatedSize", size);
}

/// Undo all of it. Settings and lists are deleted only when the user says so.
pub fn uninstall() -> Done {
    let ask = |text: &str, kind| unsafe { MessageBoxW(None, &HSTRING::from(text), &HSTRING::from(APP), kind | MB_SETFOREGROUND) };
    if ask(tr("Remove HAXE from this computer?"), MB_YESNO | MB_ICONQUESTION) != IDYES {
        return Ok(());
    }
    let to = home().join("haxe.exe");
    call(Call::Quit);
    std::thread::sleep(Duration::from_millis(1500));
    taskbar::restore();
    set_autostart(false)?;
    let _ = std::fs::remove_file(shortcut());
    crate::update::clean_beside(&to);
    util::reg_delete_tree(HKEY_CURRENT_USER, REMOVE);
    // A folder chosen by a variable may hold more than our files.
    let ours = std::env::var_os("HAXE_HOME").is_none() && std::env::var_os("SMOOTH_HOME").is_none() && util::data_dir().exists();
    if ours && ask(tr("Delete your settings, notes and lists too?"), MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2) == IDYES {
        let _ = std::fs::remove_dir_all(util::data_dir());
    } else if ours {
        smooth_core::store::forget(&util::data_dir());
    }
    ask(tr("HAXE has been removed."), MB_OK | MB_ICONINFORMATION);
    if exe() == to {
        // A running program cannot delete itself, so a command does it a moment later:
        // this one file, and its folder if nothing else is in it.
        let line = format!("/C ping -n 4 127.0.0.1 >nul & del /q \"{}\" & rmdir \"{}\"", to.display(), home().display());
        Command::new("cmd.exe").raw_arg(line).current_dir(std::env::temp_dir()).creation_flags(CREATE_NO_WINDOW.0).spawn().map_err(wrong)?;
    } else {
        let _ = std::fs::remove_file(&to);
        let _ = std::fs::remove_dir(home());
    }
    Ok(())
}

pub fn failed(e: &Error) {
    if std::env::var_os("HAXE_TEST").is_some() || std::env::var_os("SMOOTH_TEST").is_some() {
        return eprintln!("{e}");
    }
    unsafe {
        MessageBoxW(None, &HSTRING::from(e.message()), w!("HAXE"), MB_OK | MB_ICONERROR);
    }
}

// Offline build: Claude Code config editing and shell forwarding are disabled.

pub fn claude_ready() -> bool {
    false
}

#[allow(dead_code)]
pub fn claude_setup() -> Result<(), String> {
    Err("Offline build: Claude integration disabled".into())
}

#[allow(dead_code)]
pub fn claude_undo() -> Result<(), String> {
    Ok(())
}

#[allow(dead_code)]
pub fn claude_line() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task_xml_escapes_paths_and_has_no_delay() {
        let p = Path::new(r"C:\Program Files\A & B\haxe.exe");
        let xml = task_xml(p, r"HAXE\USER");
        assert!(xml.contains("<LogonTrigger>"));
        assert!(!xml.contains("<Delay>"));
        assert!(xml.contains("<UserId>HAXE\\USER</UserId>"));
        assert!(xml.contains("<LogonType>InteractiveToken</LogonType>"));
        assert!(xml.contains("<Priority>5</Priority>"));
        assert!(xml.contains("&quot;C:\\Program Files\\A &amp; B\\haxe.exe&quot;"));
        assert!(xml.contains("<WorkingDirectory>C:\\Program Files\\A &amp; B</WorkingDirectory>"));
    }
}
