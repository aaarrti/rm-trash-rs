use std::fs;
use std::io;
#[cfg(unix)]
use std::os::unix::ffi::OsStrExt;
#[cfg(windows)]
use std::os::windows::ffi::OsStrExt;
#[cfg(windows)]
use std::path::Prefix;
use std::path::{Component, Path};

use anyhow::{Context, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    Missing,
    Directory { empty: bool },
    NonDirectory,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperandInfo {
    pub kind: FileKind,
    pub final_component: FinalComponent,
    pub is_root: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FinalComponent {
    Normal,
    Dot,
    DotDot,
    None,
}

pub fn inspect_operand(path: &Path) -> Result<OperandInfo> {
    let final_component = final_component(path);
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(OperandInfo {
                kind: FileKind::Missing,
                final_component,
                is_root: is_lexical_root(path),
            });
        }
        Err(error) => {
            return Err(error).with_context(|| format!("failed to inspect '{}'", path.display()));
        }
    };

    let is_root = is_root_existing_operand(path, &metadata);
    let kind = if metadata.file_type().is_dir() {
        let empty = fs::read_dir(path)
            .with_context(|| format!("failed to read directory '{}'", path.display()))?
            .next()
            .transpose()
            .with_context(|| format!("failed to read directory entry in '{}'", path.display()))?
            .is_none();

        FileKind::Directory { empty }
    } else {
        FileKind::NonDirectory
    };

    Ok(OperandInfo {
        kind,
        final_component,
        is_root,
    })
}

fn final_component(path: &Path) -> FinalComponent {
    final_component_impl(path)
}

#[cfg(unix)]
fn final_component_impl(path: &Path) -> FinalComponent {
    let bytes = path.as_os_str().as_bytes();
    if bytes.is_empty() {
        return FinalComponent::None;
    }

    let Some(end) = bytes.iter().rposition(|byte| *byte != b'/') else {
        return FinalComponent::None;
    };

    let start = bytes[..=end]
        .iter()
        .rposition(|byte| *byte == b'/')
        .map_or(0, |index| index + 1);

    match &bytes[start..=end] {
        b"." => FinalComponent::Dot,
        b".." => FinalComponent::DotDot,
        _ => FinalComponent::Normal,
    }
}

#[cfg(windows)]
fn final_component_impl(path: &Path) -> FinalComponent {
    let units: Vec<u16> = path.as_os_str().encode_wide().collect();
    if units.is_empty() {
        return FinalComponent::None;
    }

    let Some(end) = units
        .iter()
        .rposition(|unit| *unit != b'/' as u16 && *unit != b'\\' as u16)
    else {
        return FinalComponent::None;
    };

    let start = units[..=end]
        .iter()
        .rposition(|unit| *unit == b'/' as u16 || *unit == b'\\' as u16)
        .map_or(0, |index| index + 1);

    match &units[start..=end] {
        [unit] if *unit == b'.' as u16 => FinalComponent::Dot,
        [first, second] if *first == b'.' as u16 && *second == b'.' as u16 => {
            FinalComponent::DotDot
        }
        _ => FinalComponent::Normal,
    }
}

fn is_lexical_root(path: &Path) -> bool {
    is_lexical_root_impl(path)
}

#[cfg(unix)]
fn is_lexical_root_impl(path: &Path) -> bool {
    let mut saw_root = false;

    for component in path.components() {
        match component {
            Component::RootDir => saw_root = true,
            Component::CurDir => {}
            Component::Prefix(_) | Component::Normal(_) | Component::ParentDir => return false,
        }
    }

    saw_root
}

#[cfg(windows)]
fn is_lexical_root_impl(path: &Path) -> bool {
    let mut saw_root = false;
    let mut saw_unc_prefix = false;

    for component in path.components() {
        match component {
            Component::Prefix(prefix) => {
                saw_unc_prefix = matches!(prefix.kind(), Prefix::UNC(..) | Prefix::VerbatimUNC(..));
            }
            Component::RootDir => saw_root = true,
            Component::CurDir => {}
            Component::Normal(_) | Component::ParentDir => return false,
        }
    }

    saw_root || saw_unc_prefix
}

fn is_root_existing_operand(path: &Path, metadata: &fs::Metadata) -> bool {
    if is_lexical_root(path) {
        return true;
    }

    if metadata.file_type().is_symlink() {
        return false;
    }

    fs::canonicalize(path).is_ok_and(|canonical| is_lexical_root(&canonical))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{FinalComponent, final_component, is_lexical_root};

    #[test]
    fn detects_final_dot_components() {
        assert_eq!(final_component(Path::new(".")), FinalComponent::Dot);
        assert_eq!(final_component(Path::new("./")), FinalComponent::Dot);
        assert_eq!(final_component(Path::new("foo/.")), FinalComponent::Dot);
        assert_eq!(final_component(Path::new("foo/./")), FinalComponent::Dot);
        assert_eq!(final_component(Path::new("foo/..")), FinalComponent::DotDot);
        assert_eq!(
            final_component(Path::new("foo/../")),
            FinalComponent::DotDot
        );
        assert_eq!(final_component(Path::new("foo")), FinalComponent::Normal);
        assert_eq!(final_component(Path::new("/")), FinalComponent::None);
    }

    #[test]
    fn detects_lexical_root() {
        assert!(is_lexical_root(Path::new("/")));
        assert!(!is_lexical_root(Path::new("/tmp")));
        assert!(!is_lexical_root(Path::new(".")));
    }

    #[cfg(windows)]
    #[test]
    fn detects_windows_final_dot_components() {
        assert_eq!(final_component(Path::new(r"foo\.")), FinalComponent::Dot);
        assert_eq!(
            final_component(Path::new(r"foo\..")),
            FinalComponent::DotDot
        );
        assert_eq!(
            final_component(Path::new(r"foo\bar")),
            FinalComponent::Normal
        );
    }

    #[cfg(windows)]
    #[test]
    fn detects_windows_lexical_roots() {
        assert!(is_lexical_root(Path::new(r"\")));
        assert!(is_lexical_root(Path::new(r"C:\")));
        assert!(is_lexical_root(Path::new(r"\\server\share")));
        assert!(is_lexical_root(Path::new(r"\\server\share\")));
        assert!(is_lexical_root(Path::new(r"\\?\C:\")));
        assert!(!is_lexical_root(Path::new(r"C:")));
        assert!(!is_lexical_root(Path::new(r"C:\tmp")));
        assert!(!is_lexical_root(Path::new(r"\\server\share\dir")));
    }
}
