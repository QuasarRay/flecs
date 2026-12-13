use std::{fs, io, path::PathBuf, process::Command, time::SystemTime};

struct Fixture(PathBuf);

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn rewrites_only_definite_redundant_casts_in_loaded_modules() -> io::Result<()> {
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let fixture = Fixture(std::env::temp_dir().join(format!("c2rust casts {stamp}")));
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
    let root = "#[path = \"with space.rs\"] pub mod test;\n";
    fs::write(dir.join("src/lib.rs"), root)?;
    let source = dir.join("src/with space.rs");
    let before = r#"// π means byte and character offsets differ.
pub fn exact(value: usize) -> usize { /* π */ value as usize + 1 as usize }
pub fn widening(value: u8) -> usize { value as usize }
pub fn preserve_comment(value: usize) -> usize { value /* evidence */ as usize }
macro_rules! identity {($val:expr) => { $val as usize };}
pub fn macro_call(value: usize) -> usize { identity!(value) }
"#;
    fs::write(&source, before)?;
    let output = Command::new(env!("CARGO_BIN_EXE_c2rust-refactor-stable"))
        .arg("fix_redundant_casts")
        .arg(&dir)
        .arg(&scratch)
        .output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout)
        .contains("rewrote 2 compiler-proven redundant casts"));
    assert_eq!(
        fs::read_to_string(source)?,
        before.replace("value as usize + 1 as usize", "value + 1_usize")
    );
    assert_eq!(fs::read_to_string(dir.join("src/lib.rs"))?, root);
    Ok(())
}
