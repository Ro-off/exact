//! The extension of the granted file decides what Windows may launch (LLP 1069.012).
use std::io::{Read, Write};
use std::path::Path;

fn name(path: &str, title: &str) -> Result<String, String> {
    let leaf = path.rsplit('/').next().unwrap_or_default();
    let (_, ext) = leaf.rsplit_once('.').ok_or("missing file extension")?;
    if !matches!(
        ext.to_ascii_lowercase().as_str(),
        "pdf"
            | "txt"
            | "png"
            | "jpg"
            | "jpeg"
            | "gif"
            | "webp"
            | "avif"
            | "bmp"
            | "mp3"
            | "wav"
            | "m4a"
            | "aac"
            | "flac"
            | "ogg"
            | "mp4"
            | "webm"
            | "mov"
            | "m4v"
    ) {
        return Err("choose a PDF, plain text, raster picture, audio or video file".into());
    }
    let mut name = if title.is_empty() {
        leaf.to_owned()
    } else {
        title.to_owned()
    };
    if !name
        .to_ascii_lowercase()
        .ends_with(&format!(".{}", ext.to_ascii_lowercase()))
    {
        name.push('.');
        name.push_str(ext);
    }
    let stem = name
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end()
        .to_ascii_uppercase();
    if stem.is_empty()
        || name.encode_utf16().count() > 255
        || name
            .chars()
            .any(|c| c.is_control() || r#"<>:"/\|?*"#.contains(c))
        || matches!(
            stem.as_str(),
            "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
        )
        || ["COM", "LPT"].iter().any(|p| {
            stem.strip_prefix(p)
                .is_some_and(|s| s.chars().count() == 1 && "0123456789¹²³".contains(s))
        })
    {
        return Err("choose a valid Windows file name".into());
    }
    Ok(name)
}

pub(crate) fn copy(
    folder: &Path,
    grants: &str,
    path: &str,
    title: &str,
    into: &Path,
) -> Result<std::path::PathBuf, String> {
    let target = into.join(name(path, title)?);
    let file = exact_fs::open_granted_file(folder, grants, path).map_err(|e| e.to_string())?;
    let capture = || -> std::io::Result<()> {
        const LIMIT: u64 = 16 << 20;
        let before = file.metadata()?;
        if before.len() > LIMIT {
            return Err(std::io::Error::other("file exceeds 16 MiB"));
        }
        let mut out = std::fs::File::create_new(&target)?;
        let bytes = std::io::copy(&mut (&file).take(LIMIT + 1), &mut out)?;
        out.flush()?;
        let after = file.metadata()?;
        if bytes != before.len()
            || bytes != after.len()
            || before.modified()? != after.modified()?
        {
            return Err(std::io::Error::other("file changed during the copy"));
        }
        Ok(())
    };
    capture().map_err(|e| e.to_string())?;
    Ok(target)
}

#[test]
fn the_viewer_gets_only_a_granted_passive_copy() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let saved = root.join("sent.pdf");
    std::fs::write(&saved, b"plan").unwrap();
    let show = |grant, title| copy(root, grant, "app:/data/sent.pdf", title, root);
    let grant = "fs.read app:/data";
    assert!(show("fs.read app:/data/other", "Plan").is_err());
    for bad in ["../plan", "C:plan", "NUL", "COM1", "plan/other"] {
        assert!(show(grant, bad).is_err());
    }
    let shown = show(grant, "Plan.exe").unwrap();
    assert_eq!(shown.file_name().unwrap(), "Plan.exe.pdf");
    std::fs::write(&saved, b"new").unwrap();
    assert_eq!(std::fs::read(shown).unwrap(), b"plan");
    for bad in ["a.exe", "a.lnk", "a.html", "a.svg", "a.xml", "a.pdf.cmd"] {
        assert!(name(bad, "Plan.pdf").is_err());
    }
    assert_eq!(name("a.PDF", "").unwrap(), "a.PDF");
}
