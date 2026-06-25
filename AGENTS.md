# rm-trash-rs Plan

## Goal

Build a Rust CLI that mimics GNU coreutils `rm` arguments and user-visible behavior as closely as practical, but sends removed filesystem entries to the platform trash instead of permanently unlinking them.

The product target is "GNU `rm`, but safer", not POSIX-only `rm`.

The initial version does not need to implement every GNU flag. It should focus on the most commonly used `rm` behavior first, while keeping the design compatible with adding the rest later.

Supported platforms:

- Linux
- macOS
- Windows

Unsupported platforms:

- BSDs and other Unix-like systems unless added later with explicit platform support

## Compatibility Target

Use GNU coreutils `rm` as the behavioral reference.

The compatible command shape is:

```text
rm [OPTION]... [FILE]...
```

The tool should support GNU `rm` options and diagnostics where feasible, while replacing destructive unlink/rmdir operations with trash moves.

The binary name may be `trash`, `rm-trash`, or an install-time alias/symlink named `rm`. The behavior should not depend on the invoked binary name unless we intentionally add compatibility messaging later.

## Product Requirements

### Initial option support

Implement the common, high-value subset first:

- `-f`, `--force`
  - Ignore nonexistent files and arguments.
  - Suppress diagnostics for nonexistent operands.
- `-r`, `-R`, `--recursive`
  - Remove directories and their contents recursively.
- `-d`, `--dir`
  - Remove empty directories.
- `-v`, `--verbose`
  - Explain what is being done.
- `--`
  - End option parsing.
- `--help`
  - Display help and exit.
- `--version`
  - Display version and exit.

Support combined short options such as `-rf`, `-Rv`, and `-dr`.

These options cover the common everyday shapes:

```text
rm file
rm -f file
rm -r dir
rm -rf dir
rm -v file
rm -- -file
```

### Later GNU option support

Add these after the core tool is correct and well tested:

- `-i`
  - Prompt before every removal.
- `-I`
  - Prompt once before removing more than three files.
  - Prompt once before recursive removal.
  - Less intrusive than `-i`.
- `--interactive[=WHEN]`
  - `WHEN=never`: never prompt.
  - `WHEN=once`: same as `-I`.
  - `WHEN=always`: same as `-i`.
  - No `WHEN`: same as `--interactive=always`.
- `--one-file-system`
  - During recursive removal, skip directories on a different filesystem than the corresponding command-line operand.
- `--preserve-root`
  - Reject recursive removal of `/`.
  - This is the default.
- `--preserve-root=all`
  - Reject recursive removal of a command-line directory whose parent is on a different filesystem.

For v1, unsupported GNU options should produce a clear diagnostic and non-zero exit status, ideally with wording that says the option is recognized as GNU `rm` behavior but is not implemented yet. Unknown options should produce a GNU-like diagnostic and non-zero exit status.

Permanent GNU compatibility exception:

- `--no-preserve-root` is not implemented and must never be implemented.
- This tool must always reject attempts to trash or delete root (`/`) and root-equivalent paths.

Open compatibility question:

- GNU long-option abbreviation behavior should be tested before implementation. If GNU `rm` accepts unambiguous long prefixes through `getopt_long`, decide whether this tool should mimic that exactly or require full long option names for clearer safety.

### Option precedence

Interactive option precedence is out of scope for v1. Once interactive modes are added, prompting options should override each other in command-line order, matching GNU behavior:

- `-f` disables prompting.
- `-i` enables per-item prompting.
- `--interactive=never` disables prompting.
- `--interactive=always` enables per-item prompting.
- `-I` and `--interactive=once` enable one-time prompting.
- The last prompt-affecting option wins.

### Operand behavior

For each operand:

- If the path does not exist:
  - With `-f`, continue silently.
  - Without `-f`, print a diagnostic and mark the command as failed.
- If the path is a file, symlink, FIFO, socket, device node, or other non-directory entry:
  - Move the entry to trash.
- If the path is a directory:
  - Without `-r`, `-R`, `--recursive`, `-d`, or `--dir`, print a diagnostic and mark the command as failed.
  - With `-d` or `--dir`, trash it only if it is empty.
  - With recursive mode, trash the directory tree subject to GNU safety rules.
- Reject operands whose final path component is `.` or `..`, with a diagnostic.
- Do not follow symlinks for recursive behavior. A symlink operand should trash the symlink itself, not the target.
- Process operands in command-line order.
- Continue processing later operands after recoverable failures.

### Recursive directory behavior

The simple successful path should trash a recursive directory operand as a single directory when GNU semantics allow that.

However, exact GNU compatibility sometimes requires inspecting or selectively skipping descendants:

- `--one-file-system` may need a recursive walk to skip nested mount points.
- `--preserve-root=all` needs parent/device checks before recursive removal.
- `-i` may require prompting before each descendant, not only the top-level operand.
- `-v` may need per-entry reporting.

Implementation should therefore separate recursive planning from trash execution:

