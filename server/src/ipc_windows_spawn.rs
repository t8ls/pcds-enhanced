//! Native Windows front/bank bootstrap. The temporary transport listens on
//! loopback only. A random one-use secret travels over the inherited stdin pipe,
//! never in argv, environment, or over the socket. Both endpoints prove possession
//! before exchanging IPC. This is not isolation against other code running as the
//! same Windows account (which already controls its processes and files).
use crate::ipc::Link;
use ring::hmac;
use ring::rand::{SecureRandom, SystemRandom};
use std::io::{self, ErrorKind, Read, Write};
use std::net::{Ipv4Addr, SocketAddrV4, TcpListener, TcpStream};
use std::os::windows::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const START_TIMEOUT: Duration = Duration::from_secs(5);
const PROOF_TIMEOUT: Duration = Duration::from_millis(250);
const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
const FRONT_PROOF: &[u8] = b"pcds Windows bank bootstrap v1: front";
const BANK_PROOF: &[u8] = b"pcds Windows bank bootstrap v1: bank";

fn remaining(deadline: Instant) -> io::Result<Duration> {
    let left = deadline.saturating_duration_since(Instant::now());
    if left.is_zero() {
        return Err(io::Error::new(ErrorKind::TimedOut, "Windows bank proof deadline"));
    }
    Ok(left)
}

fn write_proof(stream: &mut TcpStream, key: &hmac::Key, role: &[u8], deadline: Instant) -> io::Result<()> {
    let proof = hmac::sign(key, role);
    let mut tail = proof.as_ref();
    while !tail.is_empty() {
        stream.set_write_timeout(Some(remaining(deadline)?))?;
        match stream.write(tail) {
            Ok(0) => return Err(io::Error::new(ErrorKind::WriteZero, "Windows bank proof socket closed")),
            Ok(n) => tail = &tail[n..],
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    remaining(deadline).map(|_| ())
}

fn read_proof(stream: &mut TcpStream, key: &hmac::Key, role: &[u8], deadline: Instant) -> io::Result<()> {
    let mut proof = [0; 32];
    let mut tail = &mut proof[..];
    while !tail.is_empty() {
        stream.set_read_timeout(Some(remaining(deadline)?))?;
        match stream.read(tail) {
            Ok(0) => return Err(io::Error::new(ErrorKind::UnexpectedEof, "Windows bank proof socket closed")),
            Ok(n) => tail = &mut tail[n..],
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    remaining(deadline)?;
    hmac::verify(key, role, &proof).map_err(|_| io::Error::new(ErrorKind::PermissionDenied, "Windows bank peer proof did not match"))
}

pub fn spawn(mut command: Command) -> io::Result<(Child, Link)> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    listener.set_nonblocking(true)?;
    let mut ticket = [0; 34];
    ticket[..2].copy_from_slice(&listener.local_addr()?.port().to_le_bytes());
    SystemRandom::new().fill(&mut ticket[2..]).map_err(|_| io::Error::other("Windows bank random capability failed"))?;
    let key = hmac::Key::new(hmac::HMAC_SHA256, &ticket[2..]);
    let mut child = command.stdin(Stdio::piped()).creation_flags(CREATE_NEW_PROCESS_GROUP).spawn()?;
    let result = (|| {
        child.stdin.take().ok_or_else(|| io::Error::other("bank bootstrap pipe missing"))?.write_all(&ticket)?;
        let deadline = Instant::now() + START_TIMEOUT;
        while Instant::now() < deadline {
            if let Some(status) = child.try_wait()? {
                return Err(io::Error::other(format!("bank exited during bootstrap: {status}")));
            }
            match listener.accept() {
                Ok((mut stream, _)) => {
                    // Winsock accept can carry the listening socket properties forward.
                    stream.set_nonblocking(false)?;
                    let peer_deadline = deadline.min(Instant::now() + PROOF_TIMEOUT);
                    if read_proof(&mut stream, &key, BANK_PROOF, peer_deadline)
                        .and_then(|_| write_proof(&mut stream, &key, FRONT_PROOF, peer_deadline)).is_err()
                    {
                        continue;
                    }
                    stream.set_read_timeout(None)?;
                    stream.set_write_timeout(None)?;
                    stream.set_nodelay(true)?;
                    stream.set_nonblocking(true)?;
                    return Ok(Link::with_blocking(stream, false));
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock => std::thread::sleep(remaining(deadline)?.min(Duration::from_millis(5))),
                Err(e) => return Err(e),
            }
        }
        Err(io::Error::new(ErrorKind::TimedOut, "Windows bank bootstrap did not authenticate"))
    })();
    match result {
        Ok(link) => Ok((child, link)),
        Err(e) => { let _ = child.kill(); let _ = child.wait(); Err(e) }
    }
}

pub fn connect() -> io::Result<Link> {
    let mut ticket = [0; 34];
    io::stdin().read_exact(&mut ticket)?;
    let port = u16::from_le_bytes([ticket[0], ticket[1]]);
    let key = hmac::Key::new(hmac::HMAC_SHA256, &ticket[2..]);
    let addr = SocketAddrV4::new(Ipv4Addr::LOCALHOST, port);
    let deadline = Instant::now() + START_TIMEOUT;
    let mut stream = TcpStream::connect_timeout(&addr.into(), remaining(deadline)?)?;
    write_proof(&mut stream, &key, BANK_PROOF, deadline)?;
    read_proof(&mut stream, &key, FRONT_PROOF, deadline)?;
    stream.set_read_timeout(None)?;
    stream.set_write_timeout(None)?;
    stream.set_nodelay(true)?;
    Ok(Link::with_blocking(stream, true))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sockets() -> (TcpStream, TcpStream) {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let child = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let (parent, _) = listener.accept().unwrap();
        (parent, child)
    }

    #[test]
    fn both_sides_validate_role_separated_proofs() {
        let (mut parent, mut child) = sockets();
        let key = hmac::Key::new(hmac::HMAC_SHA256, &[42; 32]);
        let deadline = Instant::now() + Duration::from_secs(2);
        write_proof(&mut child, &key, BANK_PROOF, deadline).unwrap();
        read_proof(&mut parent, &key, BANK_PROOF, deadline).unwrap();
        write_proof(&mut parent, &key, FRONT_PROOF, deadline).unwrap();
        read_proof(&mut child, &key, FRONT_PROOF, deadline).unwrap();
        write_proof(&mut child, &key, BANK_PROOF, deadline).unwrap();
        assert_eq!(read_proof(&mut parent, &key, FRONT_PROOF, deadline).unwrap_err().kind(), ErrorKind::PermissionDenied);
    }

    #[test]
    fn partial_proof_does_not_extend_the_deadline() {
        let (mut parent, mut child) = sockets();
        child.write_all(&[0]).unwrap();
        let key = hmac::Key::new(hmac::HMAC_SHA256, &[42; 32]);
        let deadline = Instant::now() + Duration::from_millis(100);
        assert!(matches!(read_proof(&mut parent, &key, BANK_PROOF, deadline).unwrap_err().kind(), ErrorKind::TimedOut | ErrorKind::WouldBlock));
    }
}
