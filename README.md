# minigrep

A small command-line search tool written in Rust, built from scratch for practice.

*my practice project of rust, inspired by the "minigrep" project in "The Rust Programming Language" book.*

original minigrep project:[minigrep](https://github.com/RohanGautam/minigrep)

## Features

- Search for lines containing a query string in a text file
- Case-sensitive search by default
- Case-insensitive search via `IGNORE_CASE` environment variable
- Unit tests for both search modes

## Build

```bash
cargo build
```

## Run

```bash
cargo run -- <query> <file_path>
```

Example:

```bash
cargo run -- to poem.txt
```

## Case-Insensitive Search

### PowerShell

```powershell
$env:IGNORE_CASE = "1"; cargo run -- to poem.txt
```

### Bash / Zsh

```bash
IGNORE_CASE=1 cargo run -- to poem.txt
```

## Test

```bash
cargo test
```