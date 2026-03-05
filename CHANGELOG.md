# CHANGELOG

## [Unreleased] - 2026-03-05T14:20:00+01:00

### Changed
- dtc-core: Removed padding support for encryption/decryption. The core API now operates in exact (no-padding) mode; encrypt/decrypt are exact inverses for identical inputs and keys. This is a breaking change for callers that relied on padding-related behavior.
- dtc-cli: Removed CLI flags `--no-pad` and `--pad-char` and made `--key1` and `--key2` required arguments. CLI enforces mandatory normalization on `encrypt` and produces canonical ciphertext.

### Added
- dtc-egui: New UI crate scaffold using `egui`/`eframe` v0.33 with basic Encrypt/Decrypt UI and docs templates.

### Fixed
- Updated tests and examples to reflect no-padding default and mandatory normalization.
- Fixed multiple unicode escape sequences and clippy lints in the workspace.

### Notes
- If you depended on padding-based behavior, migrate by explicitly adding metadata (e.g., original-length prefix) to the plaintext before encrypting, or store original data externally.
- For exact round-trip with padding semantics, consider implementing an explicit wrapper that stores message length in front of ciphertext.


