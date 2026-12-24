//! Keeps large allocations in unlinked temporary files. The system ends the tunnel at 50 MiB of
//! footprint, which counts a process's own memory but not the pages of a file it maps.

use std::alloc::{GlobalAlloc, Layout, System};
use std::ffi::{CStr, c_char, c_int};
use std::ptr;
use std::sync::atomic::{AtomicPtr, AtomicUsize, Ordering};

const LARGE: usize = 256 << 10;
const PAGE: usize = 16 << 10;
const SLOTS: usize = 2048;
const PROBES: usize = 64;
const SPARE_DISK: u64 = 256 << 20;
/// Readable from the first unlock on: a page may come back from the file while the phone is locked.
const UNTIL_FIRST_UNLOCK: c_int = 3;

static DIRECTORY: AtomicPtr<c_char> = AtomicPtr::new(ptr::null_mut());
static MAPPED: AtomicUsize = AtomicUsize::new(0);
/// Tells a mapping from the system's memory, which takes over whenever no file can be had.
static OWNED: [AtomicUsize; SLOTS] = [const { AtomicUsize::new(0) }; SLOTS];

unsafe extern "C" {
    fn mkstemp_dprotected_np(path: *mut c_char, class: c_int, flags: c_int) -> c_int;
}

struct FileMemory;

#[global_allocator]
static ALLOCATOR: FileMemory = FileMemory;

/// Starts keeping large allocations in files under `directory`, a valid C string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flc_file_memory(directory: *const c_char) {
    let directory = unsafe { CStr::from_ptr(directory) }.to_owned();
    DIRECTORY.store(directory.into_raw(), Ordering::Release);
}

#[unsafe(no_mangle)]
pub extern "C" fn flc_file_memory_used() -> u64 {
    MAPPED.load(Ordering::Relaxed) as u64
}

fn paged(size: usize) -> usize {
    size.next_multiple_of(PAGE)
}

fn slots(address: usize) -> impl Iterator<Item = &'static AtomicUsize> {
    let first = (address / PAGE).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 32;
    (0..PROBES).map(move |step| &OWNED[(first + step) % SLOTS])
}

fn swap(address: usize, from: usize, to: usize) -> bool {
    slots(address).any(|slot| {
        slot.load(Ordering::Relaxed) == from
            && slot
                .compare_exchange(from, to, Ordering::AcqRel, Ordering::Relaxed)
                .is_ok()
    })
}

fn open(length: usize) -> Option<c_int> {
    let directory = DIRECTORY.load(Ordering::Acquire);
    if directory.is_null() {
        return None;
    }
    let mut path = [0; 1024];
    unsafe {
        let written = libc::snprintf(
            path.as_mut_ptr(),
            path.len(),
            c"%s/m.XXXXXX".as_ptr(),
            directory,
        );
        if usize::try_from(written).is_ok_and(|written| written >= path.len()) {
            return None;
        }
        let file = mkstemp_dprotected_np(path.as_mut_ptr(), UNTIL_FIRST_UNLOCK, 0);
        if file < 0 {
            return None;
        }
        libc::unlink(path.as_ptr());
        // On a full disk a write-back would lose the bytes.
        let mut disk: libc::statfs = std::mem::zeroed();
        if libc::fstatfs(file, &raw mut disk) == 0
            && disk.f_bavail.saturating_mul(u64::from(disk.f_bsize)) >= SPARE_DISK
            && libc::ftruncate(file, length as libc::off_t) == 0
        {
            return Some(file);
        }
        libc::close(file);
        None
    }
}

fn map(layout: Layout) -> Option<*mut u8> {
    if layout.size() < LARGE || layout.align() > PAGE {
        return None;
    }
    let length = paged(layout.size());
    let file = open(length)?;
    let address = unsafe {
        let access = libc::PROT_READ | libc::PROT_WRITE;
        let address = libc::mmap(ptr::null_mut(), length, access, libc::MAP_SHARED, file, 0);
        libc::close(file);
        address
    };
    if address == libc::MAP_FAILED {
        return None;
    }
    if !swap(address as usize, 0, address as usize) {
        unsafe { libc::munmap(address, length) };
        return None;
    }
    MAPPED.fetch_add(length, Ordering::Relaxed);
    Some(address.cast())
}

fn is_mapped(memory: *mut u8, layout: Layout) -> bool {
    layout.size() >= LARGE
        && slots(memory as usize).any(|slot| slot.load(Ordering::Relaxed) == memory as usize)
}

// Inlined at every allocation, these methods added 2 MB of code.
// SAFETY: every block is the system allocator's or a mapping of its own, and `OWNED` says which.
unsafe impl GlobalAlloc for FileMemory {
    #[inline(never)]
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        map(layout).unwrap_or_else(|| unsafe { System.alloc(layout) })
    }

    #[inline(never)]
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        map(layout).unwrap_or_else(|| unsafe { System.alloc_zeroed(layout) })
    }

    #[inline(never)]
    unsafe fn dealloc(&self, memory: *mut u8, layout: Layout) {
        if layout.size() >= LARGE && swap(memory as usize, memory as usize, 0) {
            let length = paged(layout.size());
            unsafe { libc::munmap(memory.cast(), length) };
            MAPPED.fetch_sub(length, Ordering::Relaxed);
        } else {
            unsafe { System.dealloc(memory, layout) };
        }
    }

    #[inline(never)]
    unsafe fn realloc(&self, memory: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        let mapped = is_mapped(memory, layout);
        let (had, wants) = (paged(layout.size()), paged(size));
        if mapped && size >= LARGE && wants <= had {
            if wants < had {
                unsafe { libc::munmap(memory.add(wants).cast(), had - wants) };
                MAPPED.fetch_sub(had - wants, Ordering::Relaxed);
            }
            return memory;
        }
        let resized = unsafe { Layout::from_size_align_unchecked(size, layout.align()) };
        let moved = match map(resized) {
            Some(moved) => moved,
            None if !mapped => return unsafe { System.realloc(memory, layout, size) },
            None => unsafe { System.alloc(resized) },
        };
        if !moved.is_null() {
            unsafe {
                ptr::copy_nonoverlapping(memory, moved, layout.size().min(size));
                self.dealloc(memory, layout);
            }
        }
        moved
    }
}
