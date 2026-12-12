//! Nonblocking UDP batch fallback for platforms without sendmmsg / recvmmsg.
//! Reliability, ordering and per-client scheduling remain in the shared UTP layer.

use std::{io::ErrorKind, net::{SocketAddr, UdpSocket}, sync::atomic::Ordering};

pub const BATCH: usize = 32;
const MAX_PACKET: usize = 2048;

pub fn send(socket: &UdpSocket, datagrams: &[(SocketAddr, Vec<u8>)]) {
    super::WIRE.datagrams_out.fetch_add(datagrams.len() as u64, Ordering::Relaxed);
    super::WIRE.bytes_out.fetch_add(datagrams.iter().map(|(_, d)| d.len() as u64).sum(), Ordering::Relaxed);
    for (addr, data) in datagrams {
        // Best effort, like the Linux batch sender. The shared UTP layer handles retransmits.
        let _ = socket.send_to(data, addr);
    }
}

#[derive(Default)]
pub struct Inbox {
    scratch: Vec<u8>,
    buffers: Vec<[u8; MAX_PACKET]>,
    packets: Vec<(usize, SocketAddr)>,
}

impl Inbox {
    pub fn new() -> Self {
        Self {
            // Use room for any complete UDP datagram. In particular Winsock does not
            // silently return exactly the prefix of an oversize datagram.
            scratch: vec![0; 65536],
            buffers: vec![[0; MAX_PACKET]; BATCH],
            packets: Vec::with_capacity(BATCH),
        }
    }

    pub fn receive(&mut self, socket: &UdpSocket) -> usize {
        self.packets.clear();
        // Bound both accepted and dropped datagrams per pass.
        for _ in 0..BATCH {
            match socket.recv_from(&mut self.scratch) {
                Ok((len, addr)) if len <= MAX_PACKET => {
                    let i = self.packets.len();
                    self.buffers[i][..len].copy_from_slice(&self.scratch[..len]);
                    self.packets.push((len, addr));
                }
                Ok(_) => {}
                Err(err) if err.kind() == ErrorKind::Interrupted => continue,
                Err(_) => break,
            }
        }
        self.packets.len()
    }

    pub fn get(&self, i: usize) -> Option<(&[u8], SocketAddr)> {
        let &(len, addr) = self.packets.get(i)?;
        Some((&self.buffers[i][..len], addr))
    }

    pub fn capacity(&self) -> usize {
        self.buffers.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    fn portable_udp_returns_complete_payloads_and_senders() {
        let receiver = UdpSocket::bind("127.0.0.1:0").unwrap();
        receiver.set_nonblocking(true).unwrap();
        let source = UdpSocket::bind("127.0.0.1:0").unwrap();
        let dest = receiver.local_addr().unwrap();
        let from = source.local_addr().unwrap();
        let mut inbox = Inbox::new();
        assert_eq!(inbox.capacity(), BATCH);
        assert_eq!(inbox.receive(&receiver), 0);
        send(&source, &[(dest, vec![7; MAX_PACKET + 1]), (dest, b"pcds test".to_vec())]);
        let deadline = Instant::now() + Duration::from_secs(2);
        while inbox.receive(&receiver) == 0 && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(inbox.get(0), Some((&b"pcds test"[..], from)));
        assert!(inbox.get(1).is_none());
    }
}
