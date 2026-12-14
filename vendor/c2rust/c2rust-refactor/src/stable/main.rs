mod casts;
mod field_readers;
mod module_inputs;
mod pure_helpers;

use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet, HashSet},
    env, fs, io,
    path::{Path, PathBuf},
    process::Command,
};

type Changes = BTreeMap<PathBuf, (String, String)>;

fn run_analysis(
    crate_dir: &Path,
    work: &Path,
    round: &str,
    clippy: bool,
) -> io::Result<(HashSet<PathBuf>, Vec<u8>)> {
    let dep_info = work.join(format!("{round}.d"));
    let mut cargo = Command::new("cargo");
    cargo
        .current_dir(crate_dir)
        .env_remove("RUSTC_BOOTSTRAP")
        .env_remove("RUSTC_WRAPPER")
        .env_remove("RUSTC_WORKSPACE_WRAPPER")
        .env("CARGO_TARGET_DIR", work.join("target"))
        .args([
            "+stable",
            if clippy { "clippy" } else { "rustc" },
            "--lib",
            "--locked",
            "--message-format=json",
            "--",
        ])
        .arg(format!("--emit=dep-info={}", dep_info.display()));
    if clippy {
        cargo.args(["-A", "clippy::all", "-W", "clippy::unnecessary_cast"]);
    } else {
        cargo.args(["-W", "unused-unsafe"]);
    }
    let result = cargo.output()?;
    if !result.status.success() {
        let detail = String::from_utf8_lossy(&result.stdout)
            .lines()
            .filter_map(|line| serde_json::from_str::<Value>(line).ok())
            .filter(|item| item["message"]["level"] == "error")
            .filter_map(|item| item["message"]["rendered"].as_str().map(str::to_owned))
            .take(8)
            .collect::<Vec<_>>()
            .join("\n");
        return Err(io::Error::other(format!(
            "stable Cargo validation failed ({}): {}\n{detail}",
            result.status,
            String::from_utf8_lossy(&result.stderr),
        )));
    }

    let inputs: HashSet<_> =
        module_inputs::source_inputs(&fs::read_to_string(dep_info)?, crate_dir)?
            .into_iter()
            .collect();
    Ok((inputs, result.stdout))
}

fn analyze(crate_dir: &Path, work: &Path, round: &str) -> io::Result<Changes> {
    let (inputs, output) = run_analysis(crate_dir, work, round, false)?;
    let mut spans: BTreeMap<PathBuf, BTreeSet<(usize, usize)>> = BTreeMap::new();
    for line in String::from_utf8_lossy(&output).lines() {
        let Ok(item) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let msg = &item["message"];
        if item["reason"] != "compiler-message"
            || msg["code"]["code"] != "unused_unsafe"
            || msg["message"] != "unnecessary `unsafe` block"
        {
            continue;
        }
        let Some(locations) = msg["spans"].as_array() else {
            continue;
        };
        for span in locations {
            if span["is_primary"] != true || !span["expansion"].is_null() {
                continue;
            }
            let (Some(file), Some(start), Some(end)) = (
                span["file_name"].as_str(),
                span["byte_start"].as_u64(),
                span["byte_end"].as_u64(),
            ) else {
                continue;
            };
            let file = crate_dir.join(file);
            let Ok(file) = file.canonicalize() else {
                continue;
            };
            if inputs.contains(&file) {
                spans.entry(file).or_default().insert((
                    usize::try_from(start).map_err(io::Error::other)?,
                    usize::try_from(end).map_err(io::Error::other)?,
                ));
            }
        }
    }

    let mut changes = BTreeMap::new();
    for (file, spans) in spans {
        let source = fs::read_to_string(&file)?;
        if source.as_bytes().starts_with(&[0xEF, 0xBB, 0xBF])
            || source.as_bytes().windows(2).any(|bytes| bytes == [13, 10])
        {
            return Err(io::Error::other(format!(
                "unsupported source normalization in {}",
                file.display()
            )));
        }
        let mut edited = source.clone();
        let mut last = source.len();
        for (start, end) in spans.into_iter().rev() {
            const TOKEN: &str = "unsafe";
            let token_end = start.saturating_add(TOKEN.len());
            // Rustc may highlight just the keyword or a longer span.
            if end > source.len()
                || token_end > last
                || token_end > end
                || source.get(start..token_end) != Some(TOKEN)
                || !matches!(
                    source.as_bytes().get(token_end),
                    Some(b' ' | b'\t' | b'\r' | b'\n' | b'{' | b'/')
                )
            {
                return Err(io::Error::other(format!(
                    "unexpected compiler span {start}..{end} in {}",
                    file.display()
                )));
            }
            edited.replace_range(start..token_end, "");
            last = start;
        }
        changes.insert(file, (source, edited));
    }
    Ok(changes)
}

fn prepare(crate_dir: &Path, scratch: &Path) -> io::Result<(PathBuf, PathBuf)> {
    let crate_dir = crate_dir.canonicalize()?;
    let scratch = scratch.canonicalize()?;
    if scratch.read_dir()?.next().is_some() {
        return Err(io::Error::other(
            "refactoring requires an empty scratch directory",
        ));
    }
    Ok((crate_dir, scratch))
}

fn apply_changes(changes: &Changes, validate: impl FnOnce() -> io::Result<()>) -> io::Result<()> {
    let mut applied = Vec::new();
    let validation = (|| {
        for (path, (old, new)) in changes {
            if fs::read_to_string(path)? != *old {
                return Err(io::Error::other(format!(
                    "candidate changed: {}",
                    path.display()
                )));
            }
            applied.push((path, old));
            fs::write(path, new)?;
        }
        if !applied.is_empty() {
            // Validate the edited crate using the same stable compiler before returning.
            validate()?;
        }
        Ok(())
    })();
    if let Err(failure) = validation {
        for (path, old) in applied.into_iter().rev() {
            if let Err(rollback) = fs::write(path, old) {
                return Err(io::Error::other(format!(
                    "validation failed: {failure}; rollback failed for {}: {rollback}",
                    path.display(),
                )));
            }
        }
        return Err(failure);
    }
    Ok(())
}

