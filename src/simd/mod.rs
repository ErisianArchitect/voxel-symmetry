
cfg_select!{
    target_arch = "x86_64" => {
        mod x86_64;
        pub use x86_64::*;
    }
    _ => {
        mod fallback;
        pub use fallback::*;
    }
}

#[repr(C, align(16))]
#[derive(Debug, Clone, Copy)]
pub struct SimdVec3F(pub [f32; 3], pub f32);

#[repr(C, align(16))]
#[derive(Debug, Clone, Copy)]
pub struct SimdVec3I(pub [i32; 3], pub i32);

pub type Simd = cfg_select!{
    target_arch = "x86_64" => {
        ::core::arch::x86_64::__m128
    }
    _ => {
        u128
    }
};

#[repr(C, align(16))]
#[derive(Clone, Copy)]
union SimdTransmute {
    f32: [f32; 4],
    i32: [i32; 4],
    vec3f: SimdVec3F,
    vec3i: SimdVec3I,
    simd: Simd,
}
