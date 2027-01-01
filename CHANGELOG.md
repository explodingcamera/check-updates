# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [v0.8.2] - 2027-01-01

- Updated dependencies
- Increased MSRV to 1.100

## [v0.8.1] - 2026-12-01

### Fixed

- keep selection icon colors unchanged on cursor movement
- Allow request bodies up to 128MiB (Some packages like prisma are over 60MiB)

## [v0.8.0] - 2026-11-20

### Added

- Added minimum release age support. Loaded from your package managers config, can be overridden using `--min-publish-age` / `--ignore-publish-age`.

### Changed

- Removed `--cache`. Updates are now always fetched.

### Fixed

- Fixed Cargo MSRV checks for Rust versions without a patch component, such as `1.56`.

## [v0.7.0] - 2026-11-10

### Changed

- Install with `cargo install check-updates`. `check-updates-cli` remains as a deprecated compatibility package.
- Cargo and npm support are always enabled, replacing the `cargo` and `npm` feature flags.
- Shell completions support Bash, Fish, Zsh, and Elvish. PowerShell completions are no longer available.
- Dev, peer, build, and optional dependencies are labeled in update output.

### Fixed

- Fixed `failed to parse versions` warnings caused by unreadable Cargo index cache entries.
- `--cache no-cache` no longer revalidates against the local Cargo index cache.
- Dependencies listed in multiple sections can now be updated independently.
- Fixed updates for partial and wildcard Cargo requirements, and prevented downgrades.
- Fixed JavaScript manifest updates with nested objects and escaped keys.
- Fixed JavaScript workspace discovery in paths containing glob characters.
- Fixed overlapping spinner/log output and cursor restoration after interactive errors.

## [v0.6.0] - 2026-10-23

### Added

- Added `-b/--breaking` to include breaking dependency updates in automatic upgrades.

### Changed

- Interactive mode leaves breaking updates unchecked by default. `-u` and `-U` choose the newest non-breaking requirement update unless `--breaking` is set.
- `-U` now uses `npm update` or `pnpm update --no-save` to refresh installed JavaScript dependencies. Bun still uses `install`.
- Updated Rust dependencies, including `tame-index`.

### Security

- Updated TLS root certificates to remove distrusted eMudhra certificate authorities. This issue is not known to affect check-updates directly.

## [v0.5.0] - 2026-10-04

### Added

- Added dependency checks and manifest updates for npm, pnpm, and Bun projects, including workspaces.
- Added `cargo` and `npm` feature flags to the library and CLI.

## [v0.4.0] - 2026-07-03

### Added

- Added automatic toolchain-version-aware resolving, which can be disabled with `--ignore-toolchain-version`

### Fixed

- Fixed `--upgrade` running `cargo update` outside `--root`
- Fixed ordering of distinct units with the same package name

### Changed

- Rust crates are now fetched concurrently, improving performance for large workspaces
- Registry HTTP requests now have a timeout
- `aws-lc` is now used for TLS, replacing `openssl` for HTTP requests

## [v0.3.1] - 2026-05-10

### Changed

- Switched the sparse index integration from `crates-index` to `tame-index`
- Parallelized sparse index crate fetching

## [v0.3.0] - 2026-04-11

### Fixed

- Fixed an issue where spaces were being added around `=` in Cargo.toml

### Changed

- Switched to `reqwest` with `native-tls` for HTTP requests, replacing `curl` and `openssl`

## [v0.2.0] - 2026-03-25

### Added

- Added `-c` alias for `--compatible`
- Added crate aliases to cli output

### Changed

- Changed the default cache mode to `refresh`
- Fixed updates for `[target.'cfg(...)'.dependencies]` sections
- Fixed issue with workspace-inherited dependencies being incorrectly updated
- `-p/--package` now filters workspace packages

## [v0.1.0] - 2026-03-19

### Added

- Added `--cache <prefer-local|refresh|no-cache>` to control registry cache behavior.
- Added `--fail-on-updates` to exit with status code `2` when updates are available.
- Added a CLI usage section to the README with examples for core flows and common options (`-i/--interactive`, `-u/--update`, `-U/--upgrade`, `--compatible`, `--pre`, `-p/--package`, `--fail-on-updates`).

### Changed

- Cargo registry resolution now prefers local sparse index cache entries
- `--upgrade` now always runs `cargo update`, even when no version requirement changes are needed.
- Fixed renamed Cargo dependencies (e.g. `rand07 = { package = "rand", ... }`) being incorrectly treated as workspace-inherited dependencies during updates.
