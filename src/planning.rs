use std::fmt;
use std::path::{Path, PathBuf};

use crate::cli::Settings;
use crate::fs::{FileKind, FinalComponent, OperandInfo};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    SkipMissing,
    Trash(PathBuf),
    Fail(Diagnostic),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    path: PathBuf,
    kind: DiagnosticKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiagnosticKind {
    Missing,
    Root,
    Dot,
    DotDot,
    DirectoryNotRecursive,
    DirectoryNotEmpty,
}

impl Diagnostic {
    pub fn new(path: &Path, kind: DiagnosticKind) -> Self {
        Self {
            path: path.to_path_buf(),
            kind,
        }
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            DiagnosticKind::Missing => {
                write!(
                    formatter,
                    "cannot remove '{}': No such file or directory",
                    self.path.display()
                )
            }
            DiagnosticKind::Root => {
                write!(
                    formatter,
                    "refusing to remove root directory '{}'",
                    self.path.display()
                )
            }
            DiagnosticKind::Dot => {
                write!(
                    formatter,
                    "refusing to remove '.' or '..' directory: skipping '{}'",
                    self.path.display()
                )
            }
            DiagnosticKind::DotDot => {
                write!(
                    formatter,
                    "refusing to remove '.' or '..' directory: skipping '{}'",
                    self.path.display()
                )
            }
            DiagnosticKind::DirectoryNotRecursive => {
                write!(
                    formatter,
                    "cannot remove '{}': Is a directory",
                    self.path.display()
                )
            }
            DiagnosticKind::DirectoryNotEmpty => {
                write!(
                    formatter,
                    "cannot remove '{}': Directory not empty",
                    self.path.display()
                )
            }
        }
    }
}

pub fn decide(path: &Path, info: OperandInfo, settings: Settings) -> Decision {
    if info.is_root {
        return Decision::Fail(Diagnostic::new(path, DiagnosticKind::Root));
    }

    match info.final_component {
        FinalComponent::Dot => {
            return Decision::Fail(Diagnostic::new(path, DiagnosticKind::Dot));
        }
        FinalComponent::DotDot => {
            return Decision::Fail(Diagnostic::new(path, DiagnosticKind::DotDot));
        }
        FinalComponent::Normal | FinalComponent::None => {}
    }

    match info.kind {
        FileKind::Missing if settings.force => Decision::SkipMissing,
        FileKind::Missing => Decision::Fail(Diagnostic::new(path, DiagnosticKind::Missing)),
        FileKind::NonDirectory => Decision::Trash(path.to_path_buf()),
        FileKind::Directory { .. } if settings.recursive => Decision::Trash(path.to_path_buf()),
        FileKind::Directory { empty } if settings.dir_only && empty => {
            Decision::Trash(path.to_path_buf())
        }
        FileKind::Directory { .. } if settings.dir_only => {
            Decision::Fail(Diagnostic::new(path, DiagnosticKind::DirectoryNotEmpty))
        }
        FileKind::Directory { .. } => {
            Decision::Fail(Diagnostic::new(path, DiagnosticKind::DirectoryNotRecursive))
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use crate::cli::Settings;
    use crate::fs::{FileKind, FinalComponent, OperandInfo};

    use super::{Decision, DiagnosticKind, decide};

    fn settings() -> Settings {
        Settings {
            force: false,
            recursive: false,
            dir_only: false,
            verbose: false,
        }
    }

    #[test]
    fn force_skips_missing_operands() {
        let decision = decide(
            Path::new("missing"),
            OperandInfo {
                kind: FileKind::Missing,
                final_component: FinalComponent::Normal,
                is_root: false,
            },
            Settings {
                force: true,
                ..settings()
            },
        );

        assert_eq!(decision, Decision::SkipMissing);
    }

    #[test]
    fn rejects_root_before_other_work() {
        let decision = decide(
            Path::new("/"),
            OperandInfo {
                kind: FileKind::Directory { empty: false },
                final_component: FinalComponent::None,
                is_root: true,
            },
            Settings {
                recursive: true,
                ..settings()
            },
        );

        let Decision::Fail(diagnostic) = decision else {
            panic!("expected root rejection");
        };

        assert_eq!(diagnostic.kind, DiagnosticKind::Root);
    }
}
