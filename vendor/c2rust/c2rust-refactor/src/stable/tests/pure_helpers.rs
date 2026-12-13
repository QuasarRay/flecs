use std::{fs, io, path::PathBuf, process::Command, time::SystemTime};

struct Fixture(PathBuf);
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn makes_only_private_scalar_helpers_safe_without_changing_c_abi() -> io::Result<()> {
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let fixture = Fixture(std::env::temp_dir().join(format!("c2rust pure helpers {stamp}")));
    let dir = fixture.0.join("candidate");
    let scratch = fixture.0.join("scratch");
    fs::create_dir_all(dir.join("src"))?;
    fs::create_dir_all(&scratch)?;
    fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname=\"fixture\"\nversion=\"0.1.0\"\nedition=\"2021\"\n",
    )?;
    fs::write(
        dir.join("Cargo.lock"),
        "version = 4\n\n[[package]]\nname = \"fixture\"\nversion = \"0.1.0\"\n",
    )?;
    let source = dir.join("src/lib.rs");
    let before = r#"/* π on the same line */ unsafe extern "C" fn pure(c: ::core::ffi::c_char) -> bool {
    return c as i32 == '<' as i32 || c as i32 == '>' as i32;
}
pub const AS_C_CALLBACK: unsafe extern "C" fn(::core::ffi::c_char) -> bool = pure;
pub unsafe extern "C" fn exported(c: i32) -> bool { c != 0 }
#[no_mangle]
unsafe extern "C" fn attributed(c: i32) -> bool { c != 0 }
unsafe extern "C" fn pointer(p: *const u8) -> bool { *p != 0 }
unsafe extern "C" fn calls(c: i32) -> bool { exported(c) }
static mut COUNTER: i32 = 0;
unsafe extern "C" fn reads_global() -> bool { COUNTER != 0 }
"#;
    fs::write(&source, before)?;
    let output = Command::new(env!("CARGO_BIN_EXE_c2rust-refactor-stable"))
        .arg("make_pure_helpers_safe")
        .arg(&dir)
        .arg(&scratch)
        .output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout)
        .contains("rewrote 1 private scalar helper signatures as safe"));
    assert_eq!(
        fs::read_to_string(source)?,
        before.replacen("*/ unsafe extern", "*/ extern", 1)
    );
    Ok(())
}

#[test]
fn accepts_same_module_unconditional_primitive_aliases_only() -> io::Result<()> {
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let fixture = Fixture(std::env::temp_dir().join(format!("c2rust scalar aliases {stamp}")));
    let dir = fixture.0.join("candidate");
    let scratch = fixture.0.join("scratch");
    fs::create_dir_all(dir.join("src"))?;
    fs::create_dir_all(&scratch)?;
    fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname=\"fixture\"\nversion=\"0.1.0\"\nedition=\"2021\"\n",
    )?;
    fs::write(
        dir.join("Cargo.lock"),
        "version = 4\n\n[[package]]\nname = \"fixture\"\nversion = \"0.1.0\"\n",
    )?;
    let source = dir.join("src/lib.rs");
    let before = r#"pub type Socket = ::core::ffi::c_int;
type Status = bool;
unsafe extern "C" fn socket_is_valid(sock: Socket) -> Status {
    return sock >= 0 as ::core::ffi::c_int;
}
#[cfg(all())]
type Conditional = i32;
unsafe extern "C" fn conditional(x: Conditional) -> bool { x > 0 }
type LocalChain = Socket;
unsafe extern "C" fn direct_chain(x: LocalChain) -> bool { x > 0 }
type Indirect = self::Socket;
unsafe extern "C" fn indirect(x: Indirect) -> bool { x > 0 }
mod nested {
    type Socket = *const i32;
    unsafe extern "C" fn read(x: Socket) -> bool { *x > 0 }
    use super::Status;
    unsafe extern "C" fn imported() -> Status { true }
}
"#;
    fs::write(&source, before)?;
    let output = Command::new(env!("CARGO_BIN_EXE_c2rust-refactor-stable"))
        .arg("make_pure_helpers_safe")
        .arg(&dir)
        .arg(&scratch)
        .output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        fs::read_to_string(source)?,
        before
            .replacen(
                r#"unsafe extern "C" fn socket_is_valid"#,
                r#"extern "C" fn socket_is_valid"#,
                1
            )
            .replacen(
                r#"unsafe extern "C" fn direct_chain"#,
                r#"extern "C" fn direct_chain"#,
                1
            )
    );
    Ok(())
}

