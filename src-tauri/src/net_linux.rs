use std::collections::HashMap;
use std::fs;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
}

#[derive(Debug, Clone)]
struct SocketEntry {
    local_ip: IpAddr,
    local_port: u16,
    remote_ip: IpAddr,
    remote_port: u16,
    protocol: String,
    inode: u64,
    process: Option<ProcessInfo>,
}

struct ProcessCache {
    sockets: Vec<SocketEntry>,
    last_update: Option<Instant>,
}

static CACHE: OnceLock<Mutex<ProcessCache>> = OnceLock::new();

pub fn find_process(
    source: IpAddr,
    destination: IpAddr,
    source_port: u16,
    destination_port: u16,
    protocol: &str,
) -> Option<ProcessInfo> {
    let cache = CACHE.get_or_init(|| {
        Mutex::new(ProcessCache {
            sockets: Vec::new(),
            last_update: None,
        })
    });

    let mut cache = cache.lock().ok()?;

    // Aggiorniamo la cache al massimo ogni secondo
    let refresh = cache
        .last_update
        .map(|last| last.elapsed() >= Duration::from_secs(1))
        .unwrap_or(true);

    if refresh {
        cache.sockets = load_sockets();
        cache.last_update = Some(Instant::now());
    }

    // Cerchiamo una connessione compatibile con il pacchetto
    cache
        .sockets
        .iter()
        .find(|socket| {
            if !socket.protocol.eq_ignore_ascii_case(protocol) {
                return false;
            }

            // Traffico in uscita:
            // local = source, remote = destination
            let outgoing = socket.local_port == source_port
                && socket.remote_port == destination_port
                && ip_matches(socket.local_ip, source)
                && ip_matches(socket.remote_ip, destination);

            // Traffico in ingresso:
            // local = destination, remote = source
            let incoming = socket.local_port == destination_port
                && socket.remote_port == source_port
                && ip_matches(socket.local_ip, destination)
                && ip_matches(socket.remote_ip, source);

            // UDP non connesso: il socket può avere endpoint remoto
            // non specificato (0.0.0.0:0 oppure [::]:0).
            let udp_outgoing = socket.protocol == "UDP"
                && socket.local_port == source_port
                && socket.remote_port == 0
                && ip_matches(socket.local_ip, source);

            let udp_incoming = socket.protocol == "UDP"
                && socket.local_port == destination_port
                && socket.remote_port == 0
                && ip_matches(socket.local_ip, destination);

            outgoing || incoming || udp_outgoing || udp_incoming
        })
        .and_then(|socket| socket.process.clone())
}

fn ip_matches(socket_ip: IpAddr, packet_ip: IpAddr) -> bool {
    socket_ip == packet_ip || socket_ip.is_unspecified()
}

fn load_sockets() -> Vec<SocketEntry> {
    let mut sockets = Vec::new();

    load_socket_file("/proc/net/tcp", "TCP", false, &mut sockets);
    load_socket_file("/proc/net/tcp6", "TCP", true, &mut sockets);
    load_socket_file("/proc/net/udp", "UDP", false, &mut sockets);
    load_socket_file("/proc/net/udp6", "UDP", true, &mut sockets);

    // Associazione inode -> processo
    let processes = load_processes();

    for socket in &mut sockets {
        socket.process = processes.get(&socket.inode).cloned();
    }

    sockets
}

fn load_socket_file(path: &str, protocol: &str, ipv6: bool, sockets: &mut Vec<SocketEntry>) {
    let content = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(_) => return,
    };

    for line in content.lines().skip(1) {
        let fields: Vec<&str> = line.split_whitespace().collect();

        if fields.len() < 10 {
            continue;
        }

        let local = match parse_endpoint(fields[1], ipv6) {
            Some(endpoint) => endpoint,
            None => continue,
        };

        let remote = match parse_endpoint(fields[2], ipv6) {
            Some(endpoint) => endpoint,
            None => continue,
        };

        let inode = match fields[9].parse::<u64>() {
            Ok(inode) if inode != 0 => inode,
            _ => continue,
        };

        sockets.push(SocketEntry {
            local_ip: local.0,
            local_port: local.1,
            remote_ip: remote.0,
            remote_port: remote.1,
            protocol: protocol.to_string(),
            inode,
            process: None,
        });
    }
}

fn parse_endpoint(value: &str, ipv6: bool) -> Option<(IpAddr, u16)> {
    let (address, port) = value.split_once(':')?;

    let port = u16::from_str_radix(port, 16).ok()?;

    let ip = if ipv6 {
        let mut bytes = [0u8; 16];

        if address.len() != 32 {
            return None;
        }

        // /proc/net/tcp6 rappresenta gli indirizzi in gruppi
        // da 32 bit in ordine little-endian su Linux x86/x86_64.
        for i in 0..4 {
            let start = i * 8;
            let word = u32::from_str_radix(&address[start..start + 8], 16).ok()?;

            bytes[i * 4..i * 4 + 4].copy_from_slice(&word.to_le_bytes());
        }

        IpAddr::V6(Ipv6Addr::from(bytes))
    } else {
        if address.len() != 8 {
            return None;
        }

        let value = u32::from_str_radix(address, 16).ok()?;

        IpAddr::V4(Ipv4Addr::from(value.to_le_bytes()))
    };

    Some((ip, port))
}

fn load_processes() -> HashMap<u64, ProcessInfo> {
    let mut processes = HashMap::new();

    let entries = match fs::read_dir("/proc") {
        Ok(entries) => entries,
        Err(_) => return processes,
    };

    for entry in entries.flatten() {
        let filename = entry.file_name();
        let pid = match filename.to_string_lossy().parse::<u32>() {
            Ok(pid) => pid,
            Err(_) => continue,
        };

        let name = match fs::read_to_string(format!("/proc/{}/comm", pid)) {
            Ok(name) => name.trim().to_string(),
            Err(_) => continue,
        };

        let fd_path = format!("/proc/{}/fd", pid);

        let fds = match fs::read_dir(fd_path) {
            Ok(fds) => fds,
            Err(_) => continue,
        };

        for fd in fds.flatten() {
            let target = match fs::read_link(fd.path()) {
                Ok(target) => target,
                Err(_) => continue,
            };

            let target = target.to_string_lossy();

            // Cerchiamo link del tipo socket:[123456]
            if let Some(inode) = target
                .strip_prefix("socket:[")
                .and_then(|value| value.strip_suffix(']'))
                .and_then(|value| value.parse::<u64>().ok())
            {
                processes.entry(inode).or_insert_with(|| ProcessInfo {
                    pid,
                    name: name.clone(),
                });
            }
        }
    }

    processes
}
