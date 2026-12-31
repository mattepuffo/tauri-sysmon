use all_smi::AllSmi;
use serde::Serialize;
use std::collections::HashMap;
use std::net::IpAddr;
use std::path::PathBuf;
use std::sync::Mutex;
use sysinfo::{Disks, Networks, System};

pub struct AppState {
    pub sys: Mutex<System>,
    pub networks: Mutex<Networks>,
    pub disks: Mutex<Disks>,
    pub gpus: Mutex<AllSmi>,
}

/// Valori possibili da sysinfo process
///     name: OsString,
///     cmd: Vec<OsString>,
///     exe: Option<PathBuf>,
///     pid: Pid,
///     user_id: Option<Uid>,
///     environ: Vec<OsString>,
///     cwd: Option<PathBuf>,
///     root: Option<PathBuf>,
///     pub(crate) memory: u64,
///     pub(crate) virtual_memory: u64,
///     pub(crate) parent: Option<Pid>,
///     status: ProcessStatus,
///     handle: Option<Arc<HandleWrapper>>,
///     cpu_calc_values: CPUsageCalculationValues,
///     start_time: u64,
///     pub(crate) run_time: u64,
///     cpu_usage: f32,
///     pub(crate) updated: bool,
///     old_read_bytes: u64,
///     old_written_bytes: u64,
///     read_bytes: u64,
///     written_bytes: u64,
///     accumulated_cpu_time: u64,
///     exists: bool,
#[derive(Serialize, Clone)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub cpu: f32,
    pub memory_mb: f64,
    pub user_id: Option<String>,
    pub read_bytes: u64,
    pub written_bytes: u64,
    pub accumulated_cpu_time: u64,
    pub cwd: Option<PathBuf>,
    pub root: Option<PathBuf>,
    pub start_time: String,
}

#[derive(Serialize, Clone)]
pub struct DiskInfo {
    pub name: String,
    pub used_gb: f64,
    pub total_gb: f64,
}

#[derive(Serialize, Clone)]
pub struct OverviewData {
    pub cpu_usage: f32,
    pub net_rx_kbps: f64,
    pub net_tx_kbps: f64,
    pub ram_used_mb: f64,
    pub ram_total_mb: f64,
    pub swap_used_mb: f64,
    pub swap_total_mb: f64,
    pub disks: Vec<DiskInfo>,
    pub net_interfaces: Vec<NetworkInterfaceInfo>,
    pub wifi_ssid: Option<String>,
    pub batter_state: Vec<BatteryStateModel>,
}

#[derive(Serialize, Clone)]
pub struct NetworkInterfaceInfo {
    pub name: String,
    pub rx_kbps: f64,
    pub tx_kbps: f64,
    pub ipv4: String,
    pub ipv6: String,
}

#[derive(Debug, Serialize, Clone)]
pub struct BatteryStateModel {
    pub index: usize,
    pub state: String,
    pub charge_percent: f32,
    pub time_to_full: String,
    pub time_to_empty: String,
    pub cycle_count: Option<u32>,
    pub energy_full_design_wh: f32,
    pub energy_full_wh: f32,
}

#[derive(Debug, Serialize, Clone)]
pub struct GpuModel {
    pub uuid: String,
    pub time: String,
    pub name: String,
    pub device_type: String, // "GPU", "NPU", etc.
    pub host_id: String,     // Host identifier (e.g., "10.82.128.41:9090")
    pub hostname: String,    // DNS hostname of the server
    pub instance: String,    // Instance name from metrics
    pub utilization: f64,
    pub ane_utilization: f64,
    pub temperature: u32,
    pub used_memory: u64,
    pub total_memory: u64,
    pub frequency: u32,
    pub power_consumption: f64,
    pub gpu_core_count: Option<u32>, // Number of GPU cores (e.g., Apple Silicon)
    pub performance_state: Option<u32>,
    pub fan_speed_rpm: Option<u32>,
    pub detail: HashMap<String, String>,
}

#[allow(dead_code)]
#[derive(Debug, Serialize)]
pub struct PacketInfo {
    pub no: u64,
    pub time: String,
    pub ip_source: IpAddr,
    pub ip_destination: IpAddr,
    pub source_port: Option<u16>,
    pub destination_port: Option<u16>,
    pub protocol: String,
    pub bytes: usize,
    pub domain: Option<String>,
    pub pid: Option<u32>,
    pub process: Option<String>,
}
