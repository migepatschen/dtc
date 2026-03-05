Development Guide

How to contribute UI changes

1. Run `cargo run -p dtc-egui` to launch the app locally.
2. Keep UI code in `dtc-egui/src/` and tests in `dtc-egui/tests/`.
3. Follow Rustfmt and Clippy rules. Run `cargo clippy --all -- -D warnings` before submitting.
4. When adding new workspace dependencies, add them to the root `Cargo.toml` in `[workspace.dependencies]`.

Checklist for PRs

- [ ] UI spec updated
- [ ] Tests added for any non-trivial transformation
- [ ] Clippy and rustfmt clean
- [ ] README updated if behavior changes

