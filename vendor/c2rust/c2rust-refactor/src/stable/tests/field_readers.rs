use std::{fs, io, path::PathBuf, process::Command, time::SystemTime};

struct Fixture(PathBuf);
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn generates_safe_scalar_field_readers_without_weakening_c_entrypoints() -> io::Result<()> {
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let fixture = Fixture(std::env::temp_dir().join(format!("c2rust field readers {stamp}")));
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
    let before = r#"pub type Signed = ::core::ffi::c_int;
pub type Count = Signed;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_vec_t {
    pub count: Count,
    pub size: Count,
    pub reserved: Count,
    pub array: *mut u8,
}

#[no_mangle]
pub unsafe extern "C" fn ecs_vec_count(v: *const ecs_vec_t) -> Count { return (*v).count; }
#[no_mangle]
pub unsafe extern "C" fn ecs_vec_size(v: *const ecs_vec_t) -> Count { (*v).size }
#[no_mangle]
pub unsafe extern "C" fn ecs_vec_reserved(v: *mut ecs_vec_t) -> Count { (*v).reserved }
#[no_mangle]
pub unsafe extern "C" fn ecs_vec_array(v: *const ecs_vec_t) -> *mut u8 { (*v).array }
#[no_mangle]
pub unsafe extern "C" fn ecs_vec_renamed(v: *const ecs_vec_t) -> Count { (*v).size }

#[repr(C)]
pub struct existing_t { pub field: Count }
impl existing_t { pub fn field(&self) -> Count { 123 } }
#[no_mangle]
pub unsafe extern "C" fn existing_field(v: *const existing_t) -> Count { (*v).field }

#[repr(C, packed)]
pub struct packed_t { pub field: Count }
#[no_mangle]
pub unsafe extern "C" fn packed_field(v: *const packed_t) -> Count { (*v).field }
"#;
    fs::write(&source, before)?;
    let tool = env!("CARGO_BIN_EXE_c2rust-refactor-stable");
    let pass = |scratch: &std::path::Path| {
        Command::new(tool)
            .arg("add_scalar_field_readers")
            .arg(&dir)
            .arg(scratch)
            .output()
    };
    let first = pass(&scratch)?;
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    assert!(
        String::from_utf8_lossy(&first.stdout).contains("generated 2 safe scalar field readers")
    );
    let expected = format!("{before}\nimpl ecs_vec_t {{\n    pub fn count(&self) -> Count {{\n        self.count\n    }}\n    pub fn size(&self) -> Count {{\n        self.size\n    }}\n}}\n");
    assert_eq!(fs::read_to_string(&source)?, expected);

    let second_scratch = fixture.0.join("second");
    fs::create_dir(&second_scratch)?;
    let second = pass(&second_scratch)?;
    assert!(
        second.status.success(),
        "{}",
        String::from_utf8_lossy(&second.stderr)
    );
    assert!(
        String::from_utf8_lossy(&second.stdout).contains("generated 0 safe scalar field readers")
    );
    assert_eq!(fs::read_to_string(&source)?, expected);

    let tests = dir.join("tests");
    fs::create_dir(&tests)?;
    fs::write(
        tests.join("consumer.rs"),
        r#"#[test]
fn same_results_through_the_safe_path() {
    let v = fixture::ecs_vec_t { count: -3, size: 1024, reserved: 0, array: std::ptr::null_mut() };
    assert_eq!((v.count(), v.size()), (-3, 1024));
    assert_eq!(unsafe { fixture::ecs_vec_count(&v) }, v.count());
    assert_eq!(unsafe { fixture::ecs_vec_size(&v) }, v.size());
}
"#,
    )?;
    let result = Command::new("cargo")
        .current_dir(&dir)
        .env_remove("RUSTC_BOOTSTRAP")
        .args([
            "+stable",
            "test",
            "--offline",
            "--locked",
            "--test",
            "consumer",
        ])
        .output()?;
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    Ok(())
}

