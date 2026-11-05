// Reviewed class specification: (reserved stride, span bytes, slot count).
// Explicit data, not calls to implementation geometry on the oracle side.
use super::*;
pub const CLASS_SPEC: [(usize, usize, usize); 77] = [
    (8, 256, 28), // class 0
    (16, 256, 14), // class 1
    (24, 256, 9), // class 2
    (32, 256, 7), // class 3
    (40, 256, 5), // class 4
    (48, 256, 4), // class 5
    (56, 256, 4), // class 6
    (64, 256, 3), // class 7
    (72, 256, 3), // class 8
    (80, 256, 2), // class 9
    (88, 256, 2), // class 10
    (96, 256, 2), // class 11
    (104, 256, 2), // class 12
    (112, 256, 2), // class 13
    (120, 512, 4), // class 14
    (128, 512, 3), // class 15
    (144, 512, 3), // class 16
    (160, 512, 3), // class 17
    (176, 512, 2), // class 18
    (192, 512, 2), // class 19
    (208, 512, 2), // class 20
    (224, 512, 2), // class 21
    (240, 512, 2), // class 22
    (256, 1024, 3), // class 23
    (288, 1024, 3), // class 24
    (320, 1024, 3), // class 25
    (352, 1024, 2), // class 26
    (384, 1024, 2), // class 27
    (416, 1024, 2), // class 28
    (448, 1024, 2), // class 29
    (480, 1024, 2), // class 30
    (512, 2048, 3), // class 31
    (576, 2048, 3), // class 32
    (640, 2048, 3), // class 33
    (704, 2048, 2), // class 34
    (768, 2048, 2), // class 35
    (832, 2048, 2), // class 36
    (896, 2048, 2), // class 37
    (960, 2048, 2), // class 38
    (992, 2048, 2), // class 39
    (1024, 4096, 3), // class 40
    (1152, 4096, 3), // class 41
    (1280, 4096, 3), // class 42
    (1408, 4096, 2), // class 43
    (1536, 4096, 2), // class 44
    (1664, 4096, 2), // class 45
    (1792, 4096, 2), // class 46
    (1920, 4096, 2), // class 47
    (2016, 4096, 2), // class 48
    (2048, 8192, 3), // class 49
    (2304, 8192, 3), // class 50
    (2560, 8192, 3), // class 51
    (2816, 8192, 2), // class 52
    (3072, 8192, 2), // class 53
    (3328, 8192, 2), // class 54
    (3584, 8192, 2), // class 55
    (3840, 8192, 2), // class 56
    (4064, 8192, 2), // class 57
    (4096, 16384, 3), // class 58
    (4608, 8192, 1), // class 59
    (5120, 8192, 1), // class 60
    (5632, 8192, 1), // class 61
    (6144, 8192, 1), // class 62
    (6656, 8192, 1), // class 63
    (7168, 8192, 1), // class 64
    (7680, 8192, 1), // class 65
    (8160, 8192, 1), // class 66
    (8192, 16384, 1), // class 67
    (9216, 16384, 1), // class 68
    (10240, 16384, 1), // class 69
    (11264, 16384, 1), // class 70
    (12288, 16384, 1), // class 71
    (13312, 16384, 1), // class 72
    (14336, 16384, 1), // class 73
    (15360, 16384, 1), // class 74
    (16352, 16384, 1), // class 75
    (16384, 32768, 1), // class 76
 ];

#[kani::proof]
fn all_classes_reserve_complete_slots() {
    let class = kani::any::<u8>() as usize;
    kani::assume(class < 77);
    let (width, span, capacity) = CLASS_SPEC[class];
    assert!(CLASSES == 77 && SLAB_HEADER == 32 && SLAB_RESERVED == 9 && core::mem::size_of::<usize>() == 8);
    assert!(stride(class) == width);
    assert!(span_bytes(class) == span);
    assert!(slots(class) == capacity);
    assert!(width >= 8 && width <= 16384 && capacity >= 1 && capacity <= 28);
    assert!(width % 8 == 0);
    assert!(span >= 256 && span <= 32768 && span.is_power_of_two());
    assert!(32 + capacity * width <= span);
    assert!(span < 32 + (capacity + 1) * width);
    assert!((capacity == 1) == (class >= 59));
    assert!((capacity == 28) == (class == 0));
    kani::cover!(class == 0, "all-class geometry reaches maximum 28 identities");
    kani::cover!(class == 16, "all-class geometry reaches second class group");
    kani::cover!(class == 32, "all-class geometry reaches nine-step groups");
    kani::cover!(class == 59, "all-class geometry reaches first single-slot class");
    kani::cover!(class == 76, "all-class geometry reaches largest stride");
}
