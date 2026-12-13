//! Native shim emission for stable-Rust interoperable Linux SysV variadics.

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum AbiType {
    Void,
    Int,
    UInt,
    Long,
    ULong,
    LongLong,
    ULongLong,
    Float,
    Double,
    Ptr,
}

impl AbiType {
    fn c_spelling(self) -> &'static str {
        match self {
            Self::Void => "void",
            Self::Int => "int",
            Self::UInt => "unsigned int",
            Self::Long => "long",
            Self::ULong => "unsigned long",
            Self::LongLong => "long long",
            Self::ULongLong => "unsigned long long",
            Self::Float => "float",
            Self::Double => "double",
            Self::Ptr => "void *",
        }
    }
}

/// Emit an ABI-only C body. The caller must map Clang types and linkage
/// to their ABI-equivalent form before calling this generator.
pub(crate) fn emit_shim(
    symbol: &str,
    body: &str,
    result: AbiType,
    fixed: &[AbiType],
) -> Result<String, &'static str> {
    fn valid_symbol(symbol: &str) -> bool {
        let mut bytes = symbol.bytes();
        bytes
            .next()
            .is_some_and(|b| b.is_ascii_alphabetic() || b == b'_')
            && bytes.all(|b| b.is_ascii_alphanumeric() || b == b'_')
    }
    if symbol == body || !valid_symbol(symbol) || !valid_symbol(body) {
        return Err("invalid or conflicting variadic bridge symbol");
    }
    let Some(last) = fixed.last() else {
        return Err("variadic bridge requires a named parameter");
    };
    if fixed.contains(&AbiType::Void) || *last == AbiType::Float {
        return Err("unsupported fixed parameter type for native va_start");
    }

    let mut args = Vec::new();
    let mut names = Vec::new();
    for (i, ty) in fixed.iter().enumerate() {
        let name = format!("a{i}");
        args.push(format!("{} {name}", ty.c_spelling()));
        names.push(name);
    }
    let last = names.last().expect("checked nonempty");
    let args = args.join(", ");
    let will_return = if result == AbiType::Void {
        ""
    } else {
        "return value;"
    };
    let declaration = if result == AbiType::Void {
        String::new()
    } else {
        format!("{} value = ", result.c_spelling())
    };
    let ret = result.c_spelling();
    let invoke = names.join(", ");
    Ok(format!(
        r#"
#include <stdarg.h>
#if !defined(__linux__) || !defined(__x86_64__) || !defined(__LP64__)
#error "C2Rust variadic bridge requires Linux x86-64 LP64"
#endif
_Static_assert(sizeof(va_list) == 24 && _Alignof(va_list) == 8,
               "unsupported native va_list layout");
extern {ret} {body}({args}, void *cursor);
{ret} {symbol}({args}, ...) {{
    va_list cursor;
    va_start(cursor, {last});
    {declaration}{body}({invoke}, (void *)cursor);
    va_end(cursor);
    {will_return}
}}
"#
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        env, fs,
        path::{Path, PathBuf},
        process::Command,
        time::SystemTime,
    };

    fn checked(command: &mut Command) {
        let output = command.output().expect("launch compiler or fixture");
        assert!(
            output.status.success(),
            "{command:?} failed: {}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr),
        );
    }

    struct Temp(PathBuf);
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn rejects_signatures_the_shim_cannot_preserve() {
        assert!(emit_shim("symbol", "rust_body", AbiType::Void, &[]).is_err());
        assert!(emit_shim("symbol", "rust_body", AbiType::Void, &[AbiType::Float]).is_err());
        assert!(emit_shim("sym;bad", "rust_body", AbiType::Void, &[AbiType::Int]).is_err());
        assert!(emit_shim("symbol", "symbol", AbiType::Int, &[AbiType::Int]).is_err());
    }

    #[test]
    #[cfg(all(
        target_os = "linux",
        target_arch = "x86_64",
        target_pointer_width = "64"
    ))]
    fn native_shim_and_rust_cursor_preserve_register_and_stack_arguments() {
        let stamp = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let temp =
            Temp(env::temp_dir().join(format!("c2rust-varargs-{}-{stamp}", std::process::id())));
        let dir = &temp.0;
        fs::create_dir(dir).unwrap();
        let emit = emit_shim("bridge", "rust_body", AbiType::Int, &[AbiType::Ptr]).unwrap();
        fs::write(dir.join("shim.c"), emit).unwrap();
        fs::write(
            dir.join("stable_va_cursor.rs"),
            include_str!("stable_va_cursor.rs"),
        )
        .unwrap();
        fs::write(
            dir.join("callback.rs"),
            include_str!("stable_variadic_probe/callback.rs"),
        )
        .unwrap();
        fs::write(
            dir.join("check.c"),
            include_str!("stable_variadic_probe/check.c"),
        )
        .unwrap();
        let rustc = env::var_os("C2RUST_STABLE_RUSTC").unwrap_or_else(|| "rustc".into());
        let cc = env::var_os("C2RUST_TEST_CLANG").unwrap_or_else(|| "cc".into());
        checked(
            Command::new(rustc)
                .current_dir(dir)
                .env_remove("RUSTC_BOOTSTRAP")
                .args([
                    "--crate-type=staticlib",
                    "--edition=2021",
                    "-Copt-level=2",
                    "-Cpanic=abort",
                    "callback.rs",
                    "-o",
                    "callback.a",
                ]),
        );
        checked(Command::new(cc).current_dir(dir).args([
            "-std=c11",
            "-Werror",
            "-O2",
            "check.c",
            "shim.c",
            "callback.a",
            "-ldl",
            "-lpthread",
            "-lm",
            "-o",
            "probe",
        ]));
        checked(&mut Command::new(Path::new(dir).join("probe")));
    }
}