- Build a removal plan that matches GNU decisions.
- Use single-item directory trashing only when it produces equivalent behavior.
- Fall back to per-entry trash operations when an option requires per-entry decisions.
- If exact behavior cannot be provided safely for a case, fail closed with a clear diagnostic instead of permanently deleting anything.

### Prompt behavior

Prompting is out of scope for v1. Once added, it should match GNU `rm` behavior closely:

- `-i` prompts before every removal candidate.
- Prompts should go to stderr.
- Responses should be read from stdin.
- Affirmative responses should follow the platform locale where practical. Initial implementation may start with conservative ASCII affirmative parsing (`y` or `Y`) if documented and tested.
- EOF should count as a negative response.
- Negative responses should skip the affected removal and should not be command failures by themselves.
- `-I` and `--interactive=once` prompt once when:
  - more than three files are being removed, or
  - recursive removal is requested.

### Trash behavior

The tool must never permanently delete user data as its primary successful path.

Linux:

- Follow the freedesktop.org Trash specification.
- Prefer a maintained Rust crate if it correctly handles:
  - `$XDG_DATA_HOME/Trash`
  - home trash fallback
  - trash locations for mounted filesystems
  - `.trashinfo` metadata
  - filename collision handling
- If a crate is insufficient, implement a small platform trash adapter with tests around the spec behavior.

macOS:

- Move entries to the user Trash using native platform behavior where possible.
- Prefer a maintained Rust crate or a small adapter around system APIs/commands.
- Avoid shelling out through string-built commands.
- Preserve Finder-compatible trash behavior, including collision handling and volume-local trash where the platform provides it.

Windows:

