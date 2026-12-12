//! Read-only file views used by Unity extraction. No writes or executable mappings.

use std::{fs::File, io, path::Path, ptr::NonNull};

pub(super) struct Map {
    ptr: NonNull<u8>,
    len: usize,
}

impl Map {
    pub(super) fn open(path: &Path) -> io::Result<Self> {
        let file = File::open(path)?;
        let len = usize::try_from(file.metadata()?.len())
            .ok()
            .filter(|&n| n <= isize::MAX as usize)
            .ok_or_else(|| io::Error::other("file is too large to map"))?;
        let ptr = if len == 0 { NonNull::dangling() } else { os::map(&file, len)? };
        Ok(Self { ptr, len })
    }

    pub(super) fn bytes(&self) -> &[u8] {
        // SAFETY: this exact read-only view belongs to self. A zero-length view uses a
        // dangling (non-null, aligned) pointer. Input game files must not change during extraction.
        unsafe { std::slice::from_raw_parts(self.ptr.as_ptr(), self.len) }
    }
}

impl Drop for Map {
    fn drop(&mut self) {
        if self.len != 0 {
            os::unmap(self.ptr, self.len);
        }
    }
}

#[cfg(unix)]
mod os {
    use super::*;
    use std::os::fd::AsRawFd;

    pub(super) fn map(file: &File, len: usize) -> io::Result<NonNull<u8>> {
        // SAFETY: file is open for reading and len is its validated nonzero size.
        let ptr = unsafe { libc::mmap(std::ptr::null_mut(), len, libc::PROT_READ, libc::MAP_PRIVATE, file.as_raw_fd(), 0) };
        if ptr == libc::MAP_FAILED {
            return Err(io::Error::last_os_error());
        }
        NonNull::new(ptr.cast()).ok_or_else(|| io::Error::other("mmap returned an empty address"))
    }

    pub(super) fn unmap(ptr: NonNull<u8>, len: usize) {
        // SAFETY: ptr and len identify the live view owned by Map, released once.
        unsafe { libc::munmap(ptr.as_ptr().cast(), len) };
    }
}

#[cfg(windows)]
mod os {
    use super::*;
    use std::{ffi::c_void, os::windows::io::AsRawHandle, ptr::null_mut};

    const PAGE_READONLY: u32 = 0x02;
    const FILE_MAP_READ: u32 = 0x04;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateFileMappingW(file: *mut c_void, attrs: *mut c_void, protect: u32, max_hi: u32, max_lo: u32, name: *const u16) -> *mut c_void;
        fn MapViewOfFile(map: *mut c_void, access: u32, off_hi: u32, off_lo: u32, bytes: usize) -> *mut c_void;
        fn UnmapViewOfFile(base: *const c_void) -> i32;
        fn CloseHandle(handle: *mut c_void) -> i32;
    }

    pub(super) fn map(file: &File, len: usize) -> io::Result<NonNull<u8>> {
        // SAFETY: a valid read-only file, no inherited or named mapping, current file size.
        let map = unsafe { CreateFileMappingW(file.as_raw_handle(), null_mut(), PAGE_READONLY, 0, 0, std::ptr::null()) };
        if map.is_null() {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: map is a live mapping handle. A successfully installed view stays valid
        // after closing the mapping handle. Capture any view error before CloseHandle.
        let ptr = unsafe { MapViewOfFile(map, FILE_MAP_READ, 0, 0, len) };
        let result = NonNull::new(ptr.cast()).ok_or_else(io::Error::last_os_error);
        unsafe { CloseHandle(map) };
        result
    }

    pub(super) fn unmap(ptr: NonNull<u8>, _len: usize) {
        // SAFETY: ptr is the base of this live view, released once.
        unsafe { UnmapViewOfFile(ptr.as_ptr().cast()) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::sync::atomic::{AtomicU64, Ordering};

    #[test]
    fn read_only_view_handles_nonempty_and_empty_files() {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "pcds-file-map-{}-{}",
            std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let mut file = File::create_new(&path).unwrap();
        assert_eq!(Map::open(&path).unwrap().bytes(), b"");
        file.write_all(b"pcds test input").unwrap();
        drop(file);
        {
            let map = Map::open(&path).unwrap();
            assert_eq!(map.bytes(), b"pcds test input");
        }
        std::fs::remove_file(path).unwrap();
    }
}
