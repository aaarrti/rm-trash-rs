use anyhow::{Result, bail};

use crate::cli::Cli;
use crate::fs::inspect_operand;
use crate::planning::{Decision, decide};
use crate::trash_adapter::Trash;

pub fn run(cli: Cli, trash: &dyn Trash) -> Result<()> {
    let settings = cli.settings();

    let unsupported_options = cli.unsupported_options();
    if !unsupported_options.is_empty() {
        for option in &unsupported_options {
            eprintln!("trash: option '{option}' is not implemented");
        }
        bail!("unsupported option");
    }

    if cli.operands.is_empty() {
        if settings.force {
            return Ok(());
        }

        bail!("trash: missing operand");
    }

    let mut failed = false;

    for path in &cli.operands {
        let info = match inspect_operand(path) {
            Ok(info) => info,
            Err(error) => {
                failed = true;
                eprintln!("trash: {error:#}");
                continue;
            }
        };

        match decide(path, info, settings) {
            Decision::SkipMissing => {}
            Decision::Fail(diagnostic) => {
                failed = true;
                eprintln!("trash: {diagnostic}");
            }
            Decision::Trash(target) => {
                if let Err(error) = trash.trash(&target) {
                    failed = true;
                    eprintln!("trash: {error:#}");
                    continue;
                }

                if settings.verbose {
                    println!("trashed '{}'", target.display());
                }
            }
        }
    }

    if failed {
        bail!("one or more operands failed");
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::fs;
    use std::path::{Path, PathBuf};

    use anyhow::Result;
    use tempfile::tempdir;

    use crate::cli::Cli;
    use crate::trash_adapter::Trash;

    use super::run;

    #[derive(Default)]
    struct FakeTrash {
        trashed: RefCell<Vec<PathBuf>>,
    }

    impl Trash for FakeTrash {
        fn trash(&self, path: &Path) -> Result<()> {
            self.trashed.borrow_mut().push(path.to_path_buf());
            Ok(())
        }
    }

    fn cli(paths: impl IntoIterator<Item = PathBuf>) -> Cli {
        Cli {
            force: false,
            recursive: false,
            recursive_upper: false,
            dir_only: false,
            verbose: false,
            interactive: false,
            interactive_once: false,
            interactive_when: None,
            one_file_system: false,
            preserve_root: None,
            no_preserve_root: false,
            operands: paths.into_iter().collect(),
        }
    }

    #[test]
    fn force_with_no_operands_succeeds() {
        let trash = FakeTrash::default();
        let mut cli = cli([]);
        cli.force = true;

        let result = run(cli, &trash);

        assert!(result.is_ok());
        assert!(trash.trashed.borrow().is_empty());
    }

    #[test]
    fn missing_operand_without_force_fails() {
        let trash = FakeTrash::default();
        let dir = tempdir().expect("tempdir");
        let missing = dir.path().join("missing");

        let result = run(cli([missing]), &trash);

        assert!(result.is_err());
        assert!(trash.trashed.borrow().is_empty());
    }

    #[test]
    fn files_are_sent_to_trash_adapter() {
        let trash = FakeTrash::default();
        let dir = tempdir().expect("tempdir");
        let file = dir.path().join("file");
        fs::write(&file, "content").expect("write file");

        let result = run(cli([file.clone()]), &trash);

        assert!(result.is_ok());
        assert_eq!(trash.trashed.borrow().as_slice(), &[file]);
    }

    #[test]
    fn directory_without_recursive_or_dir_only_fails() {
        let trash = FakeTrash::default();
        let dir = tempdir().expect("tempdir");

        let result = run(cli([dir.path().to_path_buf()]), &trash);

        assert!(result.is_err());
        assert!(trash.trashed.borrow().is_empty());
    }

    #[test]
    fn empty_directory_with_dir_only_succeeds() {
        let trash = FakeTrash::default();
        let dir = tempdir().expect("tempdir");
        let empty = dir.path().join("empty");
        fs::create_dir(&empty).expect("create empty directory");
        let mut cli = cli([empty.clone()]);
        cli.dir_only = true;

        let result = run(cli, &trash);

        assert!(result.is_ok());
        assert_eq!(trash.trashed.borrow().as_slice(), &[empty]);
    }

    #[test]
    fn non_empty_directory_with_dir_only_fails() {
        let trash = FakeTrash::default();
        let dir = tempdir().expect("tempdir");
        let non_empty = dir.path().join("non-empty");
        fs::create_dir(&non_empty).expect("create directory");
        fs::write(non_empty.join("file"), "content").expect("write file");
        let mut cli = cli([non_empty]);
        cli.dir_only = true;

        let result = run(cli, &trash);

        assert!(result.is_err());
        assert!(trash.trashed.borrow().is_empty());
    }

    #[test]
    fn recursive_directory_succeeds() {
        let trash = FakeTrash::default();
        let dir = tempdir().expect("tempdir");
        let tree = dir.path().join("tree");
        fs::create_dir(&tree).expect("create directory");
        fs::write(tree.join("file"), "content").expect("write file");
        let mut cli = cli([tree.clone()]);
        cli.recursive = true;

        let result = run(cli, &trash);

        assert!(result.is_ok());
        assert_eq!(trash.trashed.borrow().as_slice(), &[tree]);
    }

    #[test]
    fn continues_after_recoverable_failure() {
        let trash = FakeTrash::default();
        let dir = tempdir().expect("tempdir");
        let missing = dir.path().join("missing");
        let file = dir.path().join("file");
        fs::write(&file, "content").expect("write file");

        let result = run(cli([missing, file.clone()]), &trash);

        assert!(result.is_err());
        assert_eq!(trash.trashed.borrow().as_slice(), &[file]);
    }

    #[test]
    fn root_is_never_trashed() {
        let trash = FakeTrash::default();
        let mut cli = cli([PathBuf::from("/")]);
        cli.recursive = true;

        let result = run(cli, &trash);

        assert!(result.is_err());
        assert!(trash.trashed.borrow().is_empty());
    }
}
