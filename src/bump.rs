struct BumpAllocator {
    heap_start: usize,
    heap_end: usize,
    next: usize,
    allocations: usize,
}

impl BumpAllocator {
    pub fn new(heap_start: usize, heap_size: usize) -> Self {
        Self {
            heap_start: heap_start,
            heap_end: heap_start + heap_size,
            next: heap_start,
            allocations: 0,
        }
    }
    pub fn alloc(&mut self, size: usize, align: usize) -> Option<usize> {
        let start = align_up(self.next, align);
        let end = start + size;
        if end > self.heap_end {
            return None;
        }
        self.next = end;
        self.allocations += 1;
        Some(start)
    }

    pub fn dealloc(&mut self) {
            self.allocations -= 1;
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
    use super::align_up;

    #[test]
    fn test_align() {
        assert_eq!(16, align_up(13, 8));
        assert_eq!(16, align_up(16, 8));
        assert_eq!(4, align_up(1, 4));
    }
}
