use std::alloc::{GlobalAlloc, Layout, LayoutError};

use crate::{HEAP, HEAP_SIZE, bump::align_up, spin::SpinLock};

pub struct LockedFreeListAllocator {
    allocator: SpinLock<FreeListAllocator>,
}

impl LockedFreeListAllocator {
    pub const fn new() -> Self {
        Self {
            allocator: SpinLock::new(FreeListAllocator::new()),
        }
    }
}

unsafe impl GlobalAlloc for LockedFreeListAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let mut guard = self.allocator.lock();
        if !guard.initialised {
            unsafe { guard.init(&raw mut HEAP as usize, HEAP_SIZE) };
        }
        let address = guard.alloc(layout);
        match address {
            None => std::ptr::null_mut(),
            Some(val) => val as *mut u8,
        }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        let mut guard = self.allocator.lock();
        unsafe {
            guard.dealloc(ptr, layout);
        }
    }
}

struct FreeListAllocator {
    head: FreeNode,
    initialised: bool,
}

impl FreeListAllocator {
    pub const fn new() -> Self {
        Self {
            head: FreeNode::new(0),
            initialised: false,
        }
    }
    pub unsafe fn init(&mut self, addr: usize, size: usize) {
        unsafe {
            self.add_free_region(addr, size);
            self.initialised = true;
        }
    }
    unsafe fn add_free_region(&mut self, addr: usize, size: usize) {
        debug_assert!(align_up(addr, align_of::<FreeNode>()) == addr);
        debug_assert!(size >= size_of::<FreeNode>());
        let mut node = FreeNode::new(size);
        node.next = self.head.next.take();
        let node_ptr = addr as *mut FreeNode;
        unsafe {
            node_ptr.write(node);
            self.head.next = Some(&mut *node_ptr);
        }
    }
    fn find_region(&mut self, size: usize, align: usize) -> Option<(&'static mut FreeNode, usize)> {
        let mut current = &mut self.head;
        while let Some(ref mut val) = current.next {
            if let Some(start) = alloc_from_region(val, size, align) {
                let next = val.next.take();
                let found = current.next.take();
                current.next = next;
                return Some((found.unwrap(), start));
            } else {
                current = current.next.as_mut().unwrap();
            }
        }
        None
    }
    pub fn alloc(&mut self, layout: Layout) -> Option<usize> {
        let (size, align) = size_align(layout)?;
        let (region, start) = self.find_region(size, align)?;

        let end = start.checked_add(size)?;
        let leftover = region.end_address() - end;
        if leftover > 0 {
            unsafe { self.add_free_region(end, leftover) };
        }

        Some(start)
    }

    pub unsafe fn dealloc(&mut self, ptr: *mut u8, layout: Layout) {
        let Some((size, _)) = size_align(layout) else {
            return;
        };

        unsafe { self.add_free_region(ptr as usize, size) };
    }
}

struct FreeNode {
    size: usize,
    next: Option<&'static mut FreeNode>,
}

impl FreeNode {
    pub const fn new(size: usize) -> Self {
        Self {
            size: size,
            next: None,
        }
    }
    pub fn start_address(&self) -> usize {
        self as *const Self as usize
    }
    pub fn end_address(&self) -> usize {
        self as *const Self as usize + self.size
    }
}

fn alloc_from_region(region: &FreeNode, size: usize, align: usize) -> Option<usize> {
    let start = align_up(region.start_address(), align);
    let end = start.checked_add(size)?;
    if end > region.end_address() {
        return None;
    }
    let left_over = region.end_address() - end;
    if left_over > 0 && left_over < size_of::<FreeNode>() {
        return None;
    }
    Some(start)
}

fn size_align(layout: Layout) -> Option<(usize, usize)> {
    let layout = layout.align_to(align_of::<FreeNode>()).ok()?.pad_to_align();
    let size = layout.size().max(size_of::<FreeNode>());
    Some((size, layout.align()))
}
