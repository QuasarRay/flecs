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
