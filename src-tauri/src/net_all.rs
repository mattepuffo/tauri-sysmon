use std::collections::HashMap;
use std::net::IpAddr;
use pnet::packet::ethernet::{EtherTypes, EthernetPacket};
use pnet::packet::ip::{IpNextHeaderProtocol, IpNextHeaderProtocols};
use pnet::packet::ipv4::Ipv4Packet;
use pnet::packet::ipv6::Ipv6Packet;
use pnet::packet::Packet;
use crate::find_process;
use crate::models::PacketInfo;

pub fn analyze_dns(data: &[u8], domain_cache: &mut HashMap<IpAddr, String>) -> Option<String> {
    let dns = match dns_parser::Packet::parse(data) {
        Ok(packet) => packet,
        Err(_) => return None,
    };

    let domain = dns
        .questions
        .first()
        .map(|question| question.qname.to_string());

    // Se è una risposta DNS aggiorniamo la cache
    if !dns.header.query {
        if let Some(domain) = &domain {
            for answer in &dns.answers {
                match &answer.data {
                    dns_parser::RData::A(ip) => {
                        domain_cache.insert(IpAddr::V4(ip.0), domain.clone());
                    }

                    dns_parser::RData::AAAA(ip) => {
                        domain_cache.insert(IpAddr::V6(ip.0), domain.clone());
                    }

                    _ => {}
                }
            }
        }
    }

    domain
}

pub fn parse_packet(
    data: &[u8],
    no: u64,
    domain_cache: &mut HashMap<IpAddr, String>,
) -> Option<PacketInfo> {
    let ethernet = EthernetPacket::new(data)?;

    let (ip_source, ip_destination, protocol_name, domain, source_port, destination_port) =
        match ethernet.get_ethertype() {
            // IPv4
            EtherTypes::Ipv4 => {
                let ip = Ipv4Packet::new(ethernet.payload())?;

                let source = IpAddr::V4(ip.get_source());
                let destination = IpAddr::V4(ip.get_destination());

                let (protocol, domain, src_port, dst_port) = analyze_ip_payload(
                    ip.get_next_level_protocol(),
                    ip.payload(),
                    &source,
                    &destination,
                    domain_cache,
                );

                (source, destination, protocol, domain, src_port, dst_port)
            }

            // IPv6
            EtherTypes::Ipv6 => {
                let ip = Ipv6Packet::new(ethernet.payload())?;

                let source = IpAddr::V6(ip.get_source());
                let destination = IpAddr::V6(ip.get_destination());

                let (protocol, domain, src_port, dst_port) = analyze_ip_payload(
                    ip.get_next_header(),
                    ip.payload(),
                    &source,
                    &destination,
                    domain_cache,
                );

                (source, destination, protocol, domain, src_port, dst_port)
            }

            _ => return None,
        };

    // Identificazione processo
    let process_info = find_process(
        ip_source,
        ip_destination,
        source_port.unwrap_or(0),
        destination_port.unwrap_or(0),
        if source_port.is_some() {
            if protocol_name == "DNS" {
                "UDP"
            } else {
                &protocol_name
            }
        } else {
            &protocol_name
        },
    );

    Some(PacketInfo {
        no,
        time: chrono::Local::now()
            .format("%d/%m/%Y %H:%M:%S%.3f")
            .to_string(),
        ip_source,
        ip_destination,
        source_port,
        destination_port,
        protocol: protocol_name,
        bytes: data.len(),
        domain,
        pid: process_info.as_ref().map(|p| p.pid),
        process: process_info.map(|p| p.name),
    })
}

pub fn get_protocol_name(protocol: IpNextHeaderProtocol) -> String {
    if protocol == IpNextHeaderProtocols::Tcp {
        "TCP".to_string()
    } else if protocol == IpNextHeaderProtocols::Udp {
        "UDP".to_string()
    } else if protocol == IpNextHeaderProtocols::Icmp {
        "ICMP".to_string()
    } else if protocol == IpNextHeaderProtocols::Icmpv6 {
        "ICMPv6".to_string()
    } else {
        "OTHER".to_string()
    }
}

pub fn analyze_ip_payload(
    protocol: IpNextHeaderProtocol,
    payload: &[u8],
    source: &IpAddr,
    destination: &IpAddr,
    domain_cache: &mut HashMap<IpAddr, String>,
) -> (String, Option<String>, Option<u16>, Option<u16>) {
    let mut protocol_name = get_protocol_name(protocol);
    let mut domain = None;
    let mut source_port = None;
    let mut destination_port = None;

    // TCP
    if protocol == IpNextHeaderProtocols::Tcp {
        if let Some(tcp) = pnet::packet::tcp::TcpPacket::new(payload) {
            source_port = Some(tcp.get_source());
            destination_port = Some(tcp.get_destination());
        }
    }

    // UDP
    if protocol == IpNextHeaderProtocols::Udp {
        if let Some(udp) = pnet::packet::udp::UdpPacket::new(payload) {
            let src_port = udp.get_source();
            let dst_port = udp.get_destination();

            source_port = Some(src_port);
            destination_port = Some(dst_port);

            if src_port == 53 || dst_port == 53 {
                domain = analyze_dns(udp.payload(), domain_cache);

                if domain.is_some() {
                    protocol_name = "DNS".to_string();
                }
            }
        }
    }

    // Recuperiamo il dominio dalla cache
    if domain.is_none() {
        domain = domain_cache
            .get(destination)
            .cloned()
            .or_else(|| domain_cache.get(source).cloned());
    }

    (protocol_name, domain, source_port, destination_port)
}