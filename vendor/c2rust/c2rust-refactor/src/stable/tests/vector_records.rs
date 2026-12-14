use std::{fs, io, path::PathBuf, process::Command, time::SystemTime};

struct Fixture(PathBuf);
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn reexports_only_equivalent_vector_records_with_their_safe_methods() -> io::Result<()> {
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let fixture = Fixture(std::env::temp_dir().join(format!("c2rust vector records {stamp}")));
    let dir = fixture.0.join("candidate");
    let scratch = fixture.0.join("scratch");
    fs::create_dir_all(dir.join("src/datastructures"))?;
    fs::create_dir_all(&scratch)?;
    fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname=\"fixture\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[lib]\npath=\"lib.rs\"\n",
    )?;
    fs::write(
        dir.join("Cargo.lock"),
        "version = 4\n\n[[package]]\nname = \"fixture\"\nversion = \"0.1.0\"\n",
    )?;
    fs::write(
        dir.join("lib.rs"),
        "#![allow(non_camel_case_types)]\nextern crate self as libc;\npub mod src { pub mod datastructures { pub mod vec; } pub mod commands; pub mod different; pub mod own_impl; pub mod shadowed; }",
    )?;
    let canonical = r#"pub type Count = i32;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_vec_t { pub array: *mut ::core::ffi::c_void, pub count: Count, pub size: Count }
#[no_mangle]
pub unsafe extern "C" fn ecs_vec_count(v: *const ecs_vec_t) -> Count { (*v).count }
#[no_mangle]
pub unsafe extern "C" fn ecs_vec_size(v: *const ecs_vec_t) -> Count { (*v).size }
#[no_mangle]
pub unsafe extern "C" fn ecs_vec_clear(v: *mut ecs_vec_t) { (*v).count = 0; }
"#;
    let duplicate = r#"use ::libc;
