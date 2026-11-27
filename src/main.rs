use crate::bump::LockedBumpAllocator;

mod bump;
mod spin;
const HEAP_SIZE: usize = 1024 * 1024;
static mut HEAP: [u8; HEAP_SIZE] = [0; HEAP_SIZE];
#[global_allocator]
static ALLOC: LockedBumpAllocator = LockedBumpAllocator::new(0, 0);
fn main() {
    for i in 0.. {
        let s = String::from("hello");
        drop(s);
        if i % 10_000 == 0 {
            println!("{i}");
        }
    }
}
