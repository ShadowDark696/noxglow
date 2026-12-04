use crate::contract::TvDevice;
use socket2::{Domain, Protocol, Socket, Type};
use std::collections::BTreeMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream, UdpSocket};
use std::time::{Duration, Instant};

const MDNS: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(224, 0, 0, 251)), 5353);
const SERVICES: [&str; 3] = [
    "_androidtvremote2._tcp.local",
    "_googlecast._tcp.local",
    "_adb-tls-connect._tcp.local",
];
const LISTEN_FOR: Duration = Duration::from_millis(2200);
const DEBUG_PORT: u16 = 5555;
const SWEEP_TIMEOUT: Duration = Duration::from_millis(600);
const PTR: u16 = 12;
const MAX_JUMPS: usize = 16;

pub fn scan() -> Vec<TvDevice> {
    let mut found = listen().unwrap_or_else(|error| {
        tracing::warn!(%error, "tv discovery failed");
        BTreeMap::new()
    });
    for host in sweep() {
        found.entry(host).or_insert(None);
    }
    found
        .into_iter()
        .map(|(host, name)| TvDevice {
            name: name.unwrap_or_else(|| host.to_string()),
            has_debugging: has_debugging(host),
            host: host.to_string(),
        })
        .collect()
}

fn has_debugging(host: Ipv4Addr) -> bool {
    let address = SocketAddr::new(IpAddr::V4(host), DEBUG_PORT);
    TcpStream::connect_timeout(&address, Duration::from_millis(500)).is_ok()
}

fn sweep() -> Vec<Ipv4Addr> {
    let Ok(local) = crate::remote::lan_ip().parse::<Ipv4Addr>() else {
        return Vec::new();
    };
    let [a, b, c, own] = local.octets();
    let workers: Vec<_> = (1..=254u8)
        .filter(|last| *last != own)
        .map(|last| {
            let host = Ipv4Addr::new(a, b, c, last);
            std::thread::spawn(move || {
                let address = SocketAddr::new(IpAddr::V4(host), DEBUG_PORT);
                TcpStream::connect_timeout(&address, SWEEP_TIMEOUT)
                    .is_ok()
                    .then_some(host)
            })
        })
        .collect();
    workers
        .into_iter()
        .filter_map(|worker| worker.join().ok().flatten())
        .collect()
}

fn open_socket() -> std::io::Result<UdpSocket> {
    let local = crate::remote::lan_ip()
        .parse::<Ipv4Addr>()
        .unwrap_or(Ipv4Addr::UNSPECIFIED);
    let socket = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP))?;
    if !local.is_unspecified() {
        socket.set_multicast_if_v4(&local)?;
    }
    socket.bind(&SocketAddr::new(IpAddr::V4(local), 0).into())?;
    let socket = UdpSocket::from(socket);
    socket.set_read_timeout(Some(Duration::from_millis(200)))?;
    Ok(socket)
}

fn listen() -> std::io::Result<BTreeMap<Ipv4Addr, Option<String>>> {
    let socket = open_socket()?;
    for service in SERVICES {
        socket.send_to(&query(service), MDNS)?;
    }
    let mut found = BTreeMap::new();
    let mut buffer = [0u8; 9000];
    let deadline = Instant::now() + LISTEN_FOR;
    while Instant::now() < deadline {
        let Ok((size, SocketAddr::V4(sender))) = socket.recv_from(&mut buffer) else {
            continue;
        };
        let name = instance_name(&buffer[..size]);
        let slot = found.entry(*sender.ip()).or_insert(None);
        if slot.is_none() {
            *slot = name;
        }
    }
    Ok(found)
}

fn query(service: &str) -> Vec<u8> {
    let mut packet = vec![0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0];
    for label in service.split('.') {
        packet.push(label.len() as u8);
        packet.extend_from_slice(label.as_bytes());
    }
    packet.extend_from_slice(&[0, 0, 0, PTR as u8, 0, 1]);
    packet
}

fn read_u16(packet: &[u8], offset: usize) -> Option<u16> {
    Some(u16::from_be_bytes([
        *packet.get(offset)?,
        *packet.get(offset + 1)?,
    ]))
}

fn read_name(packet: &[u8], start: usize) -> Option<(Vec<String>, usize)> {
    let mut labels = Vec::new();
    let mut offset = start;
    let mut after = None;
    for _ in 0..MAX_JUMPS * 8 {
        let length = *packet.get(offset)? as usize;
        if length == 0 {
            return Some((labels, after.unwrap_or(offset + 1)));
        }
        if length & 0xC0 == 0xC0 {
            after.get_or_insert(offset + 2);
            offset = (read_u16(packet, offset)? & 0x3FFF) as usize;
            continue;
        }
        let label = packet.get(offset + 1..offset + 1 + length)?;
        labels.push(String::from_utf8_lossy(label).into_owned());
        offset += 1 + length;
    }
    None
}

fn instance_name(packet: &[u8]) -> Option<String> {
    let questions = read_u16(packet, 4)?;
    let records = read_u16(packet, 6)? as usize
        + read_u16(packet, 8)? as usize
        + read_u16(packet, 10)? as usize;
    let mut offset = 12;
    for _ in 0..questions {
        offset = read_name(packet, offset)?.1 + 4;
    }
    for _ in 0..records {
        let (_, after_name) = read_name(packet, offset)?;
        let kind = read_u16(packet, after_name)?;
        let length = read_u16(packet, after_name + 8)? as usize;
        let data = after_name + 10;
        if kind == PTR {
            let (labels, _) = read_name(packet, data)?;
            if let Some(first) = labels.into_iter().next().filter(|label| !label.is_empty()) {
                return Some(first);
            }
        }
        offset = data + length;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer(instance: &str) -> Vec<u8> {
        let mut packet = vec![0, 0, 0x84, 0, 0, 0, 0, 1, 0, 0, 0, 0];
        for label in "_googlecast._tcp.local".split('.') {
            packet.push(label.len() as u8);
            packet.extend_from_slice(label.as_bytes());
        }
        packet.push(0);
        packet.extend_from_slice(&[0, 12, 0, 1, 0, 0, 0, 120]);
        let rdata_length = 1 + instance.len() + 2;
        packet.extend_from_slice(&(rdata_length as u16).to_be_bytes());
        packet.push(instance.len() as u8);
        packet.extend_from_slice(instance.as_bytes());
        packet.extend_from_slice(&[0xC0, 12]);
        packet
    }

    #[test]
    fn reads_the_instance_behind_a_compressed_name() {
        assert_eq!(
            instance_name(&answer("Aguelito")).as_deref(),
            Some("Aguelito")
        );
    }

    #[test]
    fn truncated_packets_give_no_name() {
        let packet = answer("Aguelito");
        assert_eq!(instance_name(&packet[..20]), None);
    }

    #[test]
    fn query_asks_for_pointer_records() {
        let packet = query("_googlecast._tcp.local");
        assert_eq!(&packet[packet.len() - 4..], &[0, 12, 0, 1]);
    }
}