#[test]
fn generates_borrowed_predicates_and_scalar_cast_readers_only_when_proven() -> io::Result<()> {
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let fixture = Fixture(std::env::temp_dir().join(format!("c2rust borrowed predicates {stamp}")));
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
    let before = r#"type Word = ::core::ffi::c_ulonglong;
pub type Count = i32;
const FLAG: Word = (1 as ::core::ffi::c_ulonglong) << 57 as ::core::ffi::c_int;
const FLAGS: Word = FLAG | (1 as Word);
static EXTERNAL: Word = 0;
#[repr(C)]
pub struct ecs_term_ref_t { pub id: Word, pub name: *const u8 }
#[repr(C)]
pub struct ecs_term_t { pub src: ecs_term_ref_t, pub column_count: i16 }
#[no_mangle]
pub unsafe extern "C" fn ecs_term_is_initialized(t: *const ecs_term_t) -> bool {
    return (*t).column_count != 0 || ecs_term_ref_is_set(&raw const (*t).src);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_term_ref_is_set(r: *const ecs_term_ref_t) -> bool {
    return (*r).id & !FLAGS != 0 || !(*r).name.is_null() || (*r).id & FLAG != 0;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_term_match_0(t: *const ecs_term_t) -> bool {
    return (*t).src.id & !FLAGS == 0 && (*t).src.id & FLAG != 0;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_term_column_count(t: *const ecs_term_t) -> Count {
    return (*t).column_count as Count;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_term_match_static(t: *const ecs_term_t) -> bool {
    return (*t).src.id == EXTERNAL;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_term_is_deref(t: *const ecs_term_t) -> bool {
    return *(*t).src.name == 0;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_term_ref_is_external(r: *const ecs_term_ref_t) -> bool {
    return (*r).name.offset(1).is_null();
}
#[no_mangle]
pub unsafe extern "C" fn ecs_term_is_unproven(t: *const ecs_term_t) -> bool {
    return ecs_term_ref_is_external(&raw const (*t).src);
}
"#;
    fs::write(&source, before)?;
    let output = Command::new(env!("CARGO_BIN_EXE_c2rust-refactor-stable"))
        .arg("add_scalar_field_readers")
        .arg(&dir)
        .arg(&scratch)
        .output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("generated 4 safe scalar field readers")
    );
    let expected = format!("{before}\nimpl ecs_term_ref_t {{\n    pub fn is_set(&self) -> bool {{\n        self.id & !FLAGS != 0 || !self.name.is_null() || self.id & FLAG != 0\n    }}\n}}\n\nimpl ecs_term_t {{\n    pub fn column_count(&self) -> Count {{\n        self.column_count as Count\n    }}\n    pub fn is_initialized(&self) -> bool {{\n        self.column_count != 0 || ecs_term_ref_t::is_set(&self.src)\n    }}\n    pub fn match_0(&self) -> bool {{\n        self.src.id & !FLAGS == 0 && self.src.id & FLAG != 0\n    }}\n}}\n");
    assert_eq!(fs::read_to_string(source)?, expected);

    let tests = dir.join("tests");
    fs::create_dir(&tests)?;
    fs::write(
        tests.join("consumer.rs"),
        r#"#[test]
fn uses_shared_references_and_matches_the_c_getters() {
    for case in [(0, std::ptr::null::<u8>()), (1 << 57, std::ptr::null::<u8>()), (0, std::ptr::dangling())] {
        let term = fixture::ecs_term_t {
            src: fixture::ecs_term_ref_t { id: case.0, name: case.1 },
            column_count: if case.1.is_null() { 0 } else { -12 },
        };
        assert_eq!(term.src.is_set(), unsafe { fixture::ecs_term_ref_is_set(&term.src) });
        assert_eq!(term.match_0(), unsafe { fixture::ecs_term_match_0(&term) });
        assert_eq!(term.is_initialized(), unsafe { fixture::ecs_term_is_initialized(&term) });
        assert_eq!(term.column_count(), unsafe { fixture::ecs_term_column_count(&term) });
    }
}
"#,
    )?;
    let result = Command::new("cargo")
        .current_dir(&dir)
        .env_remove("RUSTC_BOOTSTRAP")
        .args([
            "+stable",
            "test",
            "--offline",
            "--locked",
            "--test",
            "consumer",
        ])
        .output()?;
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    Ok(())
}

#[test]
fn generates_a_safe_count_reset_without_touching_other_fields() -> io::Result<()> {
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let fixture = Fixture(std::env::temp_dir().join(format!("c2rust count reset {stamp}")));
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
    let before = r#"pub type Count = i32;
#[repr(C)]
pub struct ecs_vec_t { pub array: *mut u8, pub count: Count, pub size: Count }
#[no_mangle]
pub unsafe extern "C" fn ecs_vec_clear(mut v: *mut ecs_vec_t) {
    (*v).count = 0 as ::core::ffi::c_int as Count;
}
#[repr(C)]
pub struct private_t { count: Count }
#[no_mangle]
pub unsafe extern "C" fn private_clear(v: *mut private_t) { (*v).count = 0; }
#[repr(C)]
pub struct side_effect_t { pub count: Count, pub size: Count }
#[no_mangle]
pub unsafe extern "C" fn side_effect_clear(v: *mut side_effect_t) {
    (*v).count = 0;
    (*v).size = 0;
}
#[repr(C)]
pub struct nonzero_t { pub count: Count }
#[no_mangle]
pub unsafe extern "C" fn nonzero_clear(v: *mut nonzero_t) { (*v).count = 1; }
#[repr(C)]
pub struct pointer_t { pub count: *mut u8 }
#[no_mangle]
pub unsafe extern "C" fn pointer_clear(v: *mut pointer_t) { (*v).count = 0 as *mut u8; }
#[repr(C)]
pub struct wrapped_t { pub inner: ecs_vec_t }
#[no_mangle]
pub unsafe extern "C" fn wrapped_clear(v: *mut wrapped_t) { (*v).inner.count = 0; }
#[repr(C)]
pub struct wrong_field_t { pub count: Count, pub size: Count }
#[no_mangle]
pub unsafe extern "C" fn wrong_field_clear(v: *mut wrong_field_t) { (*v).size = 0; }
#[repr(C, packed)]
pub struct packed_t { pub count: Count }
#[no_mangle]
pub unsafe extern "C" fn packed_clear(v: *mut packed_t) { (*v).count = 0; }
"#;
    fs::write(&source, before)?;
    let pass = |scratch: &std::path::Path| {
        Command::new(env!("CARGO_BIN_EXE_c2rust-refactor-stable"))
            .arg("add_scalar_field_readers")
            .arg(&dir)
            .arg(scratch)
            .output()
    };
    let first = pass(&scratch)?;
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    let expected = format!("{before}\nimpl ecs_vec_t {{\n    pub fn clear(&mut self) {{\n        self.count = 0 as ::core::ffi::c_int as Count;\n    }}\n}}\n");
    assert_eq!(
        fs::read_to_string(&source)?,
        expected,
        "generate only the safe clear without changing any C entrypoint"
    );

    let second_scratch = fixture.0.join("second");
    fs::create_dir(&second_scratch)?;
    let second = pass(&second_scratch)?;
    assert!(
        second.status.success(),
        "{}",
        String::from_utf8_lossy(&second.stderr)
    );
    assert_eq!(fs::read_to_string(&source)?, expected);

    let tests = dir.join("tests");
    fs::create_dir(&tests)?;
    fs::write(
        tests.join("consumer.rs"),
        r#"#[test]
fn same_reset_through_the_safe_path() {
    let array = &mut 1_u8 as *mut u8;
    let new = || fixture::ecs_vec_t { array, count: 7, size: 1024 };
    let (mut safe, mut c) = (new(), new());
    safe.clear();
    unsafe { fixture::ecs_vec_clear(&mut c) };
    assert_eq!((safe.array, safe.count, safe.size), (array, 0, 1024));
    assert_eq!((safe.array, safe.count, safe.size), (c.array, c.count, c.size));
}
"#,
    )?;
    let result = Command::new("cargo")
        .current_dir(&dir)
        .env_remove("RUSTC_BOOTSTRAP")
        .args([
            "+stable",
            "test",
            "--offline",
            "--locked",
            "--test",
            "consumer",
        ])
        .output()?;
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    Ok(())
}

#[test]
fn generates_owned_defaults_only_for_complete_pure_record_initializers() -> io::Result<()> {
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let fixture = Fixture(std::env::temp_dir().join(format!("c2rust full initializer {stamp}")));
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
    let before = r#"pub type Count = i32;
#[repr(C)]
pub struct ecs_bitset_t { pub data: *mut u64, pub count: Count, pub size: Count }
#[no_mangle]
pub unsafe extern "C" fn flecs_bitset_init(mut bs: *mut ecs_bitset_t) {
    (*bs).size = 0 as ::core::ffi::c_int as Count;
    (*bs).count = 0 as Count;
    (*bs).data = ::core::ptr::null_mut::<u64>();
}
#[repr(C)]
pub struct private_t { a: Count }
#[no_mangle]
pub unsafe extern "C" fn private_init(v: *mut private_t) { (*v).a = 0; }
#[repr(C)]
pub struct partial_t { pub a: Count, pub b: Count }
#[no_mangle]
pub unsafe extern "C" fn partial_init(v: *mut partial_t) { (*v).a = 0; }
#[repr(C)]
pub struct duplicate_t { pub a: Count }
#[no_mangle]
pub unsafe extern "C" fn duplicate_init(v: *mut duplicate_t) { (*v).a = 0; (*v).a = 0; }
#[repr(C)]
pub struct side_effect_t { pub a: *mut u64 }
fn alloc() -> *mut u64 { Box::into_raw(Box::new(0)) }
#[no_mangle]
pub unsafe extern "C" fn side_effect_init(v: *mut side_effect_t) { (*v).a = alloc(); }
#[repr(C, packed)]
pub struct packed_t { pub a: Count }
#[no_mangle]
pub unsafe extern "C" fn packed_init(v: *mut packed_t) { (*v).a = 0; }
#[derive(Default)]
#[repr(C)]
pub struct existing_t { pub a: Count }
#[no_mangle]
pub unsafe extern "C" fn existing_init(v: *mut existing_t) { (*v).a = 0; }
#[repr(C)]
pub struct explicit_t { pub a: Count }
impl ::std::default::Default for explicit_t {
    fn default() -> Self { Self { a: 12 } }
}
#[no_mangle]
pub unsafe extern "C" fn explicit_init(v: *mut explicit_t) { (*v).a = 0; }
"#;
    fs::write(&source, before)?;
    let pass = |scratch: &std::path::Path| {
        Command::new(env!("CARGO_BIN_EXE_c2rust-refactor-stable"))
            .arg("add_scalar_field_readers")
            .arg(&dir)
            .arg(scratch)
            .output()
    };
    let first = pass(&scratch)?;
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    let expected = format!("{before}\nimpl ::core::default::Default for ecs_bitset_t {{\n    fn default() -> Self {{\n        Self {{\n            count: 0 as Count,\n            data: ::core::ptr::null_mut::<u64>(),\n            size: 0 as ::core::ffi::c_int as Count,\n        }}\n    }}\n}}\n");
    assert_eq!(
        fs::read_to_string(&source)?,
        expected,
        "generate only the proven owned default"
    );

    let second_scratch = fixture.0.join("second");
    fs::create_dir(&second_scratch)?;
    let second = pass(&second_scratch)?;
    assert!(
        second.status.success(),
        "{}",
        String::from_utf8_lossy(&second.stderr)
    );
    assert_eq!(fs::read_to_string(&source)?, expected);

    let tests = dir.join("tests");
    fs::create_dir(&tests)?;
    fs::write(
        tests.join("consumer.rs"),
        r#"#[test]
fn owned_default_matches_the_original_initializer() {
    let safe = fixture::ecs_bitset_t::default();
    let mut slot = std::mem::MaybeUninit::uninit();
    let c = unsafe {
        // The raw initializer writes every field without reading the destination.
        fixture::flecs_bitset_init(slot.as_mut_ptr());
        slot.assume_init()
    };
    assert_eq!((safe.data, safe.count, safe.size), (std::ptr::null_mut(), 0, 0));
    assert_eq!((safe.data, safe.count, safe.size), (c.data, c.count, c.size));
}
"#,
    )?;
    let result = Command::new("cargo")
        .current_dir(&dir)
        .env_remove("RUSTC_BOOTSTRAP")
        .args([
            "+stable",
            "test",
            "--offline",
            "--locked",
            "--test",
            "consumer",
        ])
        .output()?;
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    Ok(())
}

#[test]
fn borrows_inline_table_type_without_changing_nullable_c_interface() -> io::Result<()> {
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let fixture = Fixture(std::env::temp_dir().join(format!("c2rust borrowed record {stamp}")));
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
    let before = r#"#![allow(non_camel_case_types)]
#[repr(C)]
pub struct ecs_type_t { pub count: i32 }
#[repr(C)]
pub struct ecs_table_t { pub type_0: ecs_type_t }
#[no_mangle]
pub unsafe extern "C" fn ecs_table_get_type(table: *const ecs_table_t) -> *const ecs_type_t {
    if !table.is_null() {
        return &raw const (*table).type_0;
    } else {
        return ::core::ptr::null::<ecs_type_t>();
    };
}
"#;
    let pass = |scratch: &std::path::Path| {
        Command::new(env!("CARGO_BIN_EXE_c2rust-refactor-stable"))
            .arg("add_scalar_field_readers")
            .arg(&dir)
            .arg(scratch)
            .output()
    };
    fs::write(&source, before)?;
    let first = pass(&scratch)?;
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    let after = fs::read_to_string(&source)?;
    assert!(after.starts_with(before));
    assert!(after.contains("pub fn table_type(&self) -> &ecs_type_t"));
    let again_dir = fixture.0.join("again");
    fs::create_dir(&again_dir)?;
    assert!(pass(&again_dir)?.status.success());
    assert_eq!(fs::read_to_string(&source)?, after);

    fs::create_dir(dir.join("tests"))?;
    fs::write(
        dir.join("tests/consumer.rs"),
        r#"use fixture::*;
#[test]
fn borrowed_pointer_is_the_inline_storage() {
    let table = ecs_table_t { type_0: ecs_type_t { count: 8 } };
    let get: for<'a> fn(&'a ecs_table_t) -> &'a ecs_type_t = ecs_table_t::table_type;
    assert_eq!(get(&table).count, 8);
    assert_eq!(std::ptr::from_ref(get(&table)), unsafe { ecs_table_get_type(&table) });
    assert!(unsafe { ecs_table_get_type(std::ptr::null()) }.is_null());
}
"#,
    )?;
    let result = Command::new("cargo")
        .current_dir(&dir)
        .env_remove("RUSTC_BOOTSTRAP")
        .args(["+stable", "test", "--offline", "--locked", "--test", "consumer"])
        .output()?;
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    fs::remove_dir_all(dir.join("tests"))?;

    let rejected = [
        before.replace("pub struct ecs_table_t", "#[repr(packed)]\npub struct ecs_table_t"),
        before.replace("if !table.is_null()", "if table.is_null()"),
        before.replace(
            "return &raw const (*table).type_0;",
            "return std::ptr::from_ref(&(*table).type_0).wrapping_add(1);",
        ),
        before.replace(
            "return ::core::ptr::null::<ecs_type_t>();",
            "return std::ptr::without_provenance::<ecs_type_t>(4);",
        ),
    ];
    for (i, code) in rejected.into_iter().enumerate() {
        fs::write(&source, &code)?;
        let scratch = fixture.0.join(format!("negative-{i}"));
        fs::create_dir(&scratch)?;
        let result = pass(&scratch)?;
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert_eq!(fs::read_to_string(&source)?, code);
    }
    Ok(())
}

#[test]
fn generates_checked_sparse_length_only_for_proven_one_based_count() -> io::Result<()> {
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let fixture = Fixture(std::env::temp_dir().join(format!("c2rust sparse count {stamp}")));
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
    let before = r#"#![allow(non_camel_case_types)]
pub type Count = i32;
#[repr(C)]
pub struct ecs_sparse_t { pub count: Count }
#[no_mangle]
pub unsafe extern "C" fn flecs_sparse_count(p: *const ecs_sparse_t) -> Count {
    if p.is_null() || (*p).count == 0 {
        return 0 as Count;
    }
    return (*p).count - 1 as Count;
}
"#;
    let pass = |scratch: &std::path::Path| {
        Command::new(env!("CARGO_BIN_EXE_c2rust-refactor-stable"))
            .arg("add_scalar_field_readers")
            .arg(&dir)
            .arg(scratch)
            .output()
    };
    fs::write(&source, before)?;
    let first = pass(&scratch)?;
    assert!(first.status.success(), "{}", String::from_utf8_lossy(&first.stderr));
    let after = fs::read_to_string(&source)?;
    assert!(after.starts_with(before));
    assert!(after.contains("pub fn checked_len(&self) -> ::core::option::Option<usize>"));
    let again_dir = fixture.0.join("again");
    fs::create_dir(&again_dir)?;
    assert!(pass(&again_dir)?.status.success());
    assert_eq!(fs::read_to_string(&source)?, after);

    fs::create_dir(dir.join("tests"))?;
    fs::write(
        dir.join("tests/consumer.rs"),
        r#"use fixture::*;
#[test]
fn safe_length_preserves_valid_inputs_and_checks_invalid_counts() {
    for count in [0, 1, 2, 42, i32::MAX] {
        let value = ecs_sparse_t { count };
        let original = unsafe { flecs_sparse_count(&value) };
        let expected = if count == 0 { 0 } else { count - 1 };
        assert_eq!(original, expected);
        assert_eq!(value.checked_len(), usize::try_from(original).ok());
    }
    assert_eq!(ecs_sparse_t { count: -1 }.checked_len(), None);
    assert_eq!(ecs_sparse_t { count: i32::MIN }.checked_len(), None);
    assert_eq!(unsafe { flecs_sparse_count(std::ptr::null()) }, 0);
}
"#,
    )?;
    let result = Command::new("cargo")
        .current_dir(&dir)
        .env_remove("RUSTC_BOOTSTRAP")
        .args(["+stable", "test", "--offline", "--locked", "--test", "consumer"])
        .output()?;
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
    fs::remove_dir_all(dir.join("tests"))?;
    for (i, code) in [
        before.replace("count - 1", "count - 2"),
        before.replace("p.is_null() ||", "p.is_null() &&"),
        before.replace("count == 0", "count == 1"),
        before.replace("return 0 as Count;", "return 2 as Count;"),
        before.replace("type Count = i32", "type Count = u32"),
        before.replace("pub count: Count", "count: Count"),
    ].into_iter().enumerate() {
        fs::write(&source, &code)?;
        let scratch = fixture.0.join(format!("negative-{i}"));
        fs::create_dir(&scratch)?;
        let result = pass(&scratch)?;
        assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
        assert_eq!(fs::read_to_string(&source)?, code);
    }
    Ok(())
}

#[test]
fn generates_table_count_and_capacity_after_proving_null_only_guards() -> io::Result<()> {
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let fixture = Fixture(std::env::temp_dir().join(format!("c2rust nonnull table {stamp}")));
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
    let before = r#"#![allow(non_camel_case_types)]
#[repr(C)]
pub struct ecs_data_t {
    pub count: i32,
    pub size: i32,
}
#[repr(C)]
pub struct ecs_table_t { pub data: ecs_data_t }
#[no_mangle]
pub unsafe extern "C" fn ecs_table_count(t: *const ecs_table_t) -> i32 {
    if t.is_null() {
        return -10;
    }
    'guard: {
        if !t.is_null() {
        } else {
            return -20;
        }
    };
    return (*t).data.count;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_table_size(t: *const ecs_table_t) -> i32 {
    if !t.is_null() {
    } else {
        return -30;
    }
    (*t).data.size
}
"#;
    let pass = |scratch: &std::path::Path| {
        Command::new(env!("CARGO_BIN_EXE_c2rust-refactor-stable"))
            .arg("add_scalar_field_readers")
            .arg(&dir)
            .arg(scratch)
            .output()
    };
    fs::write(&source, before)?;
    let result = pass(&scratch)?;
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
    let after = fs::read_to_string(&source)?;
    assert!(after.starts_with(before));
    assert!(after.contains("pub fn count(&self) -> i32"));
    assert!(after.contains("pub fn size(&self) -> i32"));
    assert!(after.contains("self.data.count"));
    assert!(after.contains("self.data.size"));
    let again_dir = fixture.0.join("again");
    fs::create_dir(&again_dir)?;
    assert!(pass(&again_dir)?.status.success());
    assert_eq!(fs::read_to_string(&source)?, after);

    fs::create_dir(dir.join("tests"))?;
    fs::write(
        dir.join("tests/consumer.rs"),
        r#"use fixture::*;
#[test]
fn safe_nonnull_readers_match_original() {
    let t = ecs_table_t { data: ecs_data_t { count: 8, size: 15 } };
    assert_eq!((t.count(), t.size()), (8, 15));
    assert_eq!((t.count(), t.size()), unsafe { (ecs_table_count(&t), ecs_table_size(&t)) });
    assert_eq!(unsafe { ecs_table_count(std::ptr::null()) }, -10);
    assert_eq!(unsafe { ecs_table_size(std::ptr::null()) }, -30);
}
"#,
    )?;
    let result = Command::new("cargo")
        .current_dir(&dir)
        .env_remove("RUSTC_BOOTSTRAP")
        .args(["+stable", "test", "--offline", "--locked", "--test", "consumer"])
        .output()?;
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
    fs::remove_dir_all(dir.join("tests"))?;
    for (i, code) in [
        before.replace("if t.is_null() {", "if !t.is_null() {"),
        before.replace("return (*t).data.count;", "return (*t).data.size;"),
        before.replace("return (*t).data.count;", "return (*t).data.count + 1;"),
        before.replace("    return (*t).data.count;", "    println!(\"reachable\");\n    return (*t).data.count;"),
        before.replace("        if !t.is_null() {\n        }", "        if !t.is_null() { println!(\"reachable\");\n        }"),
    ].into_iter().enumerate() {
        fs::write(&source, &code)?;
        let scratch = fixture.0.join(format!("negative-{i}"));
        fs::create_dir(&scratch)?;
        let result = pass(&scratch)?;
        assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
        let out = fs::read_to_string(&source)?;
        assert!(out.starts_with(&code));
        assert!(!out.contains("pub fn count(&self)"));
        assert!(out.contains("pub fn size(&self)"));
    }
    Ok(())
}
