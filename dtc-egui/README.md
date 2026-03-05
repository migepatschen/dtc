dtc-egui
========

This crate provides an egui/eframe-based GUI for the dtc project. It is a small sandbox app that demonstrates basic encryption/decryption UI flows and will call into `dtc-core` in later iterations.

Run
---

cargo run -p dtc-egui --release

Notes
-----
- `eframe` and `egui` are pinned to v0.33 in the workspace Cargo.toml.
- This crate intentionally keeps UI logic simple; encryption calls are placeholders until `dtc-core` APIs are integrated.