fn fix_unused_unsafe(crate_dir: &Path, scratch: &Path) -> io::Result<usize> {
    let (crate_dir, scratch) = prepare(crate_dir, scratch)?;
    let changes = analyze(&crate_dir, &scratch, "before")?;
    apply_changes(&changes, || {
        analyze(&crate_dir, &scratch, "after")?;
        Ok(())
    })?;
    Ok(changes
        .values()
        .map(|(old, new)| (old.len() - new.len()) / 6)
        .sum())
}

fn main() -> io::Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [command, candidate, scratch] = args.as_slice() else {
        return Err(io::Error::other(
            "usage: c2rust-refactor-stable {fix_unused_unsafe|fix_redundant_casts|make_pure_helpers_safe|add_scalar_field_readers} CANDIDATE EMPTY_SCRATCH",
        ));
    };
    let (candidate, scratch) = (Path::new(candidate), Path::new(scratch));
    match command.to_str() {
        Some("fix_unused_unsafe") => {
            let count = fix_unused_unsafe(candidate, scratch)?;
            println!("removed {count} compiler-proven redundant unsafe blocks");
        }
        Some("fix_redundant_casts") => {
            let count = casts::fix_redundant_casts(candidate, scratch)?;
            println!("rewrote {count} compiler-proven redundant casts");
        }
        Some("make_pure_helpers_safe") => {
            let count = pure_helpers::make_safe(candidate, scratch)?;
            println!("rewrote {count} private scalar helper signatures as safe");
        }
        Some("add_scalar_field_readers") => {
            let field_readers::RefactorReport {
                count,
                resets_count: resets,
                defaults_count: defaults,
                reexports,
                reads,
                bitsets,
                query_terms,
                borrows_count: borrows,
                allocators,
                block_allocators,
                checked_counts,
                table_types,
                time_methods,
                time_reexports,
                time_entrypoints,
                poly_headers,
                entity_defaults,
                entity_descriptors,
                value_defaults,
                value_records,
            } = field_readers::add(candidate, scratch)?;
            println!("generated {count} safe scalar field readers");
            println!("generated {resets} safe scalar count resets");
            println!("generated {defaults} safe owned defaults");
            println!("re-exported {reexports} equivalent vector records");
            println!("rewrote {reads} vector field operations on typed Rust stack places");
            println!("re-exported {bitsets} equivalent bitset records");
            println!("re-exported {query_terms} equivalent pairs of query term records");
            println!("generated {borrows} safe inline record borrows");
            println!("re-exported {allocators} equivalent allocator record groups");
            println!("re-exported {block_allocators} closed block allocator subgroups");
            println!("generated {checked_counts} checked sparse lengths");
            println!("re-exported {table_types} equivalent table type records");
            println!("generated {time_methods} safe timestamp methods");
            println!("re-exported {time_reexports} equivalent time records");
            println!("rewrote {time_entrypoints} proven C timestamp exports as safe Rust entrypoints");
            println!("re-exported {poly_headers} equivalent polymorphic header pairs");
            println!("generated {entity_defaults} zero-initialized entity defaults");
            println!("re-exported {entity_descriptors} equivalent entity descriptors");
            println!("generated {value_defaults} empty dynamic value defaults");
            println!("re-exported {value_records} equivalent dynamic value records");
        }
        _ => return Err(io::Error::other("unsupported stable refactoring command")),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::PathBuf, time::SystemTime};

    struct Fixture(PathBuf);
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn removes_only_compiler_proven_unsafe_in_a_loaded_outline() -> io::Result<()> {
        let stamp = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let base = Fixture(std::env::temp_dir().join(format!("c2rust stable pass {stamp}")));
        let dir = base.0.join("candidate");
        let work = base.0.join("work");
        fs::create_dir_all(dir.join("src/nested"))?;
        fs::create_dir_all(&work)?;
        let manifest = "[package]\nname=\"fixture\"\nversion=\"0.1.0\"\nedition=\"2021\"\n";
        fs::write(dir.join("Cargo.toml"), manifest)?;
        fs::write(
            dir.join("Cargo.lock"),
            "version = 4\n\n[[package]]\nname = \"fixture\"\nversion = \"0.1.0\"\n",
        )?;
        let root = "pub mod nested { #[path = \"leaf name.rs\"] pub mod leaf; }\n";
        fs::write(dir.join("src/lib.rs"), root)?;
        let leaf_path = dir.join("src/nested/leaf name.rs");
        let before = r#"// π retains byte offsets
pub fn safe() -> u8 { unsafe /* comment */ { 4 } }
pub static mut INITIAL: u8 = unsafe { 7 };
pub fn ordinary() -> u8 { unsafe { 9 } }
pub unsafe extern "C" fn read(p: *const u8) -> u8 { unsafe { *p } }
macro_rules! example { () => { unsafe { 8 } } }
pub fn macro_call() -> u8 { example!() }
"#;
        fs::write(&leaf_path, before)?;
        assert_eq!(fix_unused_unsafe(&dir, &work)?, 3);
        assert_eq!(
            fs::read_to_string(&leaf_path)?,
            before
                .replace("unsafe /* comment */", " /* comment */")
                .replace("unsafe { 7 }", " { 7 }")
                .replace("unsafe { 9 }", " { 9 }")
        );
        assert_eq!(fs::read_to_string(dir.join("src/lib.rs"))?, root);
        Ok(())
    }
}
