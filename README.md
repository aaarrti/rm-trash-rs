# trash

`trash` is a GNU `rm`-shaped command-line tool that moves files and directories to the platform trash instead of permanently deleting them.

The goal is familiar `rm` muscle memory with a safer default outcome.

Supported platforms:

- Linux
- macOS
- Windows

Unsupported platforms:

- other Unix-like systems for now

## Status

This project is early, but the v1 core is implemented:

- file operands are moved to trash
- directories require `-r`, `-R`, `--recursive`, `-d`, or `--dir`
- `-f` ignores missing operands
- `-v` prints each trashed path
- `/` is always rejected
- interactive prompting is not implemented yet

## Usage

```text
trash [OPTIONS] [FILE]...
```

Common examples:

```sh
trash file.txt
trash -f missing-file
trash -r old-project/
trash -rf build/
trash -d empty-dir/
trash -v file.txt
trash -- -file-with-leading-dash
```

## Implemented Options

- `-f`, `--force`: ignore nonexistent files and arguments
- `-r`, `--recursive`: trash directories and their contents recursively
- `-R`: equivalent to `-r`
- `-d`, `--dir`: trash empty directories
- `-v`, `--verbose`: print what was trashed
- `--`: stop option parsing
- `-h`, `--help`: print help
- `-V`, `--version`: print version

## Not Implemented Yet

These GNU `rm` options are recognized but currently fail with a clear diagnostic:

- `-i`
- `-I`
- `--interactive[=WHEN]`
- `--one-file-system`
- `--preserve-root[=MODE]`

`--no-preserve-root` is intentionally never implemented. This tool always rejects root and root-equivalent operands.

## Safety Rules

`trash` must never permanently delete data as its normal success path.

It also refuses to process `/`, even with recursive flags. This is stricter than GNU `rm` compatibility by design.

On Windows, drive roots and UNC share roots are also rejected, such as `C:\` and `\\server\share`.

Symlink operands are treated as symlinks. Recursive behavior does not follow a symlink to its target directory.

## Install From GitHub Releases

Prebuilt archives are published for Linux, macOS, and Windows on GitHub Releases.

This project does not need a special Windows installer. The Windows release is a `.zip` containing `trash.exe`; put that executable somewhere on your `PATH`.

Replace `OWNER/REPO` in the examples below with this repository's GitHub path.

### Linux

```sh
version="v0.1.0"
curl -LO "https://github.com/OWNER/REPO/releases/download/${version}/trash-${version}-linux-x86_64.tar.gz"
tar -xzf "trash-${version}-linux-x86_64.tar.gz"
mkdir -p "$HOME/.local/bin"
cp "trash-${version}-linux-x86_64/trash" "$HOME/.local/bin/"
```

Make sure `$HOME/.local/bin` is on your `PATH`.

### macOS

```sh
version="v0.1.0"
curl -LO "https://github.com/OWNER/REPO/releases/download/${version}/trash-${version}-macos.tar.gz"
tar -xzf "trash-${version}-macos.tar.gz"
mkdir -p "$HOME/.local/bin"
cp "trash-${version}-macos/trash" "$HOME/.local/bin/"
```

Make sure `$HOME/.local/bin` is on your `PATH`.

### Windows

In PowerShell:

```powershell
$version = "v0.1.0"
$installDir = "$HOME\bin"
New-Item -ItemType Directory -Force -Path $installDir | Out-Null
Invoke-WebRequest `
  -Uri "https://github.com/OWNER/REPO/releases/download/$version/trash-$version-windows-x86_64.zip" `
  -OutFile "trash-$version-windows-x86_64.zip"
Expand-Archive -Force "trash-$version-windows-x86_64.zip" .
Copy-Item "trash-$version-windows-x86_64\trash.exe" "$installDir\trash.exe"
```

Add `$HOME\bin` to your user `PATH` if it is not already there.

## Build From Source

```sh
cargo build
cargo test
cargo build --release
```

Release builds enable link-time optimization.

## Release Process

GitHub Actions publishes releases only from the manual **Release** workflow.

Open the workflow in GitHub Actions, choose **Run workflow**, and enter a version such as `v0.1.0`.

The release workflow checks formatting, runs Clippy, runs tests, builds Linux/macOS/Windows release binaries, creates the GitHub tag and Release, and uploads the packaged binaries.

### Linux and macOS

From this repository:

```sh
cargo install --path .
```

### Windows

From this repository in PowerShell:

```powershell
cargo install --path .
```

Cargo installs `trash.exe` into Cargo's bin directory. Make sure that directory is on your `PATH`.

## Intended Shell Alias

The intended interactive use is to alias `rm` to `trash` in your shell:

```sh
alias rm="trash"
```

Add that line to your shell profile if you want the alias to persist.

Be careful when aliasing or symlinking this command as `rm`. It is designed to be safer than `rm`, but changing `rm` behavior can still surprise scripts and habits.
