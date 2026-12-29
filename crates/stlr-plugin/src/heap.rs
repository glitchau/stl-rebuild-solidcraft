//! How much memory the plugin's own data takes. SolidCraft stops a plugin that needs more than its
//! manifest asks for, and a stopped run leaves nothing. So the reading ends early when most of it is
//! taken, as it does when its time runs out (decision 423-p5.1).

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

/// What `runtime.limits.memory_mib` in the plugin's manifest asks for.
pub const LIMIT_MIB: usize = 512;
/// What the data may take before the reading ends: three quarters. The rest is for the building and
/// the check, for the gaps between what was freed, and for a list that is copied as it grows.
const FULL: usize = LIMIT_MIB * 1024 * 1024 / 4 * 3;

/// The bytes in use now. What was freed doesn't count, though the plugin never gives it back to
/// SolidCraft: the next stage uses it again.
static HELD: AtomicUsize = AtomicUsize::new(0);

/// The system's allocator, counting.
struct Counted;

// SAFETY: every call goes on to the system's allocator with what it was given.
unsafe impl GlobalAlloc for Counted {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        HELD.fetch_add(layout.size(), Relaxed);
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        HELD.fetch_add(layout.size(), Relaxed);
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        HELD.fetch_sub(layout.size(), Relaxed);
        unsafe { System.dealloc(at, layout) }
    }

    unsafe fn realloc(&self, at: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        HELD.fetch_add(size, Relaxed);
        HELD.fetch_sub(layout.size(), Relaxed);
        unsafe { System.realloc(at, layout, size) }
    }
}

#[global_allocator]
static COUNTED: Counted = Counted;

/// Whether the reading must end, so that what it found can still be built and checked.
pub fn is_full() -> bool {
    HELD.load(Relaxed) >= FULL
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_limit_is_the_manifests() {
        let manifest: serde_json::Value = serde_json::from_str(include_str!("../../../stl-rebuild/plugin.json")).unwrap_or_default();
        assert_eq!(manifest["runtime"]["limits"]["memory_mib"], LIMIT_MIB);
    }

    #[test]
    fn what_is_taken_counts_until_it_is_freed() {
        // Far more than the other tests of this process take or free meanwhile.
        const BIG: usize = 64 << 20;
        let before = HELD.load(Relaxed);
        let mut list: Vec<u8> = Vec::with_capacity(BIG);
        assert!(HELD.load(Relaxed) > before + BIG / 2);
        list.reserve_exact(2 * BIG);
        assert!(HELD.load(Relaxed) > before + BIG + BIG / 2);
        drop(list);
        assert!(HELD.load(Relaxed) < before + BIG / 2);
        assert!(!is_full());
    }
}
