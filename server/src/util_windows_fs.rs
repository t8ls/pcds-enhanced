//! Native Windows primitives for the same lock/write ownership contracts as util.rs.
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Write},
    os::windows::{ffi::OsStrExt, fs::OpenOptionsExt},
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
};

/// Exclusive Windows share mode denies concurrent open/delete while the handle is held.
/// The normal save directory retains its existing Windows ACLs.
pub fn hold(path: &Path, busy: &str) -> Result<File, String> {
    let mut file = OpenOptions::new().read(true).write(true).create(true).truncate(false)
        .share_mode(0).open(path).map_err(|err| match err.raw_os_error() {
            Some(32 | 33) => format!("{busy} ({} is locked); stop it or wait for it", path.display()),
            _ => format!("{}: {err}", path.display()),
        })?;
    file.set_len(0).and_then(|_| write!(file, "{}", std::process::id()))
        .map_err(|err| format!("{}: {err}", path.display()))?;
    Ok(file)
}

const MOVEFILE_REPLACE_EXISTING: u32 = 1;
const MOVEFILE_WRITE_THROUGH: u32 = 8;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn MoveFileExW(existing: *const u16, replacement: *const u16, flags: u32) -> i32;
}

fn wide(path: &Path) -> io::Result<Vec<u16>> {
    let mut name: Vec<_> = path.as_os_str().encode_wide().collect();
    if name.contains(&0) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "path contains an embedded NUL"));
    }
    name.push(0);
    Ok(name)
}

/// Save through an exclusive, unique sibling; do not clear or truncate the target on error.
pub fn replace_file(path: &Path, bytes: &[u8], _unix_mode: u32) -> Result<(), String> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let err = |e| format!("{}: {e}", path.display());
    let name = path.file_name().ok_or_else(|| format!("{}: no file name", path.display()))?;
    let mut temp = name.to_os_string();
    temp.push(format!(".pcds-new-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    let new = path.with_file_name(temp);
    let to = wide(path).map_err(err)?;
    let from = wide(&new).map_err(err)?;
    let mut file = OpenOptions::new().write(true).create_new(true).share_mode(0).open(&new).map_err(err)?;
    let result = file.write_all(bytes).and_then(|_| file.sync_all());
    drop(file);
    let result = result.and_then(|_| {
        // SAFETY: both UTF-16 paths are NUL-terminated and live through the call.
        if unsafe { MoveFileExW(from.as_ptr(), to.as_ptr(), MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH) } == 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    });
    if let Err(e) = result {
        let _ = fs::remove_file(new);
        return Err(err(e));
    }
    Ok(())
}
