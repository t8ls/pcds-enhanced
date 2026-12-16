//! Native Windows front/bank bootstrap. The temporary transport listens on
//! loopback only, and the random one-use capability travels over an inherited
//! anonymous stdin pipe, never in the command line or environment.
use crate::ipc::Link;
use ring::rand::{SecureRandom, SystemRandom};
use std::io::{self, ErrorKind, Read, Write};
use std::net::{Ipv4Addr, SocketAddrV4, TcpListener, TcpStream};
use std::os::windows::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const START_TIMEOUT: Duration = Duration::from_secs(5);
const PROOF_TIMEOUT: Duration = Duration::from_millis(150);
const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;

pub fn spawn(mut command: Command) -> io::Result<(Child, Link)> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    listener.set_nonblocking(true)?;
    let mut ticket = [0; 34];
    ticket[..2].copy_from_slice(&listener.local_addr()?.port().to_le_bytes());
    SystemRandom::new().fill(&mut ticket[2..]).map_err(|_| io::Error::other("Windows bank random capability failed"))?;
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
                    let mut proof = [0; 32];
                    stream.set_read_timeout(Some(PROOF_TIMEOUT))?;
                    #[allow(deprecated)]
                    let verified = stream.read_exact(&mut proof).is_ok()
                        && ring::constant_time::verify_slices_are_equal(&ticket[2..], &proof).is_ok();
                    if !verified { continue; }
                    stream.set_read_timeout(None)?;
                    stream.set_nodelay(true)?;
                    stream.set_nonblocking(true)?;
                    return Ok(Link::with_blocking(stream, false));
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(5)),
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
    let addr = SocketAddrV4::new(Ipv4Addr::LOCALHOST, port);
    let mut stream = TcpStream::connect_timeout(&addr.into(), START_TIMEOUT)?;
    stream.set_write_timeout(Some(START_TIMEOUT))?;
    stream.write_all(&ticket[2..])?;
    stream.set_write_timeout(None)?;
    stream.set_nodelay(true)?;
    Ok(Link::with_blocking(stream, true))
}
