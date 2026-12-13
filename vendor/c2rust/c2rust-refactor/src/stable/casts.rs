use super::{apply_changes, prepare, run_analysis, Changes};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    path::{Path, PathBuf},
};

#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Edit {
    start: usize,
    end: usize,
    original: String,
    replacement: String,
}

fn single_edit(span: &Value) -> Option<(&str, Edit)> {
    if span["suggestion_applicability"] != "MachineApplicable" || !span["expansion"].is_null() {
        return None;
    }
    // Require a single displayed line and an exact match to the compiler's
    // excerpt. Display columns count characters, whereas the edit uses bytes.
    let [line] = span["text"].as_array()?.as_slice() else {
        return None;
    };
    let start = usize::try_from(line["highlight_start"].as_u64()?.checked_sub(1)?).ok()?;
    let end = usize::try_from(line["highlight_end"].as_u64()?.checked_sub(1)?).ok()?;
    let len = end.checked_sub(start)?;
    if len == 0 {
        return None;
    }
    let original: String = line["text"]
        .as_str()?
        .chars()
        .skip(start)
        .take(len)
        .collect();
    let replacement = span["suggested_replacement"].as_str()?;
    // Do not lose an attached explanation even if Clippy can rewrite the cast.
    if original.contains("/*") || original.contains("//") || replacement.contains('\n') {
        return None;
    }
    Some((
        span["file_name"].as_str()?,
        Edit {
            start: usize::try_from(span["byte_start"].as_u64()?).ok()?,
            end: usize::try_from(span["byte_end"].as_u64()?).ok()?,
            original,
            replacement: replacement.to_owned(),
        },
    ))
}

fn apply_file_edits(source: &str, edits: BTreeSet<Edit>) -> io::Result<(String, usize)> {
    if source.starts_with('\u{feff}') || source.contains("\r\n") {
        return Err(io::Error::other("unsupported source normalization"));
    }
    let mut result = source.to_owned();
    let mut cursor = source.len();
    let mut count = 0;
    for edit in edits.into_iter().rev() {
        if edit.end > cursor
            || edit.start >= edit.end
            || source.get(edit.start..edit.end) != Some(edit.original.as_str())
        {
            return Err(io::Error::other(format!(
                "unexpected or overlapping Clippy edit {}..{}",
                edit.start, edit.end
            )));
        }
        result.replace_range(edit.start..edit.end, &edit.replacement);
        cursor = edit.start;
        count += 1;
    }
    Ok((result, count))
}

pub(super) fn fix_redundant_casts(crate_dir: &Path, scratch: &Path) -> io::Result<usize> {
    let (crate_dir, scratch) = prepare(crate_dir, scratch)?;
    let (inputs, output) = run_analysis(&crate_dir, &scratch, "before", true)?;
    let mut edits = BTreeMap::<PathBuf, BTreeSet<Edit>>::new();
    for line in String::from_utf8_lossy(&output).lines() {
        let Ok(item) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let msg = &item["message"];
        if item["reason"] != "compiler-message"
            || msg["code"]["code"] != "clippy::unnecessary_cast"
            || !msg["spans"].as_array().is_some_and(|spans| {
                !spans.is_empty() && spans.iter().all(|span| span["expansion"].is_null())
            })
        {
            continue;
        }
        for child in msg["children"].as_array().into_iter().flatten() {
            let Some([span]) = child["spans"].as_array().map(Vec::as_slice) else {
                continue;
            };
            let Some((file, edit)) = single_edit(span) else {
                continue;
            };
            let Ok(file) = crate_dir.join(file).canonicalize() else {
                continue;
            };
            if inputs.contains(&file) {
                edits.entry(file).or_default().insert(edit);
            }
        }
    }

    let mut changes = Changes::new();
    let mut count = 0;
    for (file, edit_set) in edits {
        let original = fs::read_to_string(&file)?;
        let (rewritten, n) = apply_file_edits(&original, edit_set)
            .map_err(|error| io::Error::other(format!("{}: {error}", file.display())))?;
        count += n;
        changes.insert(file, (original, rewritten));
    }
    apply_changes(&changes, || {
        run_analysis(&crate_dir, &scratch, "after", false)?;
        Ok(())
    })?;
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_conflicting_or_stale_edits_before_writing() {
        let edit = |start, end, original: &str| Edit {
            start,
            end,
            original: original.to_owned(),
            replacement: "edited".to_owned(),
        };
        assert!(apply_file_edits(
            "value as usize",
            [edit(0, 14, "value as usize"), edit(1, 5, "alue")].into(),
        )
        .is_err());
        assert!(
            apply_file_edits("value as usize", [edit(0, 14, "other as usize")].into(),).is_err()
        );
    }
}
