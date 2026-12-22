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

// A competing replacement can briefly leave the destination pending deletion.
// Retry only the atomic rename, with the same flushed file. Persistent locks and
// ACL failures must still surface and leave the destination intact.
fn retry_replace(mut replace: impl FnMut() -> io::Result<()>) -> io::Result<()> {
    for delay_ms in [1, 2, 4, 8, 16, 32] {
        match replace() {
            Err(e) if matches!(e.raw_os_error(), Some(5 | 32 | 33)) => {
                std::thread::sleep(std::time::Duration::from_millis(delay_ms));
            }
            result => return result,
        }
    }
    replace()
}

/// Save through an exclusive, unique sibling; do not clear or truncate the target on error.
pub fn replace_file(path: &Path, bytes: &[u8], _unix_mode: u32) -> Result<(), String> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    replace_file_with_counter(path, bytes, &NEXT)
}

fn replace_file_with_counter(path: &Path, bytes: &[u8], next: &AtomicU64) -> Result<(), String> {
    let err = |e| format!("{}: {e}", path.display());
    let name = path.file_name().ok_or_else(|| format!("{}: no file name", path.display()))?;
    let to = wide(path).map_err(err)?;
    let (mut file, new, from) = (0..1000).find_map(|_| {
        let mut temp = name.to_os_string();
        temp.push(format!(".pcds-new-{}-{}", std::process::id(), next.fetch_add(1, Ordering::Relaxed)));
        let new = path.with_file_name(temp);
        let from = match wide(&new) {
            Ok(from) => from,
            Err(e) => return Some(Err(e)),
        };
        match OpenOptions::new().write(true).create_new(true).share_mode(0).open(&new) {
            Ok(file) => Some(Ok((file, new, from))),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => None,
            Err(e) => Some(Err(e)),
        }
    }).unwrap_or_else(|| Err(io::Error::new(io::ErrorKind::AlreadyExists, "no unused save staging path"))).map_err(err)?;
    let result = file.write_all(bytes).and_then(|_| file.sync_all());
    drop(file);
    let result = result.and_then(|_| retry_replace(|| {
        // SAFETY: both UTF-16 paths are NUL-terminated and live through the call.
        if unsafe { MoveFileExW(from.as_ptr(), to.as_ptr(), MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH) } == 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }));
    if let Err(e) = result {
        let _ = fs::remove_file(new);
        return Err(err(e));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Seek, SeekFrom};

    #[test]
    fn transient_replace_conflicts_are_retried_but_other_errors_are_immediate() {
        let mut errors = [5, 32, 33].into_iter();
        retry_replace(|| errors.next().map_or(Ok(()), |code| Err(io::Error::from_raw_os_error(code)))).unwrap();
        assert_eq!(errors.next(), None);
        let mut attempts = 0;
        let error = retry_replace(|| {
            attempts += 1;
            Err(io::Error::from_raw_os_error(112))
        }).unwrap_err();
        assert_eq!(attempts, 1);
        assert_eq!(error.raw_os_error(), Some(112));
    }

    #[test]
    fn existing_staging_file_is_never_overwritten() {
        let dir = std::env::temp_dir().join(format!("pcds-stage-collision-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("world.json");
        let existing = dir.join(format!("world.json.pcds-new-{}-0", std::process::id()));
        fs::write(&existing, b"previous writer").unwrap();
        replace_file_with_counter(&path, b"new save", &AtomicU64::new(0)).unwrap();
        assert_eq!(fs::read(&existing).unwrap(), b"previous writer");
        assert_eq!(fs::read(&path).unwrap(), b"new save");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_reader_denying_delete_does_not_destroy_the_last_good_save() {
        let dir = std::env::temp_dir().join(format!("pcds-save-test-{}-{:?} ä", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("world.json");
        let before = b"{\"save\":\"old\"}\n";
        let after = b"{\"save\":\"new\"}\n";
        replace_file(&path, before, 0).unwrap();
        // FILE_SHARE_READ | FILE_SHARE_WRITE, deliberately no FILE_SHARE_DELETE.
        let mut reader = OpenOptions::new().read(true).share_mode(3).open(&path).unwrap();
        let error = replace_file(&path, after, 0).unwrap_err();
        assert!(error.contains("world.json"), "{error}");
        let mut held = Vec::new();
        reader.seek(SeekFrom::Start(0)).unwrap();
        reader.read_to_end(&mut held).unwrap();
        assert_eq!(held, before);
        assert_eq!(fs::read(&path).unwrap(), before);
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        drop(reader);
        replace_file(&path, after, 0).unwrap();
        assert_eq!(fs::read(&path).unwrap(), after);
        fs::remove_dir_all(&dir).unwrap();
    }
}
