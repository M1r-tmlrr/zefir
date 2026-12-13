
use crate::backup::Backup;
use crate::tweaks::{self, Reg};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

const NO_WINDOW: u32 = 0x0800_0000;

pub const BLOCK: Reg = Reg {
    hklm: true,
    path: r"SOFTWARE\Policies\Microsoft\EdgeUpdate",
    name: "Install{56EB18F8-B008-4CBD-B6D2-8C97FE7E9062}",
    on: 0,
    text: None,
};

const ALLOW: Reg = Reg { hklm: true, path: r"SOFTWARE\WOW6432Node\Microsoft\EdgeUpdateDev", name: "AllowUninstall", on: 1, text: None };

#[derive(Clone, Default)]
pub struct Info {
    pub version: Option<String>,
    pub webview: Option<String>,
    pub blocked: bool,
    pub webview_blocked: bool,
}

fn x86() -> PathBuf {
    std::env::var_os("ProgramFiles(x86)").map(PathBuf::from).unwrap_or_else(|| r"C:\Program Files (x86)".into())
}

fn version_in(dir: &Path) -> Option<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.split('.').count() == 4 && n.split('.').all(|p| p.parse::<u32>().is_ok()))
        .collect();
    v.sort_by_key(|n| n.split('.').map(|p| p.parse::<u32>().unwrap_or(0)).collect::<Vec<_>>());
    v.pop()
}

fn app_dir() -> PathBuf {
    x86().join(r"Microsoft\Edge\Application")
}

pub fn info() -> Info {
    let dir = app_dir();
    let version = dir.join("msedge.exe").exists().then(|| version_in(&dir)).flatten();
    Info {
        version,
        webview: webview_present().then(|| version_in(&webview_dir())).flatten(),
        blocked: tweaks::read(&BLOCK) == Some(0),
        webview_blocked: tweaks::read(&BLOCK_WEBVIEW) == Some(0),
    }
}

fn set_reg(r: &Reg, backup: &mut Backup) -> Result<(), String> {
    backup.regs.entry(tweaks::reg_id(r)).or_insert_with(|| tweaks::read(r));
    tweaks::root(r.hklm)
        .create_subkey(r.path)
        .and_then(|(k, _)| k.set_value(r.name, &r.on))
        .map_err(|e| format!("{}: {e}", r.name))
}

fn run_setup(setup: &Path) -> Option<i32> {
    Command::new(setup)
        .args(["--uninstall", "--msedge", "--channel=stable", "--system-level", "--verbose-logging", "--force-uninstall"])
        .creation_flags(NO_WINDOW)
        .status()
        .ok()
        .and_then(|s| s.code())
}

pub fn uninstall(block: bool, backup: &mut Backup) -> Result<(), String> {
    let dir = app_dir();
    let version = version_in(&dir).ok_or("Edge bu bilgisayarda kurulu değil")?;
    let setup = dir.join(&version).join(r"Installer\setup.exe");
    if !setup.exists() {
        return Err("Edge'in kaldırma programı bulunamadı".into());
    }
    if block {
        set_reg(&BLOCK, backup)?;
    }
    set_reg(&ALLOW, backup)?;
    backup.save();

    let _ = Command::new("taskkill").args(["/IM", "msedge.exe", "/F", "/T"]).creation_flags(NO_WINDOW).status();
    let mut code = run_setup(&setup);

    if dir.join("msedge.exe").exists() {
        let legacy = PathBuf::from(std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into()))
            .join(r"SystemApps\Microsoft.MicrosoftEdge_8wekyb3d8bbwe");
        let stub = legacy.join("MicrosoftEdge.exe");
        let made = !stub.exists() && std::fs::create_dir_all(&legacy).is_ok() && std::fs::write(&stub, b"").is_ok();
        code = run_setup(&setup);
        if made {
            let _ = std::fs::remove_file(&stub);
        }
    }

    if dir.join("msedge.exe").exists() {
        return Err(format!(
            "Edge kaldırılamadı (kaldırıcı kodu {}). Bu Edge sürümü kaldırılmaya izin vermiyor olabilir",
            code.map_or("yok".into(), |c| c.to_string())
        ));
    }
    Ok(())
}

pub const BLOCK_WEBVIEW: Reg = Reg {
    hklm: true,
    path: r"SOFTWARE\Policies\Microsoft\EdgeUpdate",
    name: "Install{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}",
    on: 0,
    text: None,
};

fn webview_dir() -> PathBuf {
    x86().join(r"Microsoft\EdgeWebView\Application")
}

fn webview_present() -> bool {
    let dir = webview_dir();
    version_in(&dir).is_some_and(|v| dir.join(v).join("msedgewebview2.exe").exists())
}

pub fn uninstall_webview(block: bool, backup: &mut Backup) -> Result<(), String> {
    let dir = webview_dir();
    let version = version_in(&dir).ok_or("WebView2 bu bilgisayarda kurulu değil")?;
    let setup = dir.join(&version).join(r"Installer\setup.exe");
    if !setup.exists() {
        return Err("WebView2'nin kaldırma programı bulunamadı".into());
    }
    if block {
        set_reg(&BLOCK_WEBVIEW, backup)?;
    }
    set_reg(&ALLOW, backup)?;
    backup.save();

    let _ = Command::new("taskkill").args(["/IM", "msedgewebview2.exe", "/F", "/T"]).creation_flags(NO_WINDOW).status();
    let code = Command::new(&setup)
        .args(["--uninstall", "--msedgewebview", "--system-level", "--verbose-logging", "--force-uninstall"])
        .creation_flags(NO_WINDOW)
        .status()
        .ok()
        .and_then(|s| s.code());
    if webview_present() {
        return Err(format!(
            "WebView2 kaldırılamadı (kaldırıcı kodu {})",
            code.map_or("yok".into(), |c| c.to_string())
        ));
    }
    Ok(())
}

pub fn reinstall_webview(backup: &mut Backup) -> Result<(), String> {
    let id = tweaks::reg_id(&BLOCK_WEBVIEW);
    let old = backup.regs.remove(&id).flatten();
    tweaks::restore_reg(&id, old)?;
    backup.save();

    let file = std::env::temp_dir().join("MicrosoftEdgeWebview2Setup.exe");
    let ok = Command::new("curl.exe")
        .args(["-sSL", "-o"])
        .arg(&file)
        .arg("https://go.microsoft.com/fwlink/p/?LinkId=2124703")
        .creation_flags(NO_WINDOW)
        .status()
        .is_ok_and(|s| s.success());
    if !ok {
        return Err("WebView2 kurulumu indirilemedi; internet bağlantısını kontrol et".into());
    }
    let status = Command::new(&file).args(["/silent", "/install"]).creation_flags(NO_WINDOW).status();
    let _ = std::fs::remove_file(&file);
    match status {
        Ok(_) if webview_present() => Ok(()),
        _ => Err("WebView2 kurulamadı".into()),
    }
}
