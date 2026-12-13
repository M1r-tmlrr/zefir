
use crate::backup::Backup;
use crate::services::Risk;
use std::os::windows::process::CommandExt;
use std::process::Command;
use winreg::RegKey;
use winreg::enums::*;

pub struct Reg {
    pub hklm: bool,
    pub path: &'static str,
    pub name: &'static str,
    pub on: u32,
    pub text: Option<&'static str>,
}

pub struct Tweak {
    pub title: &'static str,
    pub what: &'static str,
    pub loses: &'static str,
    pub risk: Risk,
    pub regs: &'static [Reg],
    pub tasks: &'static [&'static str],
    pub kill: &'static [&'static str],
}

const fn lm(path: &'static str, name: &'static str, on: u32) -> Reg {
    Reg { hklm: true, path, name, on, text: None }
}
const fn cu(path: &'static str, name: &'static str, on: u32) -> Reg {
    Reg { hklm: false, path, name, on, text: None }
}

pub const TWEAKS: &[Tweak] = &[
    Tweak {
        title: "Telemetriyi en düşük seviyeye indir",
        what: "Windows'un topladığı tanılama verisini zorunlu asgari seviyeye çeker.",
        loses: "",
        risk: Risk::Safe,
        regs: &[lm(r"SOFTWARE\Policies\Microsoft\Windows\DataCollection", "AllowTelemetry", 0)],
        tasks: &[],
        kill: &[],
    },
    Tweak {
        title: "Telemetri görevlerini kapat",
        what: "Uyumluluk değerlendirici ve müşteri deneyimi programının zamanlanmış taramaları. Arada bir dakikalarca CPU yer.",
        loses: "",
        risk: Risk::Safe,
        regs: &[],
        tasks: &[
            r"\Microsoft\Windows\Application Experience\Microsoft Compatibility Appraiser",
            r"\Microsoft\Windows\Application Experience\ProgramDataUpdater",
            r"\Microsoft\Windows\Customer Experience Improvement Program\Consolidator",
            r"\Microsoft\Windows\Customer Experience Improvement Program\UsbCeip",
            r"\Microsoft\Windows\DiskDiagnostic\Microsoft-Windows-DiskDiagnosticDataCollector",
            r"\Microsoft\Windows\Feedback\Siuf\DmClient",
        ],
        kill: &[],
    },
    Tweak {
        title: "Windows aramasını kapat",
        what: "Başlat'taki arama arayüzünü (SearchHost) ve arkasında hep açık duran WebView2 süreçlerini kapatır (genelde birkaç yüz MB). Selenia gibi kendi araman varsa gereksizdir. WebView2 kaldırılmaz, Epic gibi uygulamalar çalışmaya devam eder.",
        loses: "Başlat menüsünde yazarak arama, Win+S ve görev çubuğu arama kutusu. Dosya Gezgini içindeki arama çalışır.",
        risk: Risk::Careful,
        regs: &[lm(r"SOFTWARE\Policies\Microsoft\Windows\Windows Search", "DisableSearch", 1)],
        tasks: &[],
        kill: &["SearchHost.exe"],
    },
    Tweak {
        title: "Mağaza uygulamaları arka planda çalışmasın",
        what: "Kapattığın Microsoft Store uygulamaları arka planda uyanık kalmaz.",
        loses: "Mail, Telefon Bağlantısı gibi uygulamalar kapalıyken bildirim getirmez.",
        risk: Risk::Careful,
        regs: &[lm(r"SOFTWARE\Policies\Microsoft\Windows\AppPrivacy", "LetAppsRunInBackground", 2)],
        tasks: &[],
        kill: &[],
    },
    Tweak {
        title: "Widget'ları kapat",
        what: "Görev çubuğundaki haber ve hava durumu panosunu ve arkasındaki WebView süreçlerini kaldırır.",
        loses: "Widget panosu.",
        risk: Risk::Safe,
        regs: &[lm(r"SOFTWARE\Policies\Microsoft\Dsh", "AllowNewsAndInterests", 0)],
        tasks: &[],
        kill: &[],
    },
    Tweak {
        title: "Recall ekran görüntülerini kapat",
        what: "Windows'un ekranı düzenli aralıklarla kaydedip yerel yapay zekâyla dizinlemesini durdurur.",
        loses: "Recall zaman çizelgesi.",
        risk: Risk::Safe,
        regs: &[lm(r"SOFTWARE\Policies\Microsoft\Windows\WindowsAI", "DisableAIDataAnalysis", 1)],
        tasks: &[],
        kill: &[],
    },
    Tweak {
        title: "Oyun içi arka plan kaydını kapat",
        what: "Game Bar'ın son anları sürekli kayda alan özelliği. Oyunda GPU ve RAM kullanır.",
        loses: "Win+Alt+G ile son 30 saniyeyi kaydetme.",
        risk: Risk::Careful,
        regs: &[
            cu(r"System\GameConfigStore", "GameDVR_Enabled", 0),
            cu(r"Software\Microsoft\Windows\CurrentVersion\GameDVR", "AppCaptureEnabled", 0),
        ],
        tasks: &[],
        kill: &[],
    },
    Tweak {
        title: "Brave kapanınca tamamen kapansın",
        what: "Pencereyi kapattığında Brave'in arka planda süreç bırakmasını engeller.",
        loses: "Brave uzantılarının tarayıcı kapalıyken çalışması.",
        risk: Risk::Safe,
        regs: &[lm(r"SOFTWARE\Policies\BraveSoftware\Brave", "BackgroundModeEnabled", 0)],
        tasks: &[],
        kill: &[],
    },
    Tweak {
        title: "Edge'in önceden yüklenmesini kapat",
        what: "Edge açık değilken oturum açılışında arka planda başlatılmasını ve arka planda kalmasını durdurur.",
        loses: "Edge ilk açılışta biraz daha geç açılır.",
        risk: Risk::Safe,
        regs: &[
            lm(r"SOFTWARE\Policies\Microsoft\Edge", "StartupBoostEnabled", 0),
            lm(r"SOFTWARE\Policies\Microsoft\Edge", "BackgroundModeEnabled", 0),
        ],
        tasks: &[],
        kill: &[],
    },
    Tweak {
        title: "Güncellemeleri başka PC'lere dağıtma",
        what: "Teslim En İyileştirme'nin indirdiği güncellemeleri internetteki diğer bilgisayarlara yüklemesini kapatır.",
        loses: "",
        risk: Risk::Safe,
        regs: &[lm(r"SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization", "DODownloadMode", 0)],
        tasks: &[],
        kill: &[],
    },
    Tweak {
        title: "Önerilen uygulamaları sessizce kurmasın",
        what: "Başlat menüsüne sorulmadan eklenen tanıtım uygulamalarını ve ipucu bildirimlerini durdurur.",
        loses: "",
        risk: Risk::Safe,
        regs: &[
            cu(r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager", "SilentInstalledAppsEnabled", 0),
            cu(r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager", "SubscribedContent-338389Enabled", 0),
        ],
        tasks: &[],
        kill: &[],
    },
];

pub fn root(hklm: bool) -> RegKey {
    RegKey::predef(if hklm { HKEY_LOCAL_MACHINE } else { HKEY_CURRENT_USER })
}

pub fn reg_id(r: &Reg) -> String {
    format!("{}\\{}\\{}", if r.hklm { "HKLM" } else { "HKCU" }, r.path, r.name)
}

pub fn read(r: &Reg) -> Option<u32> {
    root(r.hklm).open_subkey(r.path).ok()?.get_value::<u32, _>(r.name).ok()
}

pub fn read_text(r: &Reg) -> Option<String> {
    root(r.hklm).open_subkey(r.path).ok()?.get_value::<String, _>(r.name).ok()
}

fn reg_is_on(r: &Reg) -> bool {
    match r.text {
        Some(t) => read_text(r).is_some_and(|v| v.eq_ignore_ascii_case(t)),
        None => read(r) == Some(r.on),
    }
}

const NO_WINDOW: u32 = 0x0800_0000;

fn schtasks(args: &[&str]) -> Option<String> {
    let out = Command::new("schtasks").args(args).creation_flags(NO_WINDOW).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

fn task_enabled(path: &str) -> Option<bool> {
    let xml = schtasks(&["/Query", "/TN", path, "/XML"])?;
    let settings = xml.split("<Settings>").nth(1).unwrap_or("");
    Some(!settings.split("</Settings>").next().unwrap_or("").contains("<Enabled>false</Enabled>"))
}

pub fn is_on(t: &Tweak) -> bool {
    t.regs.iter().all(reg_is_on) && t.tasks.iter().all(|p| task_enabled(p) != Some(true))
}

pub fn states() -> Vec<bool> {
    TWEAKS.iter().map(is_on).collect()
}

pub fn set(t: &Tweak, on: bool, backup: &mut Backup) -> Result<(), String> {
    let mut errs = Vec::new();
    for r in t.regs {
        let id = reg_id(r);
        if let Some(text) = r.text {
            let res = if on {
                backup.strs.entry(id).or_insert_with(|| read_text(r));
                root(r.hklm).create_subkey(r.path).and_then(|(k, _)| k.set_value(r.name, &text.to_string()))
            } else {
                let old = backup.strs.remove(&id).flatten();
                restore_text(&id, old).map_err(std::io::Error::other)
            };
            if let Err(e) = res {
                errors_push(&mut errs, r.name, e);
            }
            continue;
        }
        if on {
            backup.regs.entry(id).or_insert_with(|| read(r));
            let res = root(r.hklm).create_subkey(r.path).and_then(|(k, _)| k.set_value(r.name, &r.on));
            if let Err(e) = res {
                errs.push(format!("{}: {e}", r.name));
            }
        } else {
            let k = root(r.hklm).open_subkey_with_flags(r.path, KEY_SET_VALUE);
            let res = match (backup.regs.remove(&id), k) {
                (Some(Some(old)), Ok(k)) => k.set_value(r.name, &old),
                (_, Ok(k)) => k.delete_value(r.name).or(Ok(())),
                (_, Err(_)) => Ok(()),
            };
            if let Err(e) = res {
                errs.push(format!("{}: {e}", r.name));
            }
        }
    }
    for &p in t.tasks {
        let Some(enabled) = task_enabled(p) else { continue };
        if on {
            backup.tasks.entry(p.to_string()).or_insert(enabled);
            if enabled && schtasks(&["/Change", "/TN", p, "/Disable"]).is_none() {
                errs.push(format!("görev {p}"));
            }
        } else {
            let was = backup.tasks.remove(p).unwrap_or(true);
            if was && !enabled && schtasks(&["/Change", "/TN", p, "/Enable"]).is_none() {
                errs.push(format!("görev {p}"));
            }
        }
    }
    if on {
        for exe in t.kill {
            let _ = Command::new("taskkill").args(["/IM", exe, "/F"]).creation_flags(NO_WINDOW).status();
        }
    }
    if errs.is_empty() { Ok(()) } else { Err(errs.join(", ")) }
}

fn errors_push(errs: &mut Vec<String>, name: &str, e: impl std::fmt::Display) {
    errs.push(format!("{name}: {e}"));
}

pub fn restore_text(id: &str, old: Option<String>) -> Result<(), String> {
    let (hive, rest) = id.split_once('\\').ok_or("bozuk kayıt")?;
    let (path, name) = rest.rsplit_once('\\').ok_or("bozuk kayıt")?;
    let base = root(hive == "HKLM");
    let Ok(k) = base.open_subkey_with_flags(path, KEY_READ | KEY_SET_VALUE) else {
        return Ok(());
    };
    match old {
        Some(v) => k.set_value(name, &v).map_err(|e| format!("{name}: {e}")),
        None => {
            let _ = k.delete_value(name);
            let empty = k.enum_values().next().is_none() && k.enum_keys().next().is_none();
            drop(k);
            if empty {
                let _ = base.delete_subkey(path);
            }
            Ok(())
        }
    }
}

pub fn restore_reg(id: &str, old: Option<u32>) -> Result<(), String> {
    let (hive, rest) = id.split_once('\\').ok_or("bozuk kayıt")?;
    let (path, name) = rest.rsplit_once('\\').ok_or("bozuk kayıt")?;
    let Ok(k) = root(hive == "HKLM").open_subkey_with_flags(path, KEY_SET_VALUE) else {
        return Ok(());
    };
    match old {
        Some(v) => k.set_value(name, &v),
        None => k.delete_value(name).or(Ok(())),
    }
    .map_err(|e| format!("{name}: {e}"))
}

pub fn restore_task(path: &str, was_enabled: bool) -> Result<(), String> {
    let flag = if was_enabled { "/Enable" } else { "/Disable" };
    schtasks(&["/Change", "/TN", path, flag]).map(|_| ()).ok_or_else(|| format!("görev {path}"))
}
