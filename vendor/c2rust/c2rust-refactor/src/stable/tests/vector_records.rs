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
        "#![allow(non_camel_case_types)]\npub mod src { pub mod datastructures { pub mod vec; } pub mod commands; pub mod different; pub mod own_impl; }",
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
    let duplicate = r#"pub type Counts = i32;
pub type Count = Counts;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_vec_t { pub array: *mut ::core::ffi::c_void, pub count: Count, pub size: Count }
extern "C" { fn ecs_vec_count(v: *const ecs_vec_t) -> Count; }
pub unsafe fn original(v: *const ecs_vec_t) -> Count { ecs_vec_count(v) }
pub unsafe fn stack_local(initial: ecs_vec_t) -> Count {
    let mut local: ecs_vec_t = initial;
    ecs_vec_count(&raw mut local)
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
    assert_eq!(
        fs::read_to_string(dir.join("src/commands.rs"))?,
        merged,
        "reuse the canonical vector only when the generated layouts agree"
    );
    assert_eq!(fs::read_to_string(dir.join("src/different.rs"))?, different);
    assert_eq!(fs::read_to_string(dir.join("src/own_impl.rs"))?, own_impl);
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
