//! Compiler-proven source inputs for the stable refactoring backend.
use std::io;
use std::path::{Path, PathBuf};

/// Read the first dependency rule from rustc's dep-info, not its later
/// phony rules or environment comments. Only return real Rust files in
/// this crate; never schedule writes to an external source or symlink target.
pub fn source_inputs(dep_info: &str, crate_dir: &Path) -> io::Result<Vec<PathBuf>> {
    let bad_dep_info =
        || io::Error::new(io::ErrorKind::InvalidData, "missing rustc dependency rule");
    let rule = dep_info.lines().next().ok_or_else(bad_dep_info)?;
    let (_, inputs) = rule.split_once(": ").ok_or_else(bad_dep_info)?;
    let root = crate_dir.canonicalize()?;
    let mut files = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut buffer = String::new();
    let mut chars = inputs.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' && chars.peek() == Some(&' ') {
            chars.next();
            buffer.push(' ');
        } else if c == ' ' {
            push_input(&root, &buffer, &mut seen, &mut files)?;
            buffer.clear();
        } else {
            buffer.push(c);
        }
    }
    push_input(&root, &buffer, &mut seen, &mut files)?;
    if files.is_empty() {
        return Err(bad_dep_info());
    }
    Ok(files)
}

fn push_input(
    root: &Path,
    input: &str,
    seen: &mut std::collections::HashSet<PathBuf>,
    files: &mut Vec<PathBuf>,
) -> io::Result<()> {
    let input = Path::new(input);
    if input.extension().and_then(|ext| ext.to_str()) != Some("rs") {
        return Ok(());
    }
    let file = root.join(input).canonicalize()?;
    if file.starts_with(root) && file.is_file() && seen.insert(file.clone()) {
        files.push(file);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{env, fs, process::Command, time::SystemTime};

    #[test]
    fn stable_rustc_reports_nested_outline_modules_once() -> io::Result<()> {
        let stamp = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = env::temp_dir().join(format!(
            "c2rust module inputs {} {stamp}",
            std::process::id()
        ));
        fs::create_dir_all(dir.join("src/addons"))?;
        struct Temp(PathBuf);
        impl Drop for Temp {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }
        let _guard = Temp(dir.clone());
        fs::write(
            dir.join("lib.rs"),
            r#"
            pub mod src {
                pub mod addons {
                    pub mod alerts;
                    #[path = "more alerts.rs"]
                    pub mod extra;
                    #[cfg(any())]
                    pub mod disabled;
                }
            }
        "#,
        )?;
        fs::write(dir.join("src/addons/alerts.rs"), "pub const A: u8 = 1;")?;
        fs::write(
            dir.join("src/addons/more alerts.rs"),
            "pub const B: u8 = 2;",
        )?;
        let rustc = env::var_os("C2RUST_STABLE_RUSTC").unwrap_or_else(|| "rustc".into());
        let build = Command::new(rustc)
            .current_dir(&dir)
            .env_remove("RUSTC_BOOTSTRAP")
            .args([
                "--crate-type=lib",
                "--edition=2021",
                "--emit=dep-info=scan.d",
                "lib.rs",
            ])
            .output()?;
        assert!(
            build.status.success(),
            "{}",
            String::from_utf8_lossy(&build.stderr)
        );
        let files = source_inputs(&fs::read_to_string(dir.join("scan.d"))?, &dir)?;
        let expected = [
            "lib.rs",
            "src/addons/alerts.rs",
            "src/addons/more alerts.rs",
        ]
        .map(|name| dir.join(name).canonicalize().unwrap());
        assert_eq!(files, expected);
        let deps = "out.d: lib.rs lib.rs src/addons/alerts.rs ../outside.rs\n";
        let outside = dir
            .parent()
            .unwrap()
            .join(format!("c2rust-outside-{stamp}.rs"));
        fs::write(&outside, "struct External;")?;
        let _outside = Outside(outside.clone());
        let deps = deps.replace(
            "../outside.rs",
            &format!("../{}", outside.file_name().unwrap().to_string_lossy()),
        );
        assert_eq!(source_inputs(&deps, &dir)?, &expected[..2]);
        assert_eq!(
            source_inputs("not a rule", &dir).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        Ok(())
    }

    struct Outside(PathBuf);
    impl Drop for Outside {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.0);
        }
    }
}