- Move entries to the Recycle Bin using native platform behavior where possible.
- Prefer the existing trash crate's Windows adapter unless it proves insufficient.
- Reject drive roots and UNC share roots, such as `C:\` and `\\server\share`.
- Do not implement `--no-preserve-root` on Windows or any other platform.

Cross-platform trash requirements:

- Preserve enough metadata for platform restore where supported.
- Avoid overwriting existing trash entries.
- Report a failure if an entry cannot be moved to trash.
- Do not fall back to permanent deletion unless a future explicit flag is designed and documented. No such flag is planned for v1.

### Exit status

Match GNU `rm`-like command status:

- Exit `0` when all requested operations either succeed or are skipped by accepted semantics such as `-f` on nonexistent operands.
- Exit non-zero when any operand fails, an invalid option is supplied, required operands are missing, a safety rule rejects an operand, or the platform trash operation fails.
- For no operands:
  - `rm-trash -f` exits successfully.
  - `rm-trash` without `-f` fails with a missing operand diagnostic.
- Continue processing all operands when possible before returning a final non-zero status.

### Diagnostics and output

Diagnostics should be clear and GNU-like:

- Print errors to stderr.
- Include the path involved when useful.
- Avoid panic output in normal user-facing failures.
- Prefer stable wording in tests where exact strings matter.

Verbose output:

- With `-v` or `--verbose`, print an explanation for each item moved to trash.
- Wording should make the safer behavior explicit, for example `trashed 'path'`, while staying close enough to GNU output to be understandable.

Help and version output:

- `--help` should document that the tool trashes instead of permanently removing.
- `--version` should include this crate version and license information once chosen.

### Safety

Safety requirements:

- No permanent deletion in normal operation.
- Never trash, delete, move, or otherwise process root (`/`) as a removal target.
- Reject root-equivalent operands even if a future compatibility mode or unsupported GNU flag asks to bypass root preservation.
- Treat `/` and equivalent references carefully after path normalization, including repeated slashes and paths resolving to root.
- Reject final components `.` and `..`.
- Do not follow symlinks when deciding whether recursion is required.
- Avoid TOCTOU-sensitive behavior where possible, but accept that exact `rm` semantics cannot be perfectly replicated while delegating to platform trash.
- Treat paths beginning with `-` as operands only after `--` or when supplied with an explicit path prefix such as `./-file`.

## Dependency Plan

Use a small, conventional Rust dependency stack:

- `clap` for CLI argument parsing.
  - Use derive or builder APIs, whichever best preserves GNU `rm`-like behavior.
  - Keep compatibility-sensitive parsing decisions tested, especially combined short flags, `--`, unsupported GNU options, and operands beginning with `-`.
- `anyhow` for application-level errors.
  - Use it for fallible command execution, filesystem checks, platform trash adapter failures, and contextual diagnostics.
  - Use `anyhow::bail!` for fatal command-level failures.
  - Let `main` return `anyhow::Result` or `Result<_, Box<dyn std::error::Error>>`; rely on Rust runtime termination handling for fatal exit codes instead of manually mapping top-level errors to exit codes.
  - Keep user-facing diagnostics controlled.

## Build Profile

Release builds must enable link-time optimization in `Cargo.toml`.

Recommended starting profile:

```toml
[profile.release]
lto = true
```

## Implementation Plan

### Phase 1: Common GNU behavior research

- Capture reference behavior from GNU coreutils `rm` for:
  - option parsing
  - root preservation diagnostics, while preserving this project's stricter rule that root is never removable
  - `-d`
  - final `.` and `..` operands
  - diagnostics and exit codes
- Add notes or fixtures under `tests/reference/` if useful.

Defer deeper reference research for:

- `-I`
- `-i`
- `--interactive=WHEN`
- `--one-file-system`
- `--preserve-root=all`
- GNU long-option abbreviation behavior

### Phase 2: v1 CLI contract and parsing

- Add a `clap` parser for common GNU short and long options.
- Track effective settings:
  - `force`
  - `recursive`
  - `dir_only`
  - default root preservation
  - `verbose`
  - help/version requests
- Implement `--` option terminator.
- Validate missing operands with GNU-compatible `-f` behavior.
- Return "not implemented yet" diagnostics for recognized later-scope GNU options.

### Phase 3: Filesystem classification and safety checks

- Classify operands with symlink-aware metadata.
- Distinguish:
  - nonexistent path
  - directory
  - empty directory
  - non-empty directory
  - non-directory
  - symlink to file
  - symlink to directory
- Reject final components `.` and `..`.
- Enforce recursive and empty-directory requirements.
- Enforce root preservation.
- Keep classification and safety checks separate from trash execution so they are easy to unit test.

### Phase 4: Removal planning

- Build an internal plan for each operand before trashing.
- Prefer whole-entry trash operations when equivalent to GNU behavior.
- Use recursive traversal when required by:
  - `--one-file-system`
  - verbose per-entry output
  - future interactive prompts
  - future exact compatibility needs
- Fail closed when a plan cannot safely preserve both GNU behavior and trash semantics.

### Phase 5: Trash adapters

- Define a small internal trait such as:

```rust
trait Trash {
    fn trash(&self, path: &std::path::Path) -> Result<(), TrashError>;
}
```

- Implement `Trash` for Linux.
- Implement `Trash` for macOS.
- Implement `Trash` for Windows.
- Use conditional compilation to prevent unsupported platforms from building silently.
- Keep platform-specific code isolated under `src/platform/`.
- Add a fake trash adapter for tests.

### Phase 6: Command execution

- Wire parsing, classification, planning, and trash adapters together.
- Use `anyhow` internally to add context to fallible operations.
- Have the app runner return `anyhow::Result<()>`; use `anyhow::bail!` for failure exits instead of returning an exit-code value.
- Process operands in order.
- Accumulate recoverable operand failures, then `bail!` once after all possible operands have been processed.
- Ensure each failure path has a user-facing diagnostic.

### Phase 7: Testing

Unit tests:

- Option parsing:
  - short options
  - long options
  - combined short options
  - `--`
  - unknown options
  - recognized but not-yet-implemented GNU options
- Operand classification:
  - file
  - empty directory
  - non-empty directory
  - symlink to file
  - symlink to directory
  - nonexistent path
  - final `.` and `..`
- Safety checks:
  - `/`
  - directory without recursive or dir-only mode
  - non-empty directory with `-d`

Integration tests:

- Nonexistent operand with and without `-f`.
- File operand is moved to trash.
- Empty directory succeeds with `-d`.
- Non-empty directory fails with `-d`.
- Directory operand fails without recursive mode.
- Directory operand succeeds with recursive mode.
- Multiple operands continue after one failure.
- Paths beginning with `-` work with `--`.
- `-v` reports trashed entries.

Platform tests:

- Linux tests should verify freedesktop trash metadata when practical.
- macOS tests should verify the item appears in Trash when practical.
- Windows tests should verify the item appears in the Recycle Bin when practical.
- Tests that touch the real user Trash must be opt-in or isolated to temporary trash locations where possible.

### Phase 8: Packaging and documentation

- Document the GNU/coreutils compatibility target.
- Document known incompatibilities.
- Document platform trash behavior and limitations.
- Add installation guidance for using the tool as a safer `rm` replacement.
- Include a clear warning that shell aliases can change scripts or habits in surprising ways.

## Open Decisions

- Final binary name: `trash`, `rm-trash`, or both.
- Whether to depend on an existing trash crate or implement platform adapters directly.
- Exact locale handling for affirmative prompt responses.
- Whether to mimic GNU long-option abbreviation behavior.
- Exact verbose wording.
- How far v1 should go on exact recursive per-entry behavior when trashing a whole directory would be safer and more restore-friendly.
- Whether v1 should include dry-run output. This is useful but not GNU `rm` behavior, so it should likely wait.

## Non-Goals For Initial Version

- BSD/macOS default `rm` compatibility as the primary target.
- Secure deletion.
- Permanent deletion fallback.
- Interactive prompt modes such as `-i`, `-I`, and `--interactive`.
- Undo/restore subcommands.
- Trash listing or emptying.
- Interactive TUI flows.
- Shell integration beyond documented aliases or symlinks.
