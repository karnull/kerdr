# Kerdr

Terminal workspace manager for AI coding agents



[![Copier](https://img.shields.io/endpoint?url=https://raw.githubusercontent.com/copier-org/copier/master/img/badge/badge-grayscale-inverted-border-orange.json)](https://github.com/karshosphere/template-rs)

## Setup

### Requirements

* Add system requirements here

### Build

```bash
$ make build
```

### Run

```bash
$ ./target/debug/kerdr --help
$ ./target/debug/kerdr --version
```

`--version` prints the version the Makefile compiles in: the one CI is releasing, or `git describe --tags` for a local build, or `0.0.0` with no tags or no git. `Cargo.toml` has no version of its own, so a plain `cargo build` also reports `0.0.0`.



## Testing

### Run all tests

```bash
$ make test
```

Runs clippy with warnings as errors, then the unit tests in `src/` and the command-line tests in `tests/cli.rs`.

### Formatting

```bash
$ make format           # format in place
$ make format-dry-run   # list files that need formatting
```



## Documentation

* [Project Structure](docs/project_structure.md): repository layout and module responsibilities




## Release

`make release` builds the project for each release target chosen when it was generated (linux-arm64, linux-x64, macOS-intel, macOS-apple-silicon), writing one file per binary and target into `dist/`. With no targets, `dist/` is left empty.

`BINARIES` and `RELEASE_TARGETS` in the `Makefile` set what is built, and `scripts/release.sh` cross-compiles it with cargo-zigbuild. Linux builds link musl statically. A Cargo workspace with several binaries lists each of them in `BINARIES`; `make build` and `make test` already cover the whole workspace.

CI also runs the project on a GitHub macOS runner: `make native-setup` installs the Rust the Dockerfile pins, then `make build`, `make test` and `make release` run natively. The Apple targets are built there with the Mac's own linker, and the dev container builds the rest. On a Mac with rustup, run `make native-setup` once to do the same locally.



## Copier Update

The project uses [Copier](https://copier.readthedocs.io/en/stable/) to manage its template. When the template is updated, the project can be easily brought up to date by running the following command from the project root:

```bash
$ copier update --defaults --answers-file .copier-rs-answers.yml
```
When the `--defaults` option is used, copier update skips all previously answered questions and prompts only for newly introduced ones.
