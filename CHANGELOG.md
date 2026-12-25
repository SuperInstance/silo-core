# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.2] - 2026-12-25

### Documentation

- README: install instructions, the latest version, and a version history.

## [0.1.1] - 2026-12-25

### Changed
- `convolve` adds up a whole row of ordinary numbers and takes them mod 3 once at the end, instead of reducing every
  product as it goes. The results are the same; the arithmetic per convolution is much less work.

### Compatibility
- The public API is unchanged. `cargo semver-checks` against 0.1.0 reports that no version bump is required beyond
  this one: 208 checks pass.

[0.1.1]: https://github.com/SuperInstance/silo-core/compare/v0.1.0...v0.1.1
