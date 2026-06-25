use std::path::PathBuf;

use clap::Parser;

#[derive(Debug, Parser)]
#[command(
    name = "trash",
    version,
    about = "GNU rm-shaped CLI that moves files to the platform trash",
    long_about = "GNU rm-shaped CLI that moves files to the platform trash instead of permanently deleting them."
)]
pub struct Cli {
    #[arg(
        short = 'f',
        long = "force",
        help = "Ignore nonexistent files and arguments"
    )]
    pub force: bool,

    #[arg(
        short = 'r',
        long = "recursive",
        help = "Trash directories and their contents recursively"
    )]
    pub recursive: bool,

    #[arg(short = 'R', help = "Equivalent to -r")]
    pub recursive_upper: bool,

    #[arg(short = 'd', long = "dir", help = "Trash empty directories")]
    pub dir_only: bool,

    #[arg(short = 'v', long = "verbose", help = "Explain what is being done")]
    pub verbose: bool,

    #[arg(short = 'i', help = "Not implemented: prompt before every removal")]
    pub interactive: bool,

    #[arg(short = 'I', help = "Not implemented: prompt once before removals")]
    pub interactive_once: bool,

    #[arg(
        long = "interactive",
        num_args = 0..=1,
        default_missing_value = "always",
        value_name = "WHEN",
        help = "Not implemented: prompt according to WHEN"
    )]
    pub interactive_when: Option<String>,

    #[arg(
        long = "one-file-system",
        help = "Not implemented: stay on one filesystem while recursing"
    )]
    pub one_file_system: bool,

    #[arg(
        long = "preserve-root",
        num_args = 0..=1,
        default_missing_value = "default",
        value_name = "MODE",
        help = "Not implemented: preserve root according to MODE"
    )]
    pub preserve_root: Option<String>,

    #[arg(
        long = "no-preserve-root",
        help = "Never implemented: this tool always rejects root"
    )]
    pub no_preserve_root: bool,

    #[arg(value_name = "FILE", help = "Files or directories to move to trash")]
    pub operands: Vec<PathBuf>,
}

impl Cli {
    pub fn settings(&self) -> Settings {
        Settings {
            force: self.force,
            recursive: self.recursive || self.recursive_upper,
            dir_only: self.dir_only,
            verbose: self.verbose,
        }
    }

    pub fn unsupported_options(&self) -> Vec<&'static str> {
        let mut options = Vec::new();

        if self.interactive {
            options.push("-i");
        }

        if self.interactive_once {
            options.push("-I");
        }

        if self.interactive_when.is_some() {
            options.push("--interactive");
        }

        if self.one_file_system {
            options.push("--one-file-system");
        }

        if self.preserve_root.is_some() {
            options.push("--preserve-root");
        }

        if self.no_preserve_root {
            options.push("--no-preserve-root");
        }

        options
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Settings {
    pub force: bool,
    pub recursive: bool,
    pub dir_only: bool,
    pub verbose: bool,
}

#[cfg(test)]
mod tests {
    use super::Cli;
    use clap::Parser;

    #[test]
    fn parses_common_combined_short_options() {
        let cli = Cli::parse_from(["trash", "-rfv", "target"]);

        let settings = cli.settings();
        assert!(settings.force);
        assert!(settings.recursive);
        assert!(settings.verbose);
        assert_eq!(cli.operands.len(), 1);
    }

    #[test]
    fn records_not_yet_implemented_options() {
        let cli = Cli::parse_from(["trash", "-i", "--one-file-system", "target"]);

        assert_eq!(cli.unsupported_options(), ["-i", "--one-file-system"]);
    }
}