pub type Counts = i32;
pub type Count = Counts;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_vec_t { pub array: *mut ::core::ffi::c_void, pub count: Count, pub size: Count }
extern "C" {
    fn ecs_vec_count(v: *const ecs_vec_t) -> Count;
    fn ecs_vec_clear(v: *mut ecs_vec_t);
}
pub unsafe fn original(v: *const ecs_vec_t) -> Count { ecs_vec_count(v) }
pub unsafe fn stack_local(initial: ecs_vec_t) -> Count {
    let mut local: ecs_vec_t = initial;
    ecs_vec_count(&raw mut local)
}
pub unsafe fn nested_local(initial: ecs_vec_t) -> Count {
    if initial.size > 0 {
        let mut nested: ecs_vec_t = initial;
        ecs_vec_clear(&raw mut nested);
        return ecs_vec_count(&raw const nested);
    }
    initial.count
}
pub unsafe fn tail_clear(initial: ecs_vec_t) {
    let mut untouched: ecs_vec_t = initial;
    ecs_vec_clear(&raw mut untouched)
}
pub unsafe fn shadowed(initial: ecs_vec_t) -> Count {
    let mut local: ecs_vec_t = initial;
    { let local: ecs_vec_t = initial; let _ = ecs_vec_count(&raw const local); }
    ecs_vec_count(&raw mut local)
}
pub unsafe fn complicated(initial: ecs_vec_t) -> Count {
    let mut locals: [ecs_vec_t; 1] = [initial];
    ecs_vec_count(&raw mut locals[0])
}
pub unsafe fn local_function(initial: ecs_vec_t) -> Count {
    let mut local: ecs_vec_t = initial;
    let ecs_vec_count = |_: *const ecs_vec_t| 44;
    ecs_vec_count(&raw mut local)
}
"#;
    let different = duplicate.replace("pub size: Count", "pub size: i64");
    let own_impl =
        format!("{duplicate}\nimpl ecs_vec_t {{ pub fn custom(&self) -> bool {{ true }} }}");
    fs::write(dir.join("src/datastructures/vec.rs"), canonical)?;
    fs::write(dir.join("src/commands.rs"), duplicate)?;
    fs::write(dir.join("src/different.rs"), &different)?;
    fs::write(dir.join("src/own_impl.rs"), &own_impl)?;
    let shadowed = format!("use ::std::primitive::i64 as i32;\n{duplicate}");
    fs::write(dir.join("src/shadowed.rs"), &shadowed)?;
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
    let merged = duplicate.replace(
        "#[derive(Copy, Clone)]\n#[repr(C)]\npub struct ecs_vec_t { pub array: *mut ::core::ffi::c_void, pub count: Count, pub size: Count }",
        "pub use crate::src::datastructures::vec::ecs_vec_t;",
    ).replace(
        "pub unsafe fn stack_local(initial: ecs_vec_t) -> Count {\n    let mut local: ecs_vec_t = initial;\n    ecs_vec_count(&raw mut local)\n}",
        "pub unsafe fn stack_local(initial: ecs_vec_t) -> Count {\n    let mut local: ecs_vec_t = initial;\n    local.count\n}",
    );
    let merged = merged
        .replace("ecs_vec_clear(&raw mut nested)", "nested.count = 0")
        .replace(
            "return ecs_vec_count(&raw const nested);",
            "return nested.count;",
        );
    assert_eq!(
        fs::read_to_string(dir.join("src/commands.rs"))?,
        merged,
        "reuse the canonical vector only when the generated layouts agree"
    );
    assert_eq!(fs::read_to_string(dir.join("src/different.rs"))?, different);
    assert_eq!(fs::read_to_string(dir.join("src/own_impl.rs"))?, own_impl);
    assert_eq!(fs::read_to_string(dir.join("src/shadowed.rs"))?, shadowed);
    assert!(fs::read_to_string(dir.join("src/datastructures/vec.rs"))?.starts_with(canonical));
    let after = fixture.0.join("after");
    fs::create_dir(&after)?;
    let again = pass(&after)?;
    assert!(
        again.status.success(),
        "{}",
        String::from_utf8_lossy(&again.stderr)
    );
    assert_eq!(fs::read_to_string(dir.join("src/commands.rs"))?, merged);

    fs::create_dir(dir.join("tests"))?;
    fs::write(
        dir.join("tests/consumer.rs"),
        r#"#[test]
fn safe_methods_work_through_both_module_paths() {
    use fixture::src::{commands, datastructures::vec};
    let mut value: commands::ecs_vec_t =
        vec::ecs_vec_t { array: std::ptr::null_mut(), count: 7, size: 12 };
    assert_eq!(value.count(), 7);
    assert_eq!(unsafe { commands::original(&value) }, value.count());
    assert_eq!(unsafe { commands::stack_local(value) }, value.count());
    assert_eq!(unsafe { commands::nested_local(value) }, 0);
    unsafe { commands::tail_clear(value) };
    assert_eq!(unsafe { commands::shadowed(value) }, value.count());
    assert_eq!(unsafe { commands::complicated(value) }, value.count());
    assert_eq!(unsafe { commands::local_function(value) }, 44);
    value.clear();
    assert_eq!((value.count(), value.size()), (0, 12));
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
fn reexports_bitsets_only_when_the_owned_default_and_layout_agree() -> io::Result<()> {
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let fixture = Fixture(std::env::temp_dir().join(format!("c2rust bitset records {stamp}")));
    let dir = fixture.0.join("candidate");
    let scratch = fixture.0.join("scratch");
    fs::create_dir_all(dir.join("src/datastructures"))?;
    fs::create_dir_all(&scratch)?;
    fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname=\"fixture\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[lib]\npath=\"lib.rs\"\n",
    )?;
    fs::write(
        dir.join("Cargo.lock"),
        "version = 4\n\n[[package]]\nname = \"fixture\"\nversion = \"0.1.0\"\n",
    )?;
    fs::write(
        dir.join("lib.rs"),
        "#![allow(non_camel_case_types)]\npub mod src { pub mod datastructures { pub mod bitset; } pub mod table; pub mod different; pub mod shadowed; }",
    )?;
    let record = "#[derive(Copy, Clone)]\n#[repr(C)]\npub struct ecs_bitset_t { pub data: *mut Word, pub count: Count, pub size: Count }";
    let canonical = format!(
        "pub type Word = u64;\npub type Count = i32;\n{record}\n#[no_mangle]\npub unsafe extern \"C\" fn flecs_bitset_init(p: *mut ecs_bitset_t) {{\n    (*p).data = ::core::ptr::null_mut::<Word>();\n    (*p).count = 0;\n    (*p).size = 0;\n}}\n"
    );
    let extra = format!(
        "pub type Word = W;\npub type W = u64;\npub type Count = i32;\n{record}\npub fn length(p: &ecs_bitset_t) -> Count {{ p.count }}\n"
    );
    let different = extra.replace("pub type W = u64;", "pub type W = u32;");
    fs::write(dir.join("src/datastructures/bitset.rs"), &canonical)?;
    fs::write(dir.join("src/table.rs"), &extra)?;
    fs::write(dir.join("src/different.rs"), &different)?;
    let shadowed = format!("use ::std::primitive::u32 as u64;\n{extra}");
    fs::write(dir.join("src/shadowed.rs"), &shadowed)?;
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
    let merged = extra.replace(
        record,
        "pub use crate::src::datastructures::bitset::ecs_bitset_t;",
    );
    assert_eq!(
        fs::read_to_string(dir.join("src/table.rs"))?,
        merged,
        "reuse the canonical bitset and its generated Default only when the layouts agree"
    );
    assert_eq!(fs::read_to_string(dir.join("src/different.rs"))?, different);
    assert_eq!(fs::read_to_string(dir.join("src/shadowed.rs"))?, shadowed);
    assert!(fs::read_to_string(dir.join("src/datastructures/bitset.rs"))?.starts_with(&canonical));
    let after = fixture.0.join("after");
    fs::create_dir(&after)?;
    let again = pass(&after)?;
    assert!(
        again.status.success(),
        "{}",
        String::from_utf8_lossy(&again.stderr)
    );
    assert_eq!(fs::read_to_string(dir.join("src/table.rs"))?, merged);

    fs::create_dir(dir.join("tests"))?;
    fs::write(
        dir.join("tests/consumer.rs"),
        r#"#[test]
fn default_crosses_the_module_boundary_without_a_raw_pointer() {
    use fixture::src::{datastructures::bitset, table};
    let value: table::ecs_bitset_t = bitset::ecs_bitset_t::default();
    assert_eq!(table::length(&value), 0);
    let same = table::ecs_bitset_t::default();
    assert!(same.data.is_null());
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
fn reexports_only_equivalent_flecs_query_term_pairs() -> io::Result<()> {
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let fixture = Fixture(std::env::temp_dir().join(format!("c2rust query records {stamp}")));
    let dir = fixture.0.join("candidate");
    let scratch = fixture.0.join("scratch");
    fs::create_dir_all(dir.join("src/query"))?;
    fs::create_dir_all(&scratch)?;
    fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname=\"fixture\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[lib]\npath=\"lib.rs\"\n",
    )?;
    fs::write(
        dir.join("Cargo.lock"),
        "version = 4\n\n[[package]]\nname = \"fixture\"\nversion = \"0.1.0\"\n",
    )?;
    fs::write(
        dir.join("lib.rs"),
        "#![allow(non_camel_case_types)]\npub mod src { pub mod query { pub mod validator; } pub mod producer; pub mod mismatch; pub mod alias; pub mod local_impl; }",
    )?;
    let records = r#"#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_term_ref_t {
    pub id: Id,
    pub name: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_term_t {
    pub id: Id,
    pub src: ecs_term_ref_t,
    pub first: ecs_term_ref_t,
    pub second: ecs_term_ref_t,
    pub trav: Id,
    pub inout: i16,
    pub oper: i16,
    pub field_index: i8,
    pub flags_: u16,
}
"#;
    let canonical = format!("pub type Id = u64;\n{records}");
    let duplicate = format!("pub type Id = ActualId;\npub type ActualId = u64;\n{records}");
    let mismatch = duplicate.replace("pub oper: i16", "pub oper: u16");
    let alias = format!("#[cfg(not(windows))]\npub type u64 = u32;\n{duplicate}");
    let local_impl = format!("{duplicate}\nimpl ecs_term_ref_t {{ pub fn id(&self) -> Id {{ self.id }} }}\n");
    for (name, value) in [
        ("query/validator", &canonical),
        ("producer", &duplicate),
        ("mismatch", &mismatch),
        ("alias", &alias),
        ("local_impl", &local_impl),
    ] {
        fs::write(dir.join(format!("src/{name}.rs")), value)?;
    }
    let apply = |scratch: &std::path::Path| {
        Command::new(env!("CARGO_BIN_EXE_c2rust-refactor-stable"))
            .arg("add_scalar_field_readers")
            .arg(&dir)
            .arg(scratch)
            .output()
    };
    let first = apply(&scratch)?;
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    let merged = fs::read_to_string(dir.join("src/producer.rs"))?;
    assert!(merged.contains("pub use crate::src::query::validator::ecs_term_ref_t;"));
    assert!(merged.contains("pub use crate::src::query::validator::ecs_term_t;"));
    assert!(!merged.contains("pub struct ecs_term"));
    for (name, expected) in [
        ("query/validator", canonical),
        ("mismatch", mismatch),
        ("alias", alias),
        ("local_impl", local_impl),
    ] {
        assert_eq!(fs::read_to_string(dir.join(format!("src/{name}.rs")))?, expected);
    }
    let after = fixture.0.join("after");
    fs::create_dir(&after)?;
    let again = apply(&after)?;
    assert!(
        again.status.success(),
        "{}",
        String::from_utf8_lossy(&again.stderr)
    );
    assert_eq!(fs::read_to_string(dir.join("src/producer.rs"))?, merged);

    fs::create_dir(dir.join("tests"))?;
    fs::write(
        dir.join("tests/consumer.rs"),
        r#"#[test]
fn query_records_cross_modules_without_casts() {
    use fixture::src::{producer, query::validator};
    let first: producer::ecs_term_ref_t =
        validator::ecs_term_ref_t { id: 21, name: std::ptr::null() };
    let term: producer::ecs_term_t = validator::ecs_term_t {
        id: 42, src: first, first, second: first, trav: 0,
        inout: 0, oper: 0, field_index: 0, flags_: 0,
    };
    let term: validator::ecs_term_t = term;
    assert_eq!((term.id, term.first.id), (42, 21));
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
    Ok(())
}

#[test]
fn allocator_family_is_merged_only_as_one_closed_type_group() -> io::Result<()> {
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let fixture = Fixture(std::env::temp_dir().join(format!("c2rust allocator records {stamp}")));
    let dir = fixture.0.join("candidate");
    let scratch = fixture.0.join("scratch");
    fs::create_dir_all(dir.join("src/datastructures"))?;
    fs::create_dir_all(&scratch)?;
    fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname=\"fixture\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[lib]\npath=\"lib.rs\"\n",
    )?;
    fs::write(
        dir.join("Cargo.lock"),
        "version = 4\n\n[[package]]\nname = \"fixture\"\nversion = \"0.1.0\"\n",
    )?;
    fs::write(
        dir.join("lib.rs"),
        "#![allow(non_camel_case_types)]\npub mod src { pub mod datastructures { pub mod vec; pub mod sparse; pub mod block_allocator; } pub mod producer; pub mod mismatch; pub mod foreign_vec; }",
    )?;
    let vector = r#"#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_vec_t {
    pub array: *mut ::core::ffi::c_void,
    pub count: i32,
    pub size: i32,
}
#[no_mangle]
pub unsafe extern "C" fn ecs_vec_count(v: *const ecs_vec_t) -> i32 { (*v).count }
#[no_mangle]
pub unsafe extern "C" fn ecs_vec_size(v: *const ecs_vec_t) -> i32 { (*v).size }
#[no_mangle]
pub unsafe extern "C" fn ecs_vec_clear(v: *mut ecs_vec_t) { (*v).count = 0; }
"#;
    let group = r#"pub use crate::src::datastructures::vec::ecs_vec_t;
pub type Count = i32;
pub type MaxId = u64;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_allocator_t {
    pub chunks: ecs_block_allocator_t,
    pub sizes: ecs_sparse_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_sparse_t {
    pub dense: ecs_vec_t,
    pub pages: ecs_vec_t,
    pub size: Count,
    pub count: Count,
    pub max_id: MaxId,
    pub allocator: *mut ecs_allocator_t,
    pub page_allocator: *mut ecs_block_allocator_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_block_allocator_t {
    pub data_size: Count,
    pub chunk_size: Count,
    pub chunks_per_block: Count,
    pub block_size: Count,
    pub head: *mut ecs_block_allocator_chunk_header_t,
    pub block_head: *mut ecs_block_allocator_block_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_block_allocator_block_t {
    pub memory: *mut ::core::ffi::c_void,
    pub next: *mut ecs_block_allocator_block_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_block_allocator_chunk_header_t {
    pub next: *mut ecs_block_allocator_chunk_header_t,
}
"#;
    let mismatch = group.replace(
        "pub next: *mut ecs_block_allocator_chunk_header_t,",
        "pub next: *const ecs_block_allocator_chunk_header_t,",
    );
    let foreign_vec = group.replace(
        "pub use crate::src::datastructures::vec::ecs_vec_t;",
        "pub type ecs_vec_t = i64;",
    );
    fs::write(dir.join("src/datastructures/vec.rs"), vector)?;
    fs::write(dir.join("src/datastructures/sparse.rs"), group)?;
    fs::write(dir.join("src/producer.rs"), group)?;
    let block_offset = group.find("#[derive(Copy, Clone)]\n#[repr(C)]\npub struct ecs_block_allocator_t").unwrap();
    let closed = format!("pub type Count = i32;\n{}", &group[block_offset..]);
    fs::write(dir.join("src/datastructures/block_allocator.rs"), &closed)?;

    fs::write(dir.join("src/mismatch.rs"), &mismatch)?;
    fs::write(dir.join("src/foreign_vec.rs"), &foreign_vec)?;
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
    let merged = fs::read_to_string(dir.join("src/producer.rs"))?;
    for name in [
        "ecs_allocator_t",
        "ecs_sparse_t",
        "ecs_block_allocator_t",
        "ecs_block_allocator_block_t",
        "ecs_block_allocator_chunk_header_t",
    ] {
        assert!(merged.contains(&format!("pub use crate::src::datastructures::sparse::{name};")));
        assert!(!merged.contains(&format!("pub struct {name}")));
    }
    let block = fs::read_to_string(dir.join("src/datastructures/block_allocator.rs"))?;
    assert!(block.contains("pub use crate::src::datastructures::sparse::ecs_block_allocator_t;"));
    assert!(!block.contains("pub struct ecs_block_allocator"));
    assert_eq!(fs::read_to_string(dir.join("src/mismatch.rs"))?, mismatch);
    assert_eq!(fs::read_to_string(dir.join("src/foreign_vec.rs"))?, foreign_vec);
    assert_eq!(fs::read_to_string(dir.join("src/datastructures/sparse.rs"))?, group);
    let after = fixture.0.join("after");
    fs::create_dir(&after)?;
    let again = pass(&after)?;
    assert!(again.status.success(), "{}", String::from_utf8_lossy(&again.stderr));
    assert_eq!(fs::read_to_string(dir.join("src/producer.rs"))?, merged);

    fs::create_dir(dir.join("tests"))?;
    fs::write(
        dir.join("tests/consumer.rs"),
        r#"#[test]
fn recursive_edges_are_nominally_identical_without_casts() {
    use fixture::src::{datastructures::{block_allocator, sparse}, producer};
    let pass_sparse: fn(&sparse::ecs_sparse_t) -> &producer::ecs_sparse_t = |s| s;
    let pass_allocator: fn(*mut producer::ecs_allocator_t) -> *mut sparse::ecs_allocator_t = |a| a;
    let member: fn(&producer::ecs_sparse_t) -> *mut sparse::ecs_allocator_t = |s| s.allocator;
    let chunks: fn(&producer::ecs_allocator_t) -> &block_allocator::ecs_block_allocator_t = |a| &a.chunks;
    let _ = (pass_sparse, pass_allocator, member, chunks);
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
    Ok(())
}

#[test]
fn shares_the_borrowed_table_type_only_with_matching_c_layouts() -> io::Result<()> {
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let fixture = Fixture(std::env::temp_dir().join(format!("c2rust borrowed table records {stamp}")));
    let dir = fixture.0.join("candidate");
    let scratch = fixture.0.join("scratch");
    fs::create_dir_all(dir.join("src/storage"))?;
    fs::create_dir_all(&scratch)?;
    fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname=\"fixture\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[lib]\npath=\"lib.rs\"\n",
    )?;
    fs::write(
        dir.join("Cargo.lock"),
        "version = 4\n\n[[package]]\nname = \"fixture\"\nversion = \"0.1.0\"\n",
    )?;
    fs::write(
        dir.join("lib.rs"),
        "#![allow(non_camel_case_types)]\npub mod src { pub mod storage { pub mod table; } pub mod producer; pub mod mismatch; pub mod conditional; }",
    )?;
    let record = r#"pub type Id = u64;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_type_t {
    pub array: *mut Id,
    pub count: i32,
}
"#;
    let provider = format!(
        "{record}#[repr(C)]\npub struct ecs_table_t {{ pub type_0: ecs_type_t }}\n#[no_mangle]\npub unsafe extern \"C\" fn ecs_table_get_type(table: *const ecs_table_t) -> *const ecs_type_t {{\n    if !table.is_null() {{\n        return &raw const (*table).type_0;\n    }} else {{\n        return ::core::ptr::null::<ecs_type_t>();\n    }};\n}}\n"
    );
    let mismatch = record.replace("*mut Id", "*const Id");
    let conditional = format!("#[cfg(not(windows))]\npub type u64 = u32;\n{record}");
    fs::write(dir.join("src/storage/table.rs"), &provider)?;
    fs::write(dir.join("src/producer.rs"), record)?;
    fs::write(dir.join("src/mismatch.rs"), &mismatch)?;
    fs::write(dir.join("src/conditional.rs"), &conditional)?;
    let pass = |scratch: &std::path::Path| {
        Command::new(env!("CARGO_BIN_EXE_c2rust-refactor-stable"))
            .arg("add_scalar_field_readers")
            .arg(&dir)
            .arg(scratch)
            .output()
    };
    let first = pass(&scratch)?;
    assert!(first.status.success(), "{}", String::from_utf8_lossy(&first.stderr));
    let merged = fs::read_to_string(dir.join("src/producer.rs"))?;
    assert_eq!(merged, "pub type Id = u64;\npub use crate::src::storage::table::ecs_type_t;\n");
    assert_eq!(fs::read_to_string(dir.join("src/mismatch.rs"))?, mismatch);
    assert_eq!(fs::read_to_string(dir.join("src/conditional.rs"))?, conditional);
    assert!(fs::read_to_string(dir.join("src/storage/table.rs"))?.starts_with(&provider));
    let after = fixture.0.join("after");
    fs::create_dir(&after)?;
    let again = pass(&after)?;
    assert!(again.status.success(), "{}", String::from_utf8_lossy(&again.stderr));
    assert_eq!(fs::read_to_string(dir.join("src/producer.rs"))?, merged);

    fs::create_dir(dir.join("tests"))?;
    fs::write(
        dir.join("tests/consumer.rs"),
        r#"#[test]
fn the_borrowed_table_type_is_usable_from_either_public_path() {
    use fixture::src::{producer, storage::table};
    let value = producer::ecs_type_t { count: 8, array: std::ptr::null_mut() };
    let owner = table::ecs_table_t { type_0: value };
    let borrowed: &producer::ecs_type_t = owner.table_type();
    assert_eq!(borrowed.count, 8);
}
"#,
    )?;
    let result = Command::new("cargo")
        .current_dir(&dir)
        .env_remove("RUSTC_BOOTSTRAP")
        .args(["+stable", "test", "--offline", "--locked", "--test", "consumer"])
        .output()?;
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
    Ok(())
}

#[test]
fn shares_flecs_time_and_generates_a_pure_seconds_conversion() -> io::Result<()> {
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let fixture = Fixture(std::env::temp_dir().join(format!("c2rust time records {stamp}")));
    let dir = fixture.0.join("candidate");
    let scratch = fixture.0.join("scratch");
    fs::create_dir_all(dir.join("src"))?;
    fs::create_dir_all(&scratch)?;
    fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname=\"fixture\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[lib]\npath=\"lib.rs\"\n",
    )?;
    fs::write(
        dir.join("Cargo.lock"),
        "version = 4\n\n[[package]]\nname = \"fixture\"\nversion = \"0.1.0\"\n",
    )?;
    fs::write(
        dir.join("lib.rs"),
        "#![allow(non_camel_case_types)]\npub mod src { pub mod misc; pub mod timer; pub mod mismatch; }",
    )?;
    let record = "#[derive(Copy, Clone)]\n#[repr(C)]\npub struct ecs_time_t { pub sec: u32, pub nanosec: u32 }\n";
    let converter = r#"#[no_mangle]
pub unsafe extern "C" fn ecs_time_to_double(mut t: ecs_time_t) -> ::core::ffi::c_double {
    let mut result: ::core::ffi::c_double = 0.;
    result = t.sec as ::core::ffi::c_double;
    return result
        + t.nanosec as ::core::ffi::c_double
            / 1000000000 as ::core::ffi::c_int as ::core::ffi::c_double;
}
"#;
    let difference = r#"pub type uint32_t = u32;
#[no_mangle]
pub unsafe extern "C" fn ecs_time_sub(mut t1: ecs_time_t, mut t2: ecs_time_t) -> ecs_time_t {
    let mut result: ecs_time_t = ecs_time_t { sec: 0, nanosec: 0 };
    if t1.nanosec >= t2.nanosec {
        result.nanosec = t1.nanosec.wrapping_sub(t2.nanosec);
        result.sec = t1.sec.wrapping_sub(t2.sec);
    } else {
        result.nanosec = t1.nanosec.wrapping_sub(t2.nanosec).wrapping_add(1000000000 as uint32_t);
        result.sec = t1.sec.wrapping_sub(t2.sec).wrapping_sub(1 as uint32_t);
    }
    return result;
}
"#;
    let canonical = format!("{record}{converter}{difference}");
    let other = record.replace("u32", "Word");
    let other = format!("pub type Word = u32;\n{other}");
    let mismatch = other.replace("pub type Word = u32;", "pub type Word = i32;");
    fs::write(dir.join("src/misc.rs"), &canonical)?;
    fs::write(dir.join("src/timer.rs"), &other)?;
    fs::write(dir.join("src/mismatch.rs"), &mismatch)?;
    let pass = |scratch: &std::path::Path| {
        Command::new(env!("CARGO_BIN_EXE_c2rust-refactor-stable"))
            .arg("add_scalar_field_readers")
            .arg(&dir)
            .arg(scratch)
            .output()
    };
    let first = pass(&scratch)?;
    assert!(first.status.success(), "{}", String::from_utf8_lossy(&first.stderr));
    let after = fs::read_to_string(dir.join("src/misc.rs"))?;
    assert!(after.contains("pub extern \"C\" fn ecs_time_to_double(t: ecs_time_t)"));
    assert!(after.contains("pub extern \"C\" fn ecs_time_sub(t1: ecs_time_t, t2: ecs_time_t)"));
    assert!(after.contains("{\n    t.as_secs_f64()\n}"));
    assert!(after.contains("{\n    t1.wrapping_sub(t2)\n}"));
    assert!(after.contains("pub fn as_secs_f64(&self) -> f64"));
    assert!(after.contains("pub fn wrapping_sub(self, earlier: Self) -> Self"));
    let merged = fs::read_to_string(dir.join("src/timer.rs"))?;
    assert_eq!(merged, "pub type Word = u32;\npub use crate::src::misc::ecs_time_t;\n");
    assert_eq!(fs::read_to_string(dir.join("src/mismatch.rs"))?, mismatch);
    let next = fixture.0.join("next");
    fs::create_dir(&next)?;
    assert!(pass(&next)?.status.success());
    assert_eq!(fs::read_to_string(dir.join("src/misc.rs"))?, after);
    assert_eq!(fs::read_to_string(dir.join("src/timer.rs"))?, merged);

    fs::create_dir(dir.join("tests"))?;
    fs::write(
        dir.join("tests/consumer.rs"),
        r#"#[test]
fn conversion_agrees_bit_for_bit_with_c_at_integer_boundaries() {
    use fixture::src::{misc, timer};
    let convert: extern "C" fn(timer::ecs_time_t) -> f64 = misc::ecs_time_to_double;
    let subtract: extern "C" fn(timer::ecs_time_t, timer::ecs_time_t) -> timer::ecs_time_t =
        misc::ecs_time_sub;
    for (sec, nanosec) in [(0, 0), (3, 500_000_000), (0, 1), (u32::MAX, u32::MAX)] {
        let t = timer::ecs_time_t { sec, nanosec };
        assert_eq!(t.as_secs_f64().to_bits(), convert(t).to_bits());
    }
    for (a, b, expected) in [
        ((4, 100), (1, 200), (2, 999_999_900)),
        ((1, 3), (2, 2), (u32::MAX, 1)),
        ((0, 0), (0, u32::MAX), (u32::MAX, 1_000_000_001)),
        ((3, 5), (3, 5), (0, 0)),
    ] {
        let t1 = timer::ecs_time_t { sec: a.0, nanosec: a.1 };
        let t2 = timer::ecs_time_t { sec: b.0, nanosec: b.1 };
        let actual = t1.wrapping_sub(t2);
        let c = subtract(t1, t2);
        assert_eq!((actual.sec, actual.nanosec), expected);
        assert_eq!((c.sec, c.nanosec), expected);
    }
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
        canonical.replace("1000000000 as uint32_t", "1000 as uint32_t"),
        canonical.replace("t1.nanosec >= t2.nanosec", "t1.nanosec > t2.nanosec"),
        canonical.replace("    return result;\n}", "    println!(\"side effect\");\n    return result;\n}"),
    ].into_iter().enumerate() {
        fs::write(dir.join("src/misc.rs"), &code)?;
        let scratch = fixture.0.join(format!("subtraction-negative-{i}"));
        fs::create_dir(&scratch)?;
        assert!(pass(&scratch)?.status.success());
        let generated = fs::read_to_string(dir.join("src/misc.rs"))?;
        let original_sub = code.split("pub type uint32_t = u32;").nth(1).unwrap();
        assert!(generated.contains(original_sub));
        assert!(generated.contains("pub fn as_secs_f64"));
        assert!(!generated.contains("pub fn wrapping_sub"));
    }
    for (i, code) in [
        canonical.replace("1000000000", "1000"),
        canonical.replace("result = t.sec", "result = t.nanosec"),
        canonical.replace("    return result", "    println!(\"side effect\");\n    return result"),
    ].into_iter().enumerate() {
        fs::write(dir.join("src/misc.rs"), &code)?;
        fs::write(dir.join("src/timer.rs"), &other)?;
        let scratch = fixture.0.join(format!("negative-{i}"));
        fs::create_dir(&scratch)?;
        let result = pass(&scratch)?;
        assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
        assert_eq!(fs::read_to_string(dir.join("src/misc.rs"))?, code);
        assert_eq!(fs::read_to_string(dir.join("src/timer.rs"))?, other);
    }
    Ok(())
}

#[test]
fn shares_header_and_mixin_records_only_as_a_proven_pair() -> io::Result<()> {
    let stamp = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_nanos();
    let fixture = Fixture(std::env::temp_dir().join(format!("c2rust poly records {stamp}")));
    let dir = fixture.0.join("candidate");
    let scratch = fixture.0.join("scratch");
    fs::create_dir_all(dir.join("src"))?;
    fs::create_dir_all(&scratch)?;
    fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname=\"fixture\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[lib]\npath=\"lib.rs\"\n",
    )?;
    fs::write(dir.join("Cargo.lock"), "version = 4\n\n[[package]]\nname = \"fixture\"\nversion = \"0.1.0\"\n")?;
    fs::write(dir.join("lib.rs"), "#![allow(non_camel_case_types)]\npub mod src { pub mod poly; pub mod other; pub mod wrong_size; pub mod wrong_pointer; pub mod local_impl; }")?;
    let records = r#"#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_header_t {
    pub type_0: i32,
    pub refcount: i32,
    pub mixins: *mut ecs_mixins_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_mixins_t {
    pub type_name: *const ::core::ffi::c_char,
    pub elems: [i32; 4],
}
"#;
    let other = format!("pub type Word = i32;\n{}", records.replace("i32", "Word"));
    let wrong_size = records.replace("[i32; 4]", "[i32; 5]");
    let wrong_pointer = records.replace("*mut ecs_mixins_t", "*const ecs_mixins_t");
    let local_impl = format!("{records}impl ecs_mixins_t {{ pub fn local() {{}} }}\n");
    fs::write(dir.join("src/poly.rs"), records)?;
    fs::write(dir.join("src/other.rs"), &other)?;
    fs::write(dir.join("src/wrong_size.rs"), &wrong_size)?;
    fs::write(dir.join("src/wrong_pointer.rs"), &wrong_pointer)?;
    fs::write(dir.join("src/local_impl.rs"), &local_impl)?;
    let pass = |scratch: &std::path::Path| {
        Command::new(env!("CARGO_BIN_EXE_c2rust-refactor-stable"))
            .arg("add_scalar_field_readers").arg(&dir).arg(scratch).output()
    };
    let result = pass(&scratch)?;
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
    let merged = fs::read_to_string(dir.join("src/other.rs"))?;
    assert_eq!(merged, "pub type Word = i32;\npub use crate::src::poly::ecs_header_t;\npub use crate::src::poly::ecs_mixins_t;\n");
    assert_eq!(fs::read_to_string(dir.join("src/poly.rs"))?, records);
    assert_eq!(fs::read_to_string(dir.join("src/wrong_size.rs"))?, wrong_size);
    assert_eq!(fs::read_to_string(dir.join("src/wrong_pointer.rs"))?, wrong_pointer);
    assert_eq!(fs::read_to_string(dir.join("src/local_impl.rs"))?, local_impl);
    let next = fixture.0.join("next");
    fs::create_dir(&next)?;
    assert!(pass(&next)?.status.success());
    assert_eq!(fs::read_to_string(dir.join("src/other.rs"))?, merged);
    fs::create_dir(dir.join("tests"))?;
    fs::write(dir.join("tests/consumer.rs"), r#"#[test]
fn header_sees_the_same_mixin_type_on_both_paths() {
    use fixture::src::{other, poly};
    let mut m = poly::ecs_mixins_t { type_name: std::ptr::null(), elems: [1, 2, 3, 4] };
    let h = other::ecs_header_t { type_0: 1, refcount: 2, mixins: &mut m };
    let _: &poly::ecs_header_t = &h;
    let _: *mut other::ecs_mixins_t = h.mixins;
}
"#)?;
    let result = Command::new("cargo").current_dir(&dir).env_remove("RUSTC_BOOTSTRAP")
        .args(["+stable", "test", "--offline", "--locked", "--test", "consumer"]).output()?;
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
    Ok(())
}

#[test]
fn shares_entity_descriptors_with_the_c_zero_initializer_only_for_exact_layouts() -> io::Result<()> {
    let stamp = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_nanos();
    let fixture = Fixture(std::env::temp_dir().join(format!("c2rust entity descriptor {stamp}")));
    let dir = fixture.0.join("candidate");
    let scratch = fixture.0.join("scratch");
    fs::create_dir_all(dir.join("src"))?;
    fs::create_dir_all(&scratch)?;
    fs::write(dir.join("Cargo.toml"), "[package]\nname=\"fixture\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[lib]\npath=\"lib.rs\"\n")?;
    fs::write(dir.join("Cargo.lock"), "version = 4\n\n[[package]]\nname = \"fixture\"\nversion = \"0.1.0\"\n")?;
    fs::write(dir.join("lib.rs"), "#![allow(non_camel_case_types)]\npub mod src { pub mod entity; pub mod other; pub mod wrong_type; pub mod wrong_order; pub mod local_impl; }")?;
    let record = r#"#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_entity_desc_t {
    pub _canary: i32,
    pub id: u64,
    pub parent: u64,
    pub name: *const ::core::ffi::c_char,
    pub sep: *const ::core::ffi::c_char,
    pub root_sep: *const ::core::ffi::c_char,
    pub symbol: *const ::core::ffi::c_char,
    pub use_low_id: bool,
}
"#;
    let other = format!("pub type EntityId = u64;\n{}", record.replace("u64", "EntityId"));
    let wrong_type = record.replace("pub parent: u64", "pub parent: i64");
    let wrong_order = record.replace("    pub id: u64,\n    pub parent: u64,", "    pub parent: u64,\n    pub id: u64,");
    let local_impl = format!("{record}impl ecs_entity_desc_t {{ pub fn custom() {{}} }}\n");
    fs::write(dir.join("src/entity.rs"), record)?;
    fs::write(dir.join("src/other.rs"), &other)?;
    fs::write(dir.join("src/wrong_type.rs"), &wrong_type)?;
    fs::write(dir.join("src/wrong_order.rs"), &wrong_order)?;
    fs::write(dir.join("src/local_impl.rs"), &local_impl)?;
    let pass = |scratch: &std::path::Path| {
        Command::new(env!("CARGO_BIN_EXE_c2rust-refactor-stable"))
            .arg("add_scalar_field_readers").arg(&dir).arg(scratch).output()
    };
    let result = pass(&scratch)?;
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
    let canonical = fs::read_to_string(dir.join("src/entity.rs"))?;
    assert_eq!(canonical, record.replace("derive(Copy, Clone)", "derive(Copy, Clone, Default)"));
    let merged = fs::read_to_string(dir.join("src/other.rs"))?;
    assert_eq!(merged, "pub type EntityId = u64;\npub use crate::src::entity::ecs_entity_desc_t;\n");
    assert_eq!(fs::read_to_string(dir.join("src/wrong_type.rs"))?, wrong_type);
    assert_eq!(fs::read_to_string(dir.join("src/wrong_order.rs"))?, wrong_order);
    assert_eq!(fs::read_to_string(dir.join("src/local_impl.rs"))?, local_impl);
    let next = fixture.0.join("next");
    fs::create_dir(&next)?;
    assert!(pass(&next)?.status.success());
    assert_eq!(fs::read_to_string(dir.join("src/entity.rs"))?, canonical);
    assert_eq!(fs::read_to_string(dir.join("src/other.rs"))?, merged);
    fs::create_dir(dir.join("tests"))?;
    fs::write(dir.join("tests/consumer.rs"), r#"#[test]
fn default_has_the_c_initializer_values() {
    use fixture::src::{entity, other};
    let d: other::ecs_entity_desc_t = entity::ecs_entity_desc_t::default();
    assert_eq!((d._canary, d.id, d.parent), (0, 0, 0));
    assert!(!d.use_low_id);
    assert!([d.name, d.sep, d.root_sep, d.symbol].iter().all(|p| p.is_null()));
}
"#)?;
    let result = Command::new("cargo").current_dir(&dir).env_remove("RUSTC_BOOTSTRAP")
        .args(["+stable", "test", "--offline", "--locked", "--test", "consumer"]).output()?;
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
    Ok(())
}

#[test]
fn shares_opaque_flecs_values_without_reading_the_pointer() -> io::Result<()> {
    let stamp = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_nanos();
    let fixture = Fixture(std::env::temp_dir().join(format!("c2rust dynamic value {stamp}")));
    let dir = fixture.0.join("candidate");
    let scratch = fixture.0.join("scratch");
    fs::create_dir_all(dir.join("src"))?;
    fs::create_dir_all(&scratch)?;
    fs::write(dir.join("Cargo.toml"), "[package]\nname=\"fixture\"\nversion=\"0.1.0\"\nedition=\"2021\"\n[lib]\npath=\"lib.rs\"\n")?;
    fs::write(dir.join("Cargo.lock"), "version = 4\n\n[[package]]\nname = \"fixture\"\nversion = \"0.1.0\"\n")?;
    fs::write(dir.join("lib.rs"), "#![allow(non_camel_case_types)]\npub mod src { pub mod entity; pub mod meta; pub mod constptr; pub mod nonvoid; }")?;
    let record = "#[derive(Copy, Clone)]\n#[repr(C)]\npub struct ecs_value_t { pub type_0: u64, pub ptr: *mut ::core::ffi::c_void }\n";
    let common = format!("pub type EntityId = u64;\n{}", record.replace("u64", "EntityId"));
    let constptr = record.replace("*mut", "*const");
    let nonvoid = record.replace("c_void", "c_char");
    fs::write(dir.join("src/entity.rs"), record)?;
    fs::write(dir.join("src/meta.rs"), &common)?;
    fs::write(dir.join("src/constptr.rs"), &constptr)?;
    fs::write(dir.join("src/nonvoid.rs"), &nonvoid)?;
    let pass = |scratch: &std::path::Path| Command::new(env!("CARGO_BIN_EXE_c2rust-refactor-stable"))
        .arg("add_scalar_field_readers").arg(&dir).arg(scratch).output();
    let result = pass(&scratch)?;
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
    let canonical = fs::read_to_string(dir.join("src/entity.rs"))?;
    assert_eq!(canonical, record.replace("derive(Copy, Clone)", "derive(Copy, Clone, Default)"));
    let merged = fs::read_to_string(dir.join("src/meta.rs"))?;
    assert_eq!(merged, "pub type EntityId = u64;\npub use crate::src::entity::ecs_value_t;\n");
    assert_eq!(fs::read_to_string(dir.join("src/constptr.rs"))?, constptr);
    assert_eq!(fs::read_to_string(dir.join("src/nonvoid.rs"))?, nonvoid);
    let next = fixture.0.join("next");
    fs::create_dir(&next)?;
    assert!(pass(&next)?.status.success());
    assert_eq!(fs::read_to_string(dir.join("src/entity.rs"))?, canonical);
    assert_eq!(fs::read_to_string(dir.join("src/meta.rs"))?, merged);
    fs::create_dir(dir.join("tests"))?;
    fs::write(dir.join("tests/consumer.rs"), r#"#[test]
fn the_shared_default_is_empty() {
    use fixture::src::{entity, meta};
    let value: meta::ecs_value_t = entity::ecs_value_t::default();
    assert_eq!(value.type_0, 0);
    assert!(value.ptr.is_null());
}
"#)?;
    let result = Command::new("cargo").current_dir(&dir).env_remove("RUSTC_BOOTSTRAP")
        .args(["+stable", "test", "--offline", "--locked", "--test", "consumer"]).output()?;
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
    Ok(())
}
