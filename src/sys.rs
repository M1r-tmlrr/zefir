
use std::collections::HashMap;
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};

pub const MB: u64 = 1024 * 1024;

#[derive(Clone, Default)]
pub struct Memory {
    pub total: u64,
    pub avail: u64,
}

impl Memory {
    pub fn used(&self) -> u64 {
        self.total.saturating_sub(self.avail)
    }
}

pub fn memory() -> Memory {
    let mut m = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    unsafe {
        if GlobalMemoryStatusEx(&mut m).is_err() {
            return Memory::default();
        }
    }
    Memory { total: m.ullTotalPhys, avail: m.ullAvailPhys }
}

#[derive(Clone)]
pub struct Proc {
    pub pid: u32,
    pub parent: u32,
    pub name: String,
    pub ws: u64,
}

pub fn processes() -> Vec<Proc> {
    let mut out = Vec::new();
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return out;
        };
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut ok = Process32FirstW(snap, &mut e).is_ok();
        while ok {
            let pid = e.th32ProcessID;
            let parent = e.th32ParentProcessID;
            let len = e.szExeFile.iter().position(|&c| c == 0).unwrap_or(e.szExeFile.len());
            let name = String::from_utf16_lossy(&e.szExeFile[..len]);
            let ws = working_set(pid);
            if pid != 0 {
                out.push(Proc { pid, parent, name, ws });
            }
            ok = Process32NextW(snap, &mut e).is_ok();
        }
        let _ = CloseHandle(snap);
    }
    out
}

fn working_set(pid: u32) -> u64 {
    unsafe {
        let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return 0;
        };
        let mut c = PROCESS_MEMORY_COUNTERS { cb: size_of::<PROCESS_MEMORY_COUNTERS>() as u32, ..Default::default() };
        let ok = K32GetProcessMemoryInfo(h, &mut c, c.cb).as_bool();
        let _ = CloseHandle(h);
        if ok { c.WorkingSetSize as u64 } else { 0 }
    }
}

#[derive(Clone)]
pub struct Group {
    pub name: String,
    pub count: usize,
    pub ws: u64,
}

pub fn group(procs: &[Proc]) -> Vec<Group> {
    let mut map: HashMap<String, Group> = HashMap::new();
    for p in procs {
        let key = p.name.trim_end_matches(".exe").to_string();
        let g = map.entry(key.to_lowercase()).or_insert(Group { name: key, count: 0, ws: 0 });
        g.count += 1;
        g.ws += p.ws;
    }
    let mut v: Vec<Group> = map.into_values().collect();
    v.sort_by(|a, b| b.ws.cmp(&a.ws));
    v
}

#[derive(Clone, Default)]
pub struct Snapshot {
    pub mem: Memory,
    pub groups: Vec<Group>,
    pub pid_ws: HashMap<u32, u64>,
    pub services: HashMap<String, crate::services::State>,
    pub others: Vec<crate::services::Other>,
    pub webview_users: Vec<String>,
}

pub fn sample() -> Snapshot {
    let procs = processes();
    let pid_ws = procs.iter().map(|p| (p.pid, p.ws)).collect();
    let pid_name: HashMap<u32, String> = procs.iter().map(|p| (p.pid, p.name.clone())).collect();
    let (services, others) = crate::services::query_all(&pid_name);
    let is_wv = |n: &str| n.eq_ignore_ascii_case("msedgewebview2.exe");
    let mut webview_users: Vec<String> = procs
        .iter()
        .filter(|p| is_wv(&p.name))
        .filter_map(|p| pid_name.get(&p.parent))
        .filter(|n| !is_wv(n))
        .map(|n| n.trim_end_matches(".exe").to_string())
        .collect();
    webview_users.sort();
    webview_users.dedup();
    Snapshot { mem: memory(), groups: group(&procs), pid_ws, services, others, webview_users }
}