#[test]
fn accepts_integer_trailing_zeros_through_local_aliases() -> io::Result<()> {
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let fixture = Fixture(std::env::temp_dir().join(format!("c2rust integer intrinsics {stamp}")));
    let dir = fixture.0.join("candidate");
    let scratch = fixture.0.join("scratch");
    fs::create_dir_all(dir.join("src"))?;
    fs::create_dir_all(&scratch)?;
    fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname=\"fixture\"\nversion=\"0.1.0\"\nedition=\"2021\"\n",
    )?;
    fs::write(
        dir.join("Cargo.lock"),
        "version = 4\n\n[[package]]\nname = \"fixture\"\nversion = \"0.1.0\"\n",
    )?;
    let source = dir.join("src/lib.rs");
    let before = r#"type Base = ::core::ffi::c_ulonglong;
type Middle = Base;
type Word = Middle;
type Ret = i32;
type Count = Ret;
#[inline]
unsafe extern "C" fn low_zero_bits(v: Word) -> Count {
    (v as ::core::ffi::c_ulonglong).trailing_zeros() as i32 as Count
}
#[inline(never)]
unsafe extern "C" fn attributed_options(v: Word) -> Count {
    (v as ::core::ffi::c_ulonglong).trailing_zeros() as Count
}
unsafe extern "C" fn same_method_unproven(v: Word) -> Count {
    v.trailing_zeros() as Count
}
unsafe extern "C" fn bare_cast(v: Word) -> Count {
    (v as u64).trailing_zeros() as Count
}
unsafe extern "C" fn another_method(v: Word) -> Count {
    (v as ::core::ffi::c_ulonglong).count_ones() as Count
}
type Pointer = *const u8;
type WordPointer = Pointer;
unsafe extern "C" fn derefs(p: WordPointer) -> Count {
    ((*p) as ::core::ffi::c_ulonglong).trailing_zeros() as Count
}
"#;
    fs::write(&source, before)?;
    let output = Command::new(env!("CARGO_BIN_EXE_c2rust-refactor-stable"))
        .arg("make_pure_helpers_safe")
        .arg(&dir)
        .arg(&scratch)
        .output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        fs::read_to_string(source)?,
        before.replacen(
            r#"unsafe extern "C" fn low_zero_bits"#,
            r#"extern "C" fn low_zero_bits"#,
            1
        )
    );
    Ok(())
}

#[test]
fn accepts_exhaustive_scalar_matches_and_local_literal_constants() -> io::Result<()> {
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let fixture = Fixture(std::env::temp_dir().join(format!("c2rust branch predicates {stamp}")));
    let dir = fixture.0.join("candidate");
    let scratch = fixture.0.join("scratch");
    fs::create_dir_all(dir.join("src"))?;
    fs::create_dir_all(&scratch)?;
    fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname=\"fixture\"\nversion=\"0.1.0\"\nedition=\"2021\"\n",
    )?;
    fs::write(
        dir.join("Cargo.lock"),
        "version = 4\n\n[[package]]\nname = \"fixture\"\nversion = \"0.1.0\"\n",
    )?;
    let source = dir.join("src/lib.rs");
    let before = r#"type BaseKind = ::core::ffi::c_uint;
