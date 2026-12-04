extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_ito_(
        dst_size: size_t,
        dst_signed: bool,
        lt_zero: bool,
        value: uint64_t,
        err: *const ::core::ffi::c_char,
    ) -> uint64_t;
}
pub type __uint128_t = u128;
pub type __uint8_t = u8;
pub type __int32_t = i32;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type size_t = usize;
pub type int32_t = __int32_t;
pub type uint8_t = __uint8_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type ecs_size_t = int32_t;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const flecs_signed_size_t__: ::core::ffi::c_int = false_0;
#[inline]
unsafe extern "C" fn wymum_(mut A: *mut uint64_t, mut B: *mut uint64_t) {
    let mut r: __uint128_t = *A as __uint128_t;
    r = r.wrapping_mul(*B as __uint128_t);
    *A = r as uint64_t;
    *B = (r >> 64 as ::core::ffi::c_int) as uint64_t;
}
#[inline]
unsafe extern "C" fn wymix_(mut A: uint64_t, mut B: uint64_t) -> uint64_t {
    wymum_(&raw mut A, &raw mut B);
    return A ^ B;
}
#[inline]
unsafe extern "C" fn wyr8_(mut p: *const uint8_t) -> uint64_t {
    let mut v: uint64_t = 0;
    memcpy(
        &raw mut v as *mut ::core::ffi::c_void,
        p as *const ::core::ffi::c_void,
        8 as size_t,
    );
    return v;
}
#[inline]
unsafe extern "C" fn wyr4_(mut p: *const uint8_t) -> uint64_t {
    let mut v: uint32_t = 0;
    memcpy(
        &raw mut v as *mut ::core::ffi::c_void,
        p as *const ::core::ffi::c_void,
        4 as size_t,
    );
    return v as uint64_t;
}
#[inline]
unsafe extern "C" fn wyr3_(mut p: *const uint8_t, mut k: size_t) -> uint64_t {
    return (*p.offset(0 as ::core::ffi::c_int as isize) as uint64_t) << 16 as ::core::ffi::c_int
        | (*p.offset((k >> 1 as ::core::ffi::c_int) as isize) as uint64_t)
            << 8 as ::core::ffi::c_int
        | *p.offset(k.wrapping_sub(1 as size_t) as isize) as uint64_t;
}
#[inline]
unsafe extern "C" fn wyhash(
    mut key: *const ::core::ffi::c_void,
    mut len: size_t,
    mut seed: uint64_t,
    mut secret: *const uint64_t,
) -> uint64_t {
    let mut p: *const uint8_t = key as *const uint8_t;
    seed ^= wymix_(
        seed ^ *secret.offset(0 as ::core::ffi::c_int as isize),
        *secret.offset(1 as ::core::ffi::c_int as isize),
    );
    let mut a: uint64_t = 0;
    let mut b: uint64_t = 0;
    if (len <= 16 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        if (len >= 4 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            a = wyr4_(p) << 32 as ::core::ffi::c_int
                | wyr4_(p.offset(
                    ((len >> 3 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int) as isize,
                ));
            b = wyr4_(
                p.offset(len as isize)
                    .offset(-(4 as ::core::ffi::c_int as isize)),
            ) << 32 as ::core::ffi::c_int
                | wyr4_(
                    p.offset(len as isize)
                        .offset(-(4 as ::core::ffi::c_int as isize))
                        .offset(
                            -(((len >> 3 as ::core::ffi::c_int) << 2 as ::core::ffi::c_int)
                                as isize),
                        ),
                );
        } else if (len > 0 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            a = wyr3_(p, len);
            b = 0 as uint64_t;
        } else {
            b = 0 as uint64_t;
            a = b;
        }
    } else {
        let mut i: size_t = len;
        if (i > 48 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            let mut see1: uint64_t = seed;
            let mut see2: uint64_t = seed;
            loop {
                seed = wymix_(
                    wyr8_(p) ^ *secret.offset(1 as ::core::ffi::c_int as isize),
                    wyr8_(p.offset(8 as ::core::ffi::c_int as isize)) ^ seed,
                );
                see1 = wymix_(
                    wyr8_(p.offset(16 as ::core::ffi::c_int as isize))
                        ^ *secret.offset(2 as ::core::ffi::c_int as isize),
                    wyr8_(p.offset(24 as ::core::ffi::c_int as isize)) ^ see1,
                );
                see2 = wymix_(
                    wyr8_(p.offset(32 as ::core::ffi::c_int as isize))
                        ^ *secret.offset(3 as ::core::ffi::c_int as isize),
                    wyr8_(p.offset(40 as ::core::ffi::c_int as isize)) ^ see2,
                );
                p = p.offset(48 as ::core::ffi::c_int as isize);
                i = i.wrapping_sub(48 as size_t);
                if !((i > 48 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0) {
                    break;
                }
            }
            seed ^= see1 ^ see2;
        }
        while (i > 16 as size_t) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
            seed = wymix_(
                wyr8_(p) ^ *secret.offset(1 as ::core::ffi::c_int as isize),
                wyr8_(p.offset(8 as ::core::ffi::c_int as isize)) ^ seed,
            );
            i = i.wrapping_sub(16 as size_t);
            p = p.offset(16 as ::core::ffi::c_int as isize);
        }
        a = wyr8_(
            p.offset(i as isize)
                .offset(-(16 as ::core::ffi::c_int as isize)),
        );
        b = wyr8_(
            p.offset(i as isize)
                .offset(-(8 as ::core::ffi::c_int as isize)),
        );
    }
    a ^= *secret.offset(1 as ::core::ffi::c_int as isize);
    b ^= seed;
    wymum_(&raw mut a, &raw mut b);
    return wymix_(
        a ^ *secret.offset(0 as ::core::ffi::c_int as isize) ^ len as uint64_t,
        b ^ *secret.offset(1 as ::core::ffi::c_int as isize),
    );
}
static mut wyp_: [uint64_t; 4] = [
    0xa0761d6478bd642f as ::core::ffi::c_ulonglong as uint64_t,
    0xe7037ed1a0b428db as ::core::ffi::c_ulonglong as uint64_t,
    0x8ebc6af09c88c6e3 as ::core::ffi::c_ulonglong as uint64_t,
    0x589965cc75374cc3 as ::core::ffi::c_ulonglong as uint64_t,
];
#[no_mangle]
pub unsafe extern "C" fn flecs_hash(
    mut data: *const ::core::ffi::c_void,
    mut length: ecs_size_t,
) -> uint64_t {
    return wyhash(
        data,
        flecs_ito_(
            ::core::mem::size_of::<size_t>() as size_t,
            flecs_signed_size_t__ != 0,
            length < 0 as ecs_size_t,
            length as uint64_t,
            b"illegal conversion from value (length) to type size_t\0" as *const u8
                as *const ::core::ffi::c_char,
        ) as size_t,
        0 as uint64_t,
        &raw const wyp_ as *const uint64_t,
    );
}
