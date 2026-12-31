mod check_privilege;
mod installed_apps;
mod models;
mod net_all;
mod utils;
mod window_state;

#[cfg(target_os = "linux")]
mod net_linux;

use crate::check_privilege::is_elevated;
use crate::installed_apps::{list_apps, list_packages};
use crate::models::{
    AppState, BatteryStateModel, DiskInfo, GpuModel, NetworkInterfaceInfo, OverviewData,
    PacketInfo, ProcessInfo,
};
use crate::utils::{format_duration, get_wifi_ssid};
use crate::window_state::WindowState;
use all_smi::AllSmi;
use battery::units::{energy::watt_hour, ratio::percent};
use chrono::DateTime;
use pnet::datalink;
use pnet::datalink::Channel::Ethernet;
use serde_json::json;
use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::Mutex;
use sysinfo::{Disks, Networks, System};
use tauri::{Manager, PhysicalSize, State, WindowEvent};
use tauri_plugin_store::{JsonValue, StoreExt};

#[cfg(target_os = "windows")]
use crate::utils::resolve_windows_username;

#[cfg(target_os = "linux")]
pub use net_linux::find_process;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let sys = System::new_all().expect("Failed to create System");
    let networks = Networks::new_with_refreshed_list().expect("Failed to create Networks");
    let disks = Disks::new_with_refreshed_list().expect("Failed to create Disks");
    let smi = AllSmi::new().expect("Failed to create AllSmi");

    tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::new().build())
        .manage(AppState {
            sys: Mutex::new(sys),
            networks: Mutex::new(networks),
            disks: Mutex::new(disks),
            gpus: Mutex::new(smi),
        })
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            get_processes,
            get_overview,
            kill_process,
            get_installed_apps,
            get_is_elevated,
            get_gpu_usage,
            sniffer,
        ])
        .setup(|app| {
            let store = app.store("msymon_settings.json")?;
            let store_settings: WindowState = store
                .get("settings")
                .and_then(|value| serde_json::from_value(value).ok())
                .unwrap_or(WindowState {
                    is_maximized: false,
                });

            if let Some(window) = app.get_webview_window("main") {
                if store_settings.is_maximized {
                    let _ = window.maximize();
                } else {
                    if let Ok(Some(monitor)) = window.current_monitor() {
                        let size = monitor.size();
                        let scale_factor = monitor.scale_factor();

                        let width = (size.width as f64 * 0.8 / scale_factor) as u32;
                        let height = (size.height as f64 * 0.8 / scale_factor) as u32;

                        let _ =
                            window.set_size(tauri::Size::Physical(PhysicalSize { width, height }));

                        let _ = window.center();
                    }
                }
            }

            let main_window = app
                .get_webview_window("main")
                .expect("main window not found");

            // SALVATAGGIO STATO ALLA CHIUSURA
            main_window.on_window_event({
                let window = main_window.clone();

                move |event| {
                    if let WindowEvent::CloseRequested { .. } = event {
                        if let Ok(is_maximized) = window.is_maximized() {
                            store.set("settings", json!(WindowState { is_maximized }));
                        }
                    }
                }
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[tauri::command]
fn get_processes(state: State<AppState>, filter: String) -> Vec<ProcessInfo> {
    let mut sys = state.sys.lock().unwrap();
    sys.refresh_all();

    let current_uid = sysinfo::get_current_pid()
        .ok()
        .and_then(|pid| sys.process(pid))
        .and_then(|p| p.user_id())
        .cloned();

    let mut processes: Vec<ProcessInfo> = sys
        .processes()
        .values()
        .filter(|p| match filter.as_str() {
            "own" => p.user_id() == current_uid.as_ref(),
            "system" => p.user_id() != current_uid.as_ref(),
            _ => true, // "all"
        })
        .map(|p| ProcessInfo {
            pid: p.pid().as_u32(),
            name: p.name().to_string_lossy().to_string(),
            cpu: p.cpu_usage(),
            memory_mb: p.memory() as f64 / 1024.0 / 1024.0,
            // user_id: p.user_id().map(|u| u.to_string()),
            user_id: p.user_id().and_then(|uid| {
                #[cfg(not(target_os = "windows"))]
                {
                    users::get_user_by_uid(**uid).map(|u| u.name().to_string_lossy().to_string())
                }

                #[cfg(target_os = "windows")]
                {
                    resolve_windows_username(uid)
                    // Some(uid.to_string())
                }
            }),
            read_bytes: p.disk_usage().read_bytes,
            written_bytes: p.disk_usage().written_bytes,
            accumulated_cpu_time: p.accumulated_cpu_time(),
            cwd: p.cwd().map(|p| p.to_path_buf()),
            root: p.root().map(|p| p.to_path_buf()),
            start_time: DateTime::from_timestamp(p.start_time() as i64, 0)
                .map(|dt| dt.format("%d/%m %H:%M:%S").to_string())
                .unwrap_or_default(),
        })
        .collect();

    processes.sort_by(|a, b| b.cpu.partial_cmp(&a.cpu).unwrap());
    processes
}

#[tauri::command]
fn get_overview(state: State<AppState>) -> Result<OverviewData, String> {
    let mut sys = state.sys.lock().unwrap();
    let mut networks = state.networks.lock().unwrap();
    let disks = state.disks.lock().unwrap();

    sys.refresh_cpu_all();
    sys.refresh_memory();
    networks.refresh(true);

    let net_interfaces: Vec<NetworkInterfaceInfo> = networks
        .iter()
        .map(|(name, net)| {
            let ipv4 = net
                .ip_networks()
                .iter()
                .find(|ip| ip.addr.is_ipv4())
                .map(|ip| ip.addr.to_string())
                .unwrap_or_default();

            let ipv6 = net
                .ip_networks()
                .iter()
                .find(|ip| ip.addr.is_ipv6())
                .map(|ip| ip.addr.to_string())
                .unwrap_or_default();

            NetworkInterfaceInfo {
                name: name.display().to_string(),
                rx_kbps: net.received() as f64 / 1024.0 / 2.0,
                tx_kbps: net.transmitted() as f64 / 1024.0 / 2.0,
                ipv4,
                ipv6,
            }
        })
        .collect();

    let total_rx = net_interfaces.iter().fold(0.0, |acc, i| acc + i.rx_kbps);
    let total_tx = net_interfaces.iter().fold(0.0, |acc, i| acc + i.tx_kbps);

    let disk_list = disks
        .iter()
        .map(|d| DiskInfo {
            name: d.mount_point().to_string_lossy().to_string(),
            used_gb: (d.total_space() - d.available_space()) as f64 / 1024.0 / 1024.0 / 1024.0,
            total_gb: d.total_space() as f64 / 1024.0 / 1024.0 / 1024.0,
        })
        .collect();

    let manager = battery::Manager::new().map_err(|e| e.to_string())?;
    let mut batteries = Vec::new();

    for (idx, maybe_battery) in manager.batteries().map_err(|e| e.to_string())?.enumerate() {
        let battery = maybe_battery.map_err(|e| e.to_string())?;

        let model = BatteryStateModel {
            index: idx + 1,
            state: format!("{:?}", battery.state()),
            charge_percent: battery.state_of_charge().get::<percent>(),
            time_to_full: format_duration(battery.time_to_full()),
            time_to_empty: format_duration(battery.time_to_empty()),
            cycle_count: battery.cycle_count(),
            energy_full_design_wh: battery.energy_full_design().get::<watt_hour>(),
            energy_full_wh: battery.energy_full().get::<watt_hour>(),
        };

        batteries.push(model);
    }

    Ok(OverviewData {
        cpu_usage: sys.global_cpu_usage(),
        net_rx_kbps: total_rx,
        net_tx_kbps: total_tx,
        ram_used_mb: sys.used_memory() as f64 / 1024.0 / 1024.0,
        ram_total_mb: sys.total_memory() as f64 / 1024.0 / 1024.0,
        swap_used_mb: sys.used_swap() as f64 / 1024.0 / 1024.0,
        swap_total_mb: sys.total_swap() as f64 / 1024.0 / 1024.0,
        disks: disk_list,
        net_interfaces,
        wifi_ssid: get_wifi_ssid(),
        batter_state: batteries,
    })
}

#[tauri::command]
fn kill_process(state: State<AppState>, pid: u32) -> bool {
    let sys = state.sys.lock().unwrap();

    if let Some(process) = sys.process(sysinfo::Pid::from_u32(pid)) {
        process.kill()
    } else {
        false
    }
}

#[tauri::command]
fn get_installed_apps() -> JsonValue {
    let apps = list_apps();
    let pkgs = list_packages();
    let list = [&apps[..], &pkgs[..]].concat();

    // println!("{}",json!(list));

    json!(list)
}

#[tauri::command]
fn get_is_elevated() -> bool {
    is_elevated()
}

#[tauri::command]
fn get_gpu_usage(state: State<AppState>) -> Vec<GpuModel> {
    let smi = state.gpus.lock().unwrap();

    let mut gpu_models = Vec::new();

    for gpu in smi.get_gpu_info() {
        gpu_models.push(GpuModel {
            uuid: gpu.uuid,
            time: gpu.time,
            name: gpu.name,
            device_type: gpu.device_type,
            host_id: gpu.host_id,
            hostname: gpu.hostname,
            instance: gpu.instance,
            utilization: gpu.utilization,
            ane_utilization: gpu.ane_utilization,
            temperature: gpu.temperature,
            used_memory: gpu.used_memory,
            total_memory: gpu.total_memory,
            frequency: gpu.frequency,
            power_consumption: gpu.power_consumption,
            gpu_core_count: Some(gpu.gpu_core_count.unwrap_or(0)),
            performance_state: Some(gpu.performance_state.unwrap_or(0)),
            fan_speed_rpm: Some(gpu.fan_speed_rpm.unwrap_or(0)),
            detail: gpu.detail,
        });

        // println!(
        //     "{} - {}",
        //     gpu.gpu_core_count.unwrap_or(0), gpu.fan_speed_rpm.unwrap_or(0)
        // );
        //
        // for (k, v) in gpu.detail {
        //     println!("{k} -> {v}");
        // }
    }

    gpu_models
}

#[tauri::command]
fn sniffer() -> Vec<PacketInfo> {
    let interface = datalink::interfaces()
        .into_iter()
        .find(|i| i.name == "wlan0")
        .expect("Interfaccia wlan0 non trovata");

    let mut config = datalink::Config::default();
    config.promiscuous = true;

    let mut rx = match datalink::channel(&interface, config) {
        Ok(Ethernet(_, rx)) => rx,
        Ok(_) => panic!("Canale non Ethernet"),
        Err(e) => panic!("Errore apertura canale: {}", e),
    };

    // println!("Cattura avviata su {}", interface.name);

    let mut counter: u64 = 0;
    let mut domain_cache: HashMap<IpAddr, String> = HashMap::new();
    let mut packet_info = Vec::new();

    match rx.next() {
        Ok(data) => {
            let next_no = counter + 1;

            if let Some(packet) = net_all::parse_packet(data, next_no, &mut domain_cache) {
                counter = next_no;

                packet_info.push(PacketInfo {
                    no: packet.no,
                    time: packet.time,
                    ip_source: packet.ip_source,
                    ip_destination: packet.ip_destination,
                    source_port: packet.source_port,
                    destination_port: packet.destination_port,
                    protocol: packet.protocol,
                    bytes: packet.bytes,
                    domain: packet.domain,
                    pid: packet.pid,
                    process: packet.process,
                });
            }
        }
        Err(e) => {
            eprintln!("Errore lettura pacchetto: {}", e);
        }
    }

    packet_info
}