type Kind = BaseKind;
pub const FALSE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const TRUE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
unsafe extern "C" fn has_context(kind: Kind) -> bool {
    match kind as ::core::ffi::c_uint {
        5 | 6 | 15 => { return FALSE != 0; }
        _ => return TRUE != 0,
    };
}
unsafe extern "C" fn scalar_branch(kind: Kind) -> bool {
    if kind == 0 { return FALSE != 0; }
    return TRUE != 0;
}
static mut EXTERNAL: i32 = 0;
unsafe extern "C" fn reads_global(kind: Kind) -> bool {
    match kind { 0 => return EXTERNAL != 0, _ => return false };
}
unsafe extern "C" fn guarded(kind: Kind) -> bool {
    match kind { 0 if kind == 0 => false, _ => true }
}
#[cfg(all())]
const CONDITIONAL: i32 = 0;
unsafe extern "C" fn conditional_alias(kind: Kind) -> bool {
    match kind { 0 => CONDITIONAL == 0, _ => false }
}
unsafe extern "C" fn binds_value(kind: Kind) -> bool {
    match kind { n @ 0..=3 => n == 0, _ => false }
}
"#;
    fs::write(&source, before)?;
    let output = Command::new(env!("CARGO_BIN_EXE_c2rust-refactor-stable"))
        .arg("make_pure_helpers_safe")
        .arg(&dir)
        .arg(&scratch)
        .output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let wanted = before
        .replacen(
            r#"unsafe extern "C" fn has_context"#,
            r#"extern "C" fn has_context"#,
            1,
        )
        .replacen(
            r#"unsafe extern "C" fn scalar_branch"#,
            r#"extern "C" fn scalar_branch"#,
            1,
        );
    assert_eq!(fs::read_to_string(source)?, wanted);
    Ok(())
}

#[test]
fn accepts_total_wrapping_integer_chains_only() -> io::Result<()> {
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let fixture = Fixture(std::env::temp_dir().join(format!("c2rust wrapping arithmetic {stamp}")));
    let dir = fixture.0.join("candidate");
    let scratch = fixture.0.join("scratch");
    fs::create_dir_all(dir.join("src"))?;
    fs::create_dir_all(&scratch)?;
    fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname=\"fixture\"\nversion=\"0.1.0\"\nedition=\"2021\"\n",
    )?;
    fs::write(
        dir.join("Cargo.lock"),
        "version = 4\n\n[[package]]\nname = \"fixture\"\nversion = \"0.1.0\"\n",
    )?;
    let source = dir.join("src/lib.rs");
    let before = r#"type BaseSize = usize;
type Size = BaseSize;
type Amount = i32;
type Byte = u8;
unsafe extern "C" fn round_for_bucket(size: Amount) -> Amount {
    (size as Size).wrapping_sub(1 as Size)
        .wrapping_div(16 as ::core::ffi::c_int as Size)
        .wrapping_add(1 as Size)
        .wrapping_mul(16 as ::core::ffi::c_int as Size) as Amount
}
unsafe extern "C" fn wraps_without_panicking(size: Amount) -> Amount {
    (size as ::core::ffi::c_int).wrapping_add(1)
}
unsafe extern "C" fn variable_denominator(size: Size, n: Size) -> Size {
    (size as Size).wrapping_div(n)
}
unsafe extern "C" fn truncated_denominator(n: Byte) -> Byte {
    (n as Byte).wrapping_div(256_u16 as Byte)
}
unsafe extern "C" fn cannot_prove_other_method(size: Size) -> bool {
    (size as Size).is_power_of_two()
}
unsafe extern "C" fn narrow_shift(n: Amount) -> Amount {
    n >> 4 as ::core::ffi::c_int
}
unsafe extern "C" fn wider_shift(n: u64) -> u64 {
    n >> 8 as ::core::ffi::c_int
}
unsafe extern "C" fn variable_shift(size: Size, n: u32) -> Size {
    (size as Size).wrapping_sub(1) >> n
}
"#;
    fs::write(&source, before)?;
    let output = Command::new(env!("CARGO_BIN_EXE_c2rust-refactor-stable"))
        .arg("make_pure_helpers_safe")
        .arg(&dir)
        .arg(&scratch)
        .output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let wanted = before
        .replacen(
            r#"unsafe extern "C" fn round_for_bucket"#,
            r#"extern "C" fn round_for_bucket"#,
            1,
        )
        .replacen(
            r#"unsafe extern "C" fn wraps_without_panicking"#,
            r#"extern "C" fn wraps_without_panicking"#,
            1,
        )
        .replacen(
            r#"unsafe extern "C" fn narrow_shift"#,
            r#"extern "C" fn narrow_shift"#,
            1,
        );
    assert_eq!(fs::read_to_string(source)?, wanted);
    Ok(())
}
