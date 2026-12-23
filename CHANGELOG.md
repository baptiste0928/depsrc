# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.2] - 2026-12-23

### Changed

- Registry connections now prefer post-quantum key exchange.

### Security

- A crafted registry archive can no longer write files outside the store.
- Running `depsrc` from an untrusted directory can no longer execute commands from a git config found there.

## [0.1.1] - 2026-11-16

### Added

- pnpm [lockfile format v13](https://pnpm.io/settings/store#lockfileformat) is now properly parsed.

### Changed

- Lockfile parsing is more robust against unknown formats.
- Resolved version is now always printed on stderr.
- Prebuilt binaries are now released as `.tar.gz` archives.

## [0.1.0] - 2026-10-25

Initial release.

[Unreleased]: https://github.com/baptiste0928/depsrc/compare/v0.1.2...HEAD
[0.1.2]: https://github.com/baptiste0928/depsrc/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/baptiste0928/depsrc/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/baptiste0928/depsrc/releases/tag/v0.1.0
