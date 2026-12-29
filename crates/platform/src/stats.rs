//! Processor, memory, disks, network traffic. Read only while something shows them.
use std::collections::HashMap;
use std::ffi::c_void;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::NetworkManagement::IpHelper::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::Ioctl::*;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32};
use windows::Win32::System::Memory::{
    GetProcessHeap, HeapAlloc, MapViewOfFile, OpenFileMappingW, UnmapViewOfFile, VirtualQuery,
    FILE_MAP_READ, HEAP_ZERO_MEMORY, MEMORY_BASIC_INFORMATION,
};
use windows::Win32::System::ProcessStatus::*;
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
use windows::Win32::System::SystemInformation::*;
use windows::Win32::System::Threading::*;
use windows::Win32::System::IO::DeviceIoControl;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Disk {
    pub letter: char,
    pub label: String,
    pub free: u64,
    pub total: u64,
    /// How much of the time the drive it is on was at work, 0–1.
    pub busy: f32,
}
#[derive(Clone, Debug, PartialEq, Default)]
pub struct GpuStats {
    pub available: bool,
    pub name: String,
    /// 0–1.
    pub load: f32,
    pub temp: Option<i32>,
    pub hotspot: Option<i32>,
    pub power_w: Option<i32>,
    pub clock_mhz: Option<i32>,
    pub fan_pct: Option<i32>,
    pub vram_used: u64,
    pub vram_total: u64,
}
#[derive(Clone, Debug, PartialEq, Default)]
pub struct CpuStats {
    pub name: String,
    /// Current effective operating frequency in MHz (live boost via PDH).
    pub freq_mhz: Option<u32>,
    /// Base clock frequency in MHz.
    pub base_mhz: Option<u32>,
    /// CPU temperature in °C (ACPI Thermal Zone or HWiNFO64 shared memory when available).
    pub temp: Option<i32>,
}
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Stats {
    /// 0–1.
    pub cpu: f32,
    pub cpu_info: CpuStats,
    pub mem_used: u64,
    pub mem_total: u64,
    pub disks: Vec<Disk>,
    /// Bytes per second.
    pub down: f64,
    pub up: f64,
    pub gpu: GpuStats,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Process {
    pub exe: String,
    pub cpu: f32,
    pub memory: u64,
}

#[derive(Default)]
pub struct Sampler {
    cpu: (u64, u64),
    net: Option<(u64, u64, Instant)>,
    /// Idle time and clock of each drive, by its number.
    drives: HashMap<u32, (i64, i64)>,
    /// `(creation_time, kernel + user)` per PID for `top()`.
    per_process: HashMap<u32, (u64, u64)>,
    process_total: u64,
    top_at: Option<Instant>,
    cpu_sampler: Option<CpuSampler>,
    gpu: Option<GpuSampler>,
}

type AdlAlloc = extern "system" fn(i32) -> *mut c_void;
type AdlCreate = unsafe extern "C" fn(AdlAlloc, i32, *mut *mut c_void) -> i32;
type AdlDestroy = unsafe extern "C" fn(*mut c_void) -> i32;
type AdlCount = unsafe extern "C" fn(*mut c_void, *mut i32) -> i32;
type AdlActive = unsafe extern "C" fn(*mut c_void, i32, *mut i32) -> i32;
type AdlPmLog = unsafe extern "C" fn(*mut c_void, i32, *mut AdlPmLogDataOutput) -> i32;

#[repr(C)]
#[derive(Clone, Copy)]
struct AdlSingleSensorData {
    supported: i32,
    value: i32,
}

#[repr(C)]
struct AdlPmLogDataOutput {
    size: i32,
    sensors: [AdlSingleSensorData; 256],
}

extern "system" fn adl_malloc(size: i32) -> *mut c_void {
    if size <= 0 {
        return std::ptr::null_mut();
    }
    unsafe {
        match GetProcessHeap() {
            Ok(h) => HeapAlloc(h, HEAP_ZERO_MEMORY, size as usize),
            Err(_) => std::ptr::null_mut(),
        }
    }
}

struct Adl {
    module: HMODULE,
    ctx: *mut c_void,
    adapter: i32,
    destroy: AdlDestroy,
    pm_log: AdlPmLog,
}

// Only ever accessed from the single stats worker thread.
unsafe impl Send for Adl {}

impl Adl {
    fn open() -> Option<Adl> {
        unsafe {
            let module = LoadLibraryExW(w!("atiadlxx.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
            let sym = |name| GetProcAddress(module, name);
            let (Some(create), Some(destroy), Some(count), Some(active), Some(pm_log)) = (
                sym(s!("ADL2_Main_Control_Create")),
                sym(s!("ADL2_Main_Control_Destroy")),
                sym(s!("ADL2_Adapter_NumberOfAdapters_Get")),
                sym(s!("ADL2_Adapter_Active_Get")),
                sym(s!("ADL2_New_QueryPMLogData_Get")),
            ) else {
                let _ = FreeLibrary(module);
                return None;
            };
            let create: AdlCreate = std::mem::transmute(create);
            let destroy: AdlDestroy = std::mem::transmute(destroy);
            let count: AdlCount = std::mem::transmute(count);
            let active: AdlActive = std::mem::transmute(active);
            let pm_log: AdlPmLog = std::mem::transmute(pm_log);
            let mut ctx = std::ptr::null_mut();
            if create(adl_malloc, 1, &mut ctx) != 0 || ctx.is_null() {
                let _ = FreeLibrary(module);
                return None;
            }
            let mut n = 0i32;
            let _ = count(ctx, &mut n);
            let mut adapter = 0i32;
            for i in 0..n {
                let mut status = 0i32;
                if active(ctx, i, &mut status) == 0 && status != 0 {
                    adapter = i;
                    break;
                }
            }
            Some(Adl { module, ctx, adapter, destroy, pm_log })
        }
    }

    fn read(&self, out: &mut GpuStats) -> bool {
        let mut data = AdlPmLogDataOutput {
            size: size_of::<AdlPmLogDataOutput>() as i32,
            sensors: [AdlSingleSensorData { supported: 0, value: 0 }; 256],
        };
        if unsafe { (self.pm_log)(self.ctx, self.adapter, &mut data) } != 0 {
            return false;
        }
        let sensor = |idx: usize| (data.sensors[idx].supported != 0).then_some(data.sensors[idx].value);
        if let Some(v) = sensor(19) {
            out.load = (v as f32 / 100.0).clamp(0.0, 1.0);
        }
        out.temp = sensor(8);
        out.hotspot = sensor(23);
        out.power_w = sensor(27);
        out.clock_mhz = sensor(1);
        out.fan_pct = sensor(15);
        true
    }
}

impl Drop for Adl {
    fn drop(&mut self) {
        unsafe {
            let _ = (self.destroy)(self.ctx);
            let _ = FreeLibrary(self.module);
        }
    }
}

type PdhOpenQueryW = unsafe extern "system" fn(PCWSTR, usize, *mut isize) -> u32;
type PdhAddEnglishCounterW = unsafe extern "system" fn(isize, PCWSTR, usize, *mut isize) -> u32;
type PdhCollectQueryData = unsafe extern "system" fn(isize) -> u32;
type PdhGetFormattedCounterValue = unsafe extern "system" fn(isize, u32, *mut u32, *mut PdhFmtCounterDouble) -> u32;
type PdhGetFormattedCounterArrayW = unsafe extern "system" fn(isize, u32, *mut u32, *mut u32, *mut PdhFmtCounterValueItemW) -> u32;
type PdhGetFormattedCounterArrayDoubleW = unsafe extern "system" fn(isize, u32, *mut u32, *mut u32, *mut PdhFmtCounterDoubleItemW) -> u32;
type PdhCloseQuery = unsafe extern "system" fn(isize) -> u32;

const PDH_FMT_DOUBLE: u32 = 0x0000_0200;
const PDH_FMT_LARGE: u32 = 0x0000_0400;
const PDH_MORE_DATA: u32 = 0x8000_07D2;

#[repr(C)]
struct PdhFmtCounterDouble {
    c_status: u32,
    _pad: u32,
    double_value: f64,
}

#[repr(C)]
struct PdhFmtCounterDoubleItemW {
    sz_name: *mut u16,
    fmt_value: PdhFmtCounterDouble,
}

#[repr(C)]
struct PdhFmtCounterValue {
    c_status: u32,
    _pad: u32,
    large_value: i64,
}

#[repr(C)]
struct PdhFmtCounterValueItemW {
    sz_name: *mut u16,
    fmt_value: PdhFmtCounterValue,
}

struct PdhVram {
    module: HMODULE,
    query: isize,
    counter: isize,
    collect: PdhCollectQueryData,
    get_array: PdhGetFormattedCounterArrayW,
    close: PdhCloseQuery,
}

// Only ever accessed from the single stats worker thread.
unsafe impl Send for PdhVram {}

impl PdhVram {
    fn open() -> Option<PdhVram> {
        unsafe {
            let module = LoadLibraryExW(w!("pdh.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
            let sym = |name| GetProcAddress(module, name);
            let (Some(open), Some(add), Some(collect), Some(get_array), Some(close)) = (
                sym(s!("PdhOpenQueryW")),
                sym(s!("PdhAddEnglishCounterW")),
                sym(s!("PdhCollectQueryData")),
                sym(s!("PdhGetFormattedCounterArrayW")),
                sym(s!("PdhCloseQuery")),
            ) else {
                let _ = FreeLibrary(module);
                return None;
            };
            let open: PdhOpenQueryW = std::mem::transmute(open);
            let add: PdhAddEnglishCounterW = std::mem::transmute(add);
            let collect: PdhCollectQueryData = std::mem::transmute(collect);
            let get_array: PdhGetFormattedCounterArrayW = std::mem::transmute(get_array);
            let close: PdhCloseQuery = std::mem::transmute(close);
            let mut query = 0isize;
            if open(PCWSTR::null(), 0, &mut query) != 0 || query == 0 {
                let _ = FreeLibrary(module);
                return None;
            }
            let mut counter = 0isize;
            if add(query, w!(r"\GPU Adapter Memory(*)\Dedicated Usage"), 0, &mut counter) != 0 || counter == 0 {
                let _ = close(query);
                let _ = FreeLibrary(module);
                return None;
            }
            let _ = collect(query);
            Some(PdhVram { module, query, counter, collect, get_array, close })
        }
    }

    fn read(&self) -> Option<u64> {
        unsafe {
            if (self.collect)(self.query) != 0 {
                return None;
            }
            let mut buf_size = 0u32;
            let mut count = 0u32;
            let r = (self.get_array)(self.counter, PDH_FMT_LARGE, &mut buf_size, &mut count, std::ptr::null_mut());
            if (r != PDH_MORE_DATA && r != 0) || buf_size == 0 {
                return None;
            }
            let mut buf = vec![0u64; (buf_size as usize).div_ceil(8)];
            let ptr = buf.as_mut_ptr() as *mut PdhFmtCounterValueItemW;
            if (self.get_array)(self.counter, PDH_FMT_LARGE, &mut buf_size, &mut count, ptr) != 0 {
                return None;
            }
            let mut best = 0u64;
            for i in 0..count as usize {
                let item = &*ptr.add(i);
                if (item.fmt_value.c_status == 0 || item.fmt_value.c_status == 1) && item.fmt_value.large_value > 0 {
                    best = best.max(item.fmt_value.large_value as u64);
                }
            }
            (best > 0).then_some(best)
        }
    }
}

impl Drop for PdhVram {
    fn drop(&mut self) {
        unsafe {
            let _ = (self.close)(self.query);
            let _ = FreeLibrary(self.module);
        }
    }
}

fn clean_cpu_name(raw: &str) -> String {
    let mut s = raw.trim();
    if let Some(stripped) = s.strip_suffix(" Processor") {
        s = stripped.trim_end();
    }
    if let Some((head, tail)) = s.rsplit_once(' ') {
        if let Some(num) = tail.strip_suffix("-Core") {
            if !num.is_empty() && num.bytes().all(|b| b.is_ascii_digit()) {
                s = head.trim_end();
            }
        }
    }
    s.to_string()
}

fn read_cpu_name() -> String {
    crate::util::reg_text(HKEY_LOCAL_MACHINE, r"HARDWARE\DESCRIPTION\System\CentralProcessor\0", "ProcessorNameString")
        .map(|s| clean_cpu_name(&s))
        .unwrap_or_default()
}

struct PdhCpu {
    module: HMODULE,
    query: isize,
    freq: isize,
    perf: isize,
    thermal: isize,
    collect: PdhCollectQueryData,
    get_value: PdhGetFormattedCounterValue,
    get_array: PdhGetFormattedCounterArrayDoubleW,
    close: PdhCloseQuery,
}

// Only ever accessed from the single stats worker thread.
unsafe impl Send for PdhCpu {}

impl PdhCpu {
    fn open() -> Option<PdhCpu> {
        unsafe {
            let module = LoadLibraryExW(w!("pdh.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
            let sym = |name| GetProcAddress(module, name);
            let (Some(open), Some(add), Some(collect), Some(get_value), Some(get_array), Some(close)) = (
                sym(s!("PdhOpenQueryW")),
                sym(s!("PdhAddEnglishCounterW")),
                sym(s!("PdhCollectQueryData")),
                sym(s!("PdhGetFormattedCounterValue")),
                sym(s!("PdhGetFormattedCounterArrayW")),
                sym(s!("PdhCloseQuery")),
            ) else {
                let _ = FreeLibrary(module);
                return None;
            };
            let open: PdhOpenQueryW = std::mem::transmute(open);
            let add: PdhAddEnglishCounterW = std::mem::transmute(add);
            let collect: PdhCollectQueryData = std::mem::transmute(collect);
            let get_value: PdhGetFormattedCounterValue = std::mem::transmute(get_value);
            let get_array: PdhGetFormattedCounterArrayDoubleW = std::mem::transmute(get_array);
            let close: PdhCloseQuery = std::mem::transmute(close);
            let mut query = 0isize;
            if open(PCWSTR::null(), 0, &mut query) != 0 || query == 0 {
                let _ = FreeLibrary(module);
                return None;
            }
            let mut freq = 0isize;
            let mut perf = 0isize;
            let mut thermal = 0isize;
            let _ = add(query, w!(r"\Processor Information(_Total)\Processor Frequency"), 0, &mut freq);
            let _ = add(query, w!(r"\Processor Information(_Total)\% Processor Performance"), 0, &mut perf);
            if add(query, w!(r"\Thermal Zone Information(*)\Temperature"), 0, &mut thermal) != 0 {
                thermal = 0;
            }
            let _ = collect(query);
            Some(PdhCpu { module, query, freq, perf, thermal, collect, get_value, get_array, close })
        }
    }

    fn read_double(&self, counter: isize) -> Option<f64> {
        if counter == 0 {
            return None;
        }
        let mut ctype = 0u32;
        let mut val = PdhFmtCounterDouble { c_status: 0, _pad: 0, double_value: 0.0 };
        if unsafe { (self.get_value)(counter, PDH_FMT_DOUBLE, &mut ctype, &mut val) } != 0 {
            return None;
        }
        if (val.c_status == 0 || val.c_status == 1) && val.double_value.is_finite() {
            Some(val.double_value)
        } else {
            None
        }
    }

    fn read_thermal(&self) -> Option<i32> {
        if self.thermal == 0 {
            return None;
        }
        unsafe {
            let mut buf_size = 0u32;
            let mut count = 0u32;
            let r = (self.get_array)(self.thermal, PDH_FMT_DOUBLE, &mut buf_size, &mut count, std::ptr::null_mut());
            if (r != PDH_MORE_DATA && r != 0) || buf_size == 0 {
                return None;
            }
            let mut buf = vec![0u64; (buf_size as usize).div_ceil(8)];
            let ptr = buf.as_mut_ptr() as *mut PdhFmtCounterDoubleItemW;
            if (self.get_array)(self.thermal, PDH_FMT_DOUBLE, &mut buf_size, &mut count, ptr) != 0 {
                return None;
            }
            let mut best: Option<i32> = None;
            for i in 0..count as usize {
                let item = &*ptr.add(i);
                let k = item.fmt_value.double_value;
                if (item.fmt_value.c_status == 0 || item.fmt_value.c_status == 1) && k > 273.15 && k < 423.15 {
                    let c = (k - 273.15).round() as i32;
                    best = Some(best.map_or(c, |b| b.max(c)));
                }
            }
            best
        }
    }

    fn read(&self) -> (Option<u32>, Option<u32>, Option<i32>) {
        if unsafe { (self.collect)(self.query) } != 0 {
            return (None, None, None);
        }
        let base = self.read_double(self.freq).filter(|&v| v > 0.0);
        let perf = self.read_double(self.perf).filter(|&v| v > 0.0);
        let base_mhz = base.map(|v| v.round() as u32);
        let freq_mhz = match (base, perf) {
            (Some(b), Some(p)) => Some((b * p / 100.0).round() as u32),
            _ => base_mhz,
        };
        (freq_mhz, base_mhz, self.read_thermal())
    }
}

impl Drop for PdhCpu {
    fn drop(&mut self) {
        unsafe {
            let _ = (self.close)(self.query);
            let _ = FreeLibrary(self.module);
        }
    }
}

/// Optional read-only HWiNFO64 shared memory CPU temperature (zero drivers, zero admin).
fn read_hwinfo_cpu_temp() -> Option<i32> {
    unsafe {
        let h = OpenFileMappingW(FILE_MAP_READ.0, false, w!("Global\\HWiNFO_SENS_SM2")).ok()?;
        let view = MapViewOfFile(h, FILE_MAP_READ, 0, 0, 0);
        if view.Value.is_null() {
            let _ = CloseHandle(h);
            return None;
        }
        let mut mbi = MEMORY_BASIC_INFORMATION::default();
        let ok = VirtualQuery(Some(view.Value), &mut mbi, size_of::<MEMORY_BASIC_INFORMATION>()) != 0;
        let temp = if ok && mbi.RegionSize >= 44 {
            let bytes = std::slice::from_raw_parts(view.Value as *const u8, mbi.RegionSize);
            parse_hwinfo_cpu_temp(bytes)
        } else {
            None
        };
        let _ = UnmapViewOfFile(view);
        let _ = CloseHandle(h);
        temp
    }
}

fn cstr_lower(slice: &[u8]) -> String {
    let end = slice.iter().position(|&b| b == 0).unwrap_or(slice.len());
    String::from_utf8_lossy(&slice[..end]).to_ascii_lowercase()
}

fn parse_hwinfo_cpu_temp(bytes: &[u8]) -> Option<i32> {
    if bytes.len() < 44 {
        return None;
    }
    let u32_at = |off: usize| -> Option<u32> { Some(u32::from_le_bytes(bytes.get(off..off + 4)?.try_into().ok()?)) };
    if u32_at(0)? != 0x5369_5748 {
        return None;
    }
    let reading_off = u32_at(32)? as usize;
    let reading_sz = u32_at(36)? as usize;
    let reading_cnt = u32_at(40)? as usize;
    if reading_sz < 292 || reading_cnt > 4096 {
        return None;
    }
    let total = reading_sz.checked_mul(reading_cnt)?;
    if reading_off.checked_add(total)? > bytes.len() {
        return None;
    }
    let mut preferred: Option<i32> = None;
    let mut fallback: Option<i32> = None;
    for i in 0..reading_cnt {
        let base = reading_off + i * reading_sz;
        let kind = u32_at(base)?;
        if kind != 1 {
            continue;
        }
        let val = f64::from_le_bytes(bytes.get(base + 284..base + 292)?.try_into().ok()?);
        if !(10.0..=120.0).contains(&val) {
            continue;
        }
        let label = cstr_lower(&bytes[base + 12..base + 140]);
        let user_label = cstr_lower(&bytes[base + 140..base + 268]);
        let matches = |needle: &str| label.contains(needle) || user_label.contains(needle);
        if matches("tctl") || matches("tdie") || matches("cpu package") || matches("core max") {
            preferred = Some(val.round() as i32);
            break;
        }
        if matches("cpu") && !matches("gpu") && fallback.is_none() {
            fallback = Some(val.round() as i32);
        }
    }
    preferred.or(fallback)
}

fn parse_temp_str(raw: &str) -> Option<f32> {
    let cleaned = raw.trim().replace(',', ".");
    let num: String = cleaned.chars().take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '-').collect();
    let val = num.parse::<f32>().ok()?;
    (10.0..=120.0).contains(&val).then_some(val)
}

/// Optional unlimited HWiNFO64 Gadget registry output (`HKCU\Software\HWiNFO64\VSB`).
fn read_hwinfo_gadget_cpu_temp() -> Option<i32> {
    const KEY: &str = r"Software\HWiNFO64\VSB";
    let mut missing = 0;
    let mut cpu_fallback: Option<i32> = None;
    let mut any_temp: Option<i32> = None;
    for i in 0..64 {
        let Some(label) = crate::util::reg_text(HKEY_CURRENT_USER, KEY, &format!("Label{i}")) else {
            missing += 1;
            if missing >= 4 {
                break;
            }
            continue;
        };
        missing = 0;
        let unit = crate::util::reg_text(HKEY_CURRENT_USER, KEY, &format!("Unit{i}")).unwrap_or_default();
        if !unit.is_empty() && ((!unit.contains('C') && !unit.contains('c') && !unit.contains('°')) || unit.contains('%') || unit.contains('M') || unit.contains('W') || unit.contains('V')) {
            continue;
        }
        let raw = crate::util::reg_text(HKEY_CURRENT_USER, KEY, &format!("ValueRaw{i}"))
            .or_else(|| crate::util::reg_text(HKEY_CURRENT_USER, KEY, &format!("Value{i}")));
        let Some(val) = raw.as_deref().and_then(parse_temp_str) else { continue };
        let rounded = val.round() as i32;
        let sensor = crate::util::reg_text(HKEY_CURRENT_USER, KEY, &format!("Sensor{i}")).unwrap_or_default();
        let hay = format!("{} {}", label.to_ascii_lowercase(), sensor.to_ascii_lowercase());
        if hay.contains("tctl") || hay.contains("tdie") || hay.contains("cpu package") || hay.contains("core max") {
            return Some(rounded);
        }
        if hay.contains("cpu") && !hay.contains("gpu") && cpu_fallback.is_none() {
            cpu_fallback = Some(rounded);
        }
        if any_temp.is_none() {
            any_temp = Some(rounded);
        }
    }
    cpu_fallback.or(any_temp)
}

struct CpuSampler {
    name: String,
    pdh: Option<PdhCpu>,
}

impl CpuSampler {
    fn new() -> CpuSampler {
        CpuSampler { name: read_cpu_name(), pdh: PdhCpu::open() }
    }

    fn sample(&self) -> CpuStats {
        let (freq_mhz, base_mhz, pdh_temp) = self.pdh.as_ref().map_or((None, None, None), |p| p.read());
        let temp = pdh_temp.or_else(read_hwinfo_cpu_temp).or_else(read_hwinfo_gadget_cpu_temp);
        CpuStats { name: self.name.clone(), freq_mhz, base_mhz, temp }
    }
}

struct GpuSampler {
    name: String,
    vram_total: u64,
    adapter: Option<IDXGIAdapter3>,
    adl: Option<Adl>,
    pdh: Option<PdhVram>,
}

impl GpuSampler {
    fn new() -> GpuSampler {
        let mut name = String::new();
        let mut vram_total = 0u64;
        let mut chosen: Option<IDXGIAdapter3> = None;
        unsafe {
            if let Ok(factory) = CreateDXGIFactory1::<IDXGIFactory4>() {
                for i in 0.. {
                    let Ok(a) = factory.EnumAdapters1(i) else { break };
                    let Ok(desc) = a.GetDesc1() else { continue };
                    if (desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32) != 0 {
                        continue;
                    }
                    let mem = desc.DedicatedVideoMemory as u64;
                    if chosen.is_none() || mem > vram_total {
                        if let Ok(a3) = a.cast::<IDXGIAdapter3>() {
                            name = crate::util::text(&desc.Description);
                            vram_total = mem;
                            chosen = Some(a3);
                        }
                    }
                }
            }
        }
        GpuSampler { name, vram_total, adapter: chosen, adl: Adl::open(), pdh: PdhVram::open() }
    }

    fn sample(&self) -> GpuStats {
        let mut out = GpuStats { name: self.name.clone(), vram_total: self.vram_total, ..Default::default() };
        if let Some(used) = self.pdh.as_ref().and_then(|p| p.read()) {
            out.vram_used = used;
        }
        if out.vram_used == 0 {
            if let Some(a) = &self.adapter {
                let mut info = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
                if unsafe { a.QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &mut info) }.is_ok() {
                    out.vram_used = info.CurrentUsage;
                }
            }
        }
        let adl_ok = self.adl.as_ref().is_some_and(|adl| adl.read(&mut out));
        out.available = !out.name.is_empty() || adl_ok;
        out
    }
}

fn ft(t: FILETIME) -> u64 {
    (t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64
}
fn cpu_times() -> (u64, u64) {
    let (mut i, mut k, mut u) = Default::default();
    unsafe {
        let _ = GetSystemTimes(Some(&mut i), Some(&mut k), Some(&mut u));
    }
    // Kernel time includes idle time.
    (ft(i), ft(k) + ft(u))
}

impl Sampler {
    pub fn sample(&mut self, disks: bool, disk_activity: bool, gpu: bool) -> Stats {
        let (idle, total) = cpu_times();
        let (di, dt) = (idle.saturating_sub(self.cpu.0), total.saturating_sub(self.cpu.1));
        let first = self.cpu.1 == 0;
        self.cpu = (idle, total);
        let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
        unsafe {
            let _ = GlobalMemoryStatusEx(&mut m);
        }
        let (rx, tx) = traffic();
        let now = Instant::now();
        let (mut down, mut up) = (0.0, 0.0);
        if let Some((r0, t0, at)) = self.net {
            let s = (now - at).as_secs_f64().max(0.001);
            (down, up) = (rx.saturating_sub(r0) as f64 / s, tx.saturating_sub(t0) as f64 / s);
        }
        self.net = Some((rx, tx, now));
        let mut list = if disks { self::disks() } else { vec![] };
        if disk_activity && !list.is_empty() {
            self.activity(&mut list);
        } else {
            self.drives.clear();
        }
        let cpu_info = self.cpu_sampler.get_or_insert_with(CpuSampler::new).sample();
        let gpu_stats = if gpu { self.gpu.get_or_insert_with(GpuSampler::new).sample() } else { GpuStats::default() };
        Stats { cpu: if first || dt == 0 { 0.0 } else { 1.0 - di as f32 / dt as f32 }, cpu_info, mem_used: m.ullTotalPhys - m.ullAvailPhys, mem_total: m.ullTotalPhys, disks: list, down, up, gpu: gpu_stats }
    }

    /// Partitions of one drive share its activity, as in Task Manager.
    fn activity(&mut self, disks: &mut [Disk]) {
        let mut seen = std::collections::HashMap::new();
        for d in disks {
            let Some(n) = drive(d.letter) else { continue };
            let Some(now) = seen.get(&n).copied().or_else(|| drive_times(n)) else { continue };
            seen.insert(n, now);
            d.busy = self.drives.get(&n).map_or(0.0, |was| busy(*was, now));
        }
        self.drives = seen;
    }

    /// Drop cached per-process timings so reopening the widget starts fresh.
    pub fn clear_top(&mut self) {
        self.per_process.clear();
        self.process_total = 0;
        self.top_at = None;
    }

    /// The hungriest programs, processes of one program added together.
    pub fn top(&mut self, n: usize, by_memory: bool) -> Vec<Process> {
        let now = Instant::now();
        // When the widget was closed (e.g. with no stats island on the bar), old deltas are stale.
        if self.top_at.is_some_and(|t| now.saturating_duration_since(t) > Duration::from_secs(5)) {
            self.clear_top();
        }
        let mut by_exe: HashMap<String, (f32, u64)> = HashMap::new();
        let mut seen = HashMap::with_capacity(self.per_process.len());
        let (_, total) = cpu_times();
        let dt = total.saturating_sub(self.process_total).max(1);
        let mut buf = [0u16; 1024];
        unsafe {
            let Ok(s) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return vec![] };
            let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
            let mut more = Process32FirstW(s, &mut e).is_ok();
            while more {
                let pid = e.th32ProcessID;
                if let Some(p) = (pid > 4).then(|| OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()).flatten() {
                    let mut c = PROCESS_MEMORY_COUNTERS_EX::default();
                    let _ = GetProcessMemoryInfo(p, &mut c as *mut _ as _, size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32);
                    let (mut a, mut b, mut k, mut u) = Default::default();
                    let _ = GetProcessTimes(p, &mut a, &mut b, &mut k, &mut u);
                    let mut len = buf.len() as u32;
                    let exe = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len).map(|_| String::from_utf16_lossy(&buf[..len as usize])).unwrap_or_default();
                    let _ = CloseHandle(p);
                    let (created, used) = (ft(a), ft(k) + ft(u));
                    let cpu = process_cpu(self.per_process.get(&pid).copied(), created, used, dt);
                    seen.insert(pid, (created, used));
                    if !exe.is_empty() {
                        let entry = by_exe.entry(exe).or_insert((0.0, 0));
                        entry.0 += cpu;
                        entry.1 += c.PrivateUsage as u64;
                    }
                }
                more = Process32NextW(s, &mut e).is_ok();
            }
            let _ = CloseHandle(s);
        }
        self.per_process = seen;
        self.process_total = total;
        self.top_at = Some(now);
        let mut out: Vec<Process> = by_exe.into_iter().map(|(exe, (cpu, memory))| Process { exe, cpu, memory }).collect();
        if by_memory {
            out.sort_by_key(|p| std::cmp::Reverse(p.memory));
        } else {
            out.sort_by(|a, b| b.cpu.total_cmp(&a.cpu).then(b.memory.cmp(&a.memory)));
        }
        out.truncate(n);
        out
    }
}

fn process_cpu(old: Option<(u64, u64)>, created: u64, used: u64, dt: u64) -> f32 {
    match old {
        // Ignore a reused PID so a new process does not inherit an old one's CPU delta.
        Some((old_created, old_used)) if old_created == created && dt > 0 => used.saturating_sub(old_used) as f32 / dt as f32,
        _ => 0.0,
    }
}

fn traffic() -> (u64, u64) {
    unsafe {
        // Only the interface that leads to the internet; virtual ones would count twice.
        let mut i = 0u32;
        if GetBestInterface(u32::from_le_bytes([1, 1, 1, 1]), &mut i) != 0 {
            return (0, 0);
        }
        let mut row = MIB_IF_ROW2 { InterfaceIndex: i, ..Default::default() };
        if GetIfEntry2(&mut row).is_err() {
            return (0, 0);
        }
        (row.InOctets, row.OutOctets)
    }
}

/// The part of the time between two readings of (idle time, clock) that was not idle.
fn busy(was: (i64, i64), now: (i64, i64)) -> f32 {
    let (idle, time) = (now.0 - was.0, now.1 - was.1);
    if time <= 0 {
        return 0.0;
    }
    (1.0 - idle as f64 / time as f64).clamp(0.0, 1.0) as f32
}
/// Ask a drive something that needs no rights and does not wake it up.
fn ask<T: Default>(path: &str, code: u32) -> Option<T> {
    unsafe {
        let h = CreateFileW(&HSTRING::from(path), 0, FILE_SHARE_READ | FILE_SHARE_WRITE, None, OPEN_EXISTING, Default::default(), None).ok()?;
        let (mut out, mut n) = (T::default(), 0u32);
        let done = DeviceIoControl(h, code, None, 0, Some(&mut out as *mut T as _), size_of::<T>() as u32, Some(&mut n), None);
        let _ = CloseHandle(h);
        done.ok().map(|_| out)
    }
}
/// The number of the drive a letter is on. A volume over several drives has none.
fn drive(letter: char) -> Option<u32> {
    ask::<STORAGE_DEVICE_NUMBER>(&format!(r"\\.\{letter}:"), IOCTL_STORAGE_GET_DEVICE_NUMBER).map(|d| d.DeviceNumber)
}
fn drive_times(n: u32) -> Option<(i64, i64)> {
    ask::<DISK_PERFORMANCE>(&format!(r"\\.\PhysicalDrive{n}"), IOCTL_DISK_PERFORMANCE).map(|p| (p.IdleTime, p.QueryTime))
}

/// The letters of the disks that are built in, or behave like it.
pub(crate) fn fixed() -> Vec<char> {
    const FIXED: u32 = 3;
    let mask = unsafe { GetLogicalDrives() };
    let letters = (0..26u32).filter(|i| mask & (1 << i) != 0).map(|i| (b'A' + i as u8) as char);
    letters.filter(|l| unsafe { GetDriveTypeW(&HSTRING::from(format!("{l}:\\"))) == FIXED }).collect()
}
pub fn disks() -> Vec<Disk> {
    fixed()
        .into_iter()
        .filter_map(|letter| unsafe {
            let root = HSTRING::from(format!("{letter}:\\"));
            let (mut free, mut total) = (0u64, 0u64);
            GetDiskFreeSpaceExW(&root, Some(&mut free), Some(&mut total), None).ok()?;
            let mut b = [0u16; 64];
            let _ = GetVolumeInformationW(&root, Some(&mut b), None, None, None, None);
            (total > 0).then(|| Disk { letter, label: crate::util::text(&b), free, total, busy: 0.0 })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn activity_is_the_time_not_idle() {
        assert_eq!(busy((0, 0), (75, 100)), 0.25);
        assert_eq!(busy((50, 100), (50, 200)), 1.0);
        // The two clocks are not read at the very same moment.
        assert_eq!(busy((0, 0), (101, 100)), 0.0);
        assert_eq!(busy((10, 100), (10, 100)), 0.0);
        // After a drive was taken out and another has its number.
        assert_eq!(busy((500, 900), (1, 2)), 0.0);
    }
    #[test]
    fn process_cpu_ignores_reused_pids_and_clears_state() {
        assert_eq!(process_cpu(None, 10, 50, 100), 0.0);
        assert_eq!(process_cpu(Some((10, 20)), 10, 45, 100), 0.25);
        assert_eq!(process_cpu(Some((10, 20)), 99, 45, 100), 0.0);
        let mut s = Sampler { process_total: 123, top_at: Some(Instant::now()), ..Default::default() };
        s.per_process.insert(42, (10, 20));
        s.clear_top();
        assert!(s.per_process.is_empty());
        assert_eq!(s.process_total, 0);
        assert!(s.top_at.is_none());
    }
    #[test]
    fn parse_temp_str_handles_dots_commas_and_units() {
        assert_eq!(parse_temp_str("54.3"), Some(54.3));
        assert_eq!(parse_temp_str("54,8 °C"), Some(54.8));
        assert_eq!(parse_temp_str("1200 MHz"), None);
        assert_eq!(parse_temp_str("5.0"), None);
    }
    #[test]
    fn cpu_name_trims_core_count_and_processor_suffix() {
        assert_eq!(clean_cpu_name("AMD Ryzen 9 7900 12-Core Processor             "), "AMD Ryzen 9 7900");
        assert_eq!(clean_cpu_name("Intel(R) Core(TM) i7-13700K"), "Intel(R) Core(TM) i7-13700K");
    }
    #[test]
    fn sample_skips_disks_and_gpu_when_unused() {
        let mut s = Sampler::default();
        s.drives.insert(0, (10, 20));
        let out = s.sample(false, false, false);
        assert!(out.disks.is_empty());
        assert!(s.drives.is_empty());
        assert_eq!(out.gpu, GpuStats::default());
        assert!(s.gpu.is_none());
    }
}
