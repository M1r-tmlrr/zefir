
use winreg::RegKey;
use winreg::enums::*;

const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved";

#[derive(Clone)]
pub struct Item {
    pub id: String,
    pub name: String,
    pub command: String,
    pub exe: String,
    pub enabled: bool,
    approved_hklm: bool,
    approved_key: &'static str,
    value: String,
}

struct Source {
    tag: &'static str,
    hklm: bool,
    run: Option<&'static str>,
    approved_key: &'static str,
}

const SOURCES: &[Source] = &[
    Source { tag: "cu", hklm: false, run: Some(r"Software\Microsoft\Windows\CurrentVersion\Run"), approved_key: "Run" },
    Source { tag: "lm", hklm: true, run: Some(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run"), approved_key: "Run" },
    Source { tag: "lm32", hklm: true, run: Some(r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Run"), approved_key: "Run32" },
    Source { tag: "dir", hklm: false, run: None, approved_key: "StartupFolder" },
    Source { tag: "dirall", hklm: true, run: None, approved_key: "StartupFolder" },
];

fn root(hklm: bool) -> RegKey {
    RegKey::predef(if hklm { HKEY_LOCAL_MACHINE } else { HKEY_CURRENT_USER })
}

fn approved(hklm: bool, key: &str, value: &str) -> bool {
    root(hklm)
        .open_subkey(format!(r"{APPROVED}\{key}"))
        .and_then(|k| k.get_raw_value(value))
        .map(|v| v.bytes.first().is_none_or(|b| b & 1 == 0))
        .unwrap_or(true)
}

fn exe_of(command: &str) -> String {
    let c = command.trim();
    let path = if let Some(rest) = c.strip_prefix('"') {
        rest.split('"').next().unwrap_or("")
    } else {
        match c.to_lowercase().find(".exe") {
            Some(i) => &c[..i + 4],
            None => c.split(' ').next().unwrap_or(""),
        }
    };
    let file = path.rsplit(['\\', '/']).next().unwrap_or(path);
    file.trim_end_matches(".exe").trim_end_matches(".EXE").to_lowercase()
}

fn folder(common: bool) -> Option<std::path::PathBuf> {
    let base = if common { std::env::var_os("ProgramData")? } else { std::env::var_os("APPDATA")? };
    let mut p = std::path::PathBuf::from(base);
    p.push(r"Microsoft\Windows\Start Menu\Programs\Startup");
    Some(p)
}

pub fn list() -> Vec<Item> {
    let mut out = Vec::new();
    for s in SOURCES {
        let entries: Vec<(String, String)> = match s.run {
            Some(path) => root(s.hklm)
                .open_subkey(path)
                .map(|k| {
                    k.enum_values()
                        .flatten()
                        .map(|(n, v)| (n, v.to_string().trim_matches('"').to_string()))
                        .filter(|(n, _)| !n.is_empty())
                        .collect()
                })
                .unwrap_or_default(),
            None => folder(s.tag == "dirall")
                .and_then(|d| std::fs::read_dir(d).ok())
                .map(|rd| {
                    rd.flatten()
                        .map(|e| e.file_name().to_string_lossy().into_owned())
                        .filter(|n| !n.eq_ignore_ascii_case("desktop.ini"))
                        .map(|n| (n.clone(), n))
                        .collect()
                })
                .unwrap_or_default(),
        };
        for (value, command) in entries {
            let name = if s.run.is_none() {
                value.trim_end_matches(".lnk").to_string()
            } else {
                value.clone()
            };
            let exe = if s.run.is_none() { name.to_lowercase() } else { exe_of(&command) };
            out.push(Item {
                id: format!("{}|{}", s.tag, value),
                enabled: approved(s.hklm, s.approved_key, &value),
                name,
                command,
                exe,
                approved_hklm: s.hklm,
                approved_key: s.approved_key,
                value,
            });
        }
    }
    out.sort_by_key(|i| i.name.to_lowercase());
    out
}

pub fn set(item: &Item, enabled: bool) -> Result<(), String> {
    let (k, _) = root(item.approved_hklm)
        .create_subkey(format!(r"{APPROVED}\{}", item.approved_key))
        .map_err(|e| e.to_string())?;
    let mut bytes = vec![0u8; 12];
    bytes[0] = if enabled { 2 } else { 3 };
    if !enabled {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
        let ft = (now.as_nanos() / 100) as u64 + 116_444_736_000_000_000;
        bytes[4..12].copy_from_slice(&ft.to_le_bytes());
    }
    k.set_raw_value(&item.value, &winreg::RegValue { bytes: bytes.into(), vtype: REG_BINARY })
        .map_err(|e| e.to_string())
}
