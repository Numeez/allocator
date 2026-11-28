use std::alloc::GlobalAlloc;

use crate::{HEAP, HEAP_SIZE, spin::SpinLock};

pub struct LockedBumpAllocator {
    allocator: SpinLock<BumpAllocator>,
}

impl LockedBumpAllocator {
    pub const fn new(heap_start: usize, heap_size: usize) -> Self {
        Self {
            allocator: SpinLock::new(BumpAllocator::new(heap_start, heap_size)),
        }
    }
}

unsafe impl GlobalAlloc for LockedBumpAllocator {
    unsafe fn alloc(&self, layout: std::alloc::Layout) -> *mut u8 {
        let mut guard = self.allocator.lock();
        guard.ensure_init(&raw mut HEAP as usize, HEAP_SIZE);
        match guard.alloc(layout.size(), layout.align()) {
            None => std::ptr::null_mut(),
            Some(addr) => addr as *mut u8,
        }
    }
    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: std::alloc::Layout) {
        let mut guard = self.allocator.lock();
        guard.dealloc();
    }
}

struct BumpAllocator {
    heap_start: usize,
    heap_end: usize,
    next: usize,
    allocations: usize,
}

impl BumpAllocator {
    pub const fn new(heap_start: usize, heap_size: usize) -> Self {
        Self {
            heap_start: heap_start,
            heap_end: heap_start + heap_size,
            next: heap_start,
            allocations: 0,
        }
    }
    pub fn ensure_init(&mut self, heap_start: usize, heap_size: usize) {
        if !self.is_initialised() {
            self.heap_start = heap_start;
            self.heap_end = heap_start + heap_size;
            self.next = heap_start;
            self.allocations = 0;
        }
    }
    fn is_initialised(&self) -> bool {
        self.heap_end != 0
    }
    pub fn alloc(&mut self, size: usize, align: usize) -> Option<usize> {
        let start = align_up(self.next, align);
        let end = start.checked_add(size).unwrap();
        if end > self.heap_end {
            return None;
        }
        self.next = end;
        self.allocations += 1;
        Some(start)
    }

    pub fn dealloc(&mut self) {
        self.allocations = self.allocations.saturating_sub(1);
        if self.allocations == 0 {
            self.next = self.heap_start;
        }
    }
}

pub fn align_up(addr: usize, align: usize) -> usize {
    addr.div_ceil(align) * align
}

#[cfg(test)]
mod test {
    use crate::bump::BumpAllocator;

    use super::align_up;

    #[test]
    fn test_first_allocation() {
        let mut allocator = BumpAllocator::new(1000, 100);
        let address = allocator.alloc(8, 8);
        assert_eq!(Some(1000), address);
        let address = allocator.alloc(4, 4);
        assert_ne!(Some(1000), address);
    }

    #[test]
    fn test_failed_allocation() {
        let mut allocator = BumpAllocator::new(1000, 100);
        let address = allocator.alloc(200, 8);
        assert_eq!(None, address)
    }

    #[test]
    fn test_reset_allocation() {
        let mut allocator = BumpAllocator::new(1000, 100);
        allocator.alloc(8, 8);
        allocator.alloc(8, 8);
        allocator.dealloc();
        allocator.dealloc();
        assert_eq!(allocator.next, 1000)
    }
    #[test]
    fn test_alignment_in_allocation() {
        let mut allocator = BumpAllocator::new(1001, 100);
        let address = allocator.alloc(8, 8);
        assert_eq!(Some(1008), address)
    }

    #[test]
    fn test_align() {
        assert_eq!(16, align_up(13, 8));
        assert_eq!(16, align_up(16, 8));
        assert_eq!(4, align_up(1, 4));
    }
}
