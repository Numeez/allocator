use crate::freelist::LockedFreeListAllocator;

mod bump;
mod freelist;
mod spin;

const HEAP_SIZE: usize = 1024 * 1024;
#[repr(align(16))]
struct Heap([u8; HEAP_SIZE]);

static mut HEAP: Heap = Heap([0; HEAP_SIZE]);
#[global_allocator]
static ALLOC: LockedFreeListAllocator = LockedFreeListAllocator::new();
fn main() {
    for i in 0.. {
        let s = String::from("hello");
        drop(s);
        if i % 10_000 == 0 {
            println!("{i}");
        }
    }
}
