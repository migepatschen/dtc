UI Specification Template

Purpose
-------
Describe the UI's high-level goals and constraints. Mention: pad mode removed, CLI normalization mandatory, no interactive key prompting.

Target Platform
---------------
- Windows (primary)
- Linux (secondary)
- Web (secondary, via eframe's web support)
- egui/eframe v0.33

Components
----------
- Top bar: app name, help
- Left panel: recent files, open file
- Central panel: input text editor, key field, Encrypt/Decrypt buttons, output editor
- Bottom status bar: last action, validation messages

User Flows
----------
- Open file -> shows content in Input
- Enter key (text) -> normalization applied automatically on Encrypt
- Press Encrypt -> output shows ciphertext (no pad mode)
- Press Decrypt -> output shows plaintext (requires exact key)

Data Model
----------
- input: String
- key: String (normalized on encrypt)
- output: String
- settings: { normalize_on_encrypt: true }

Validation Rules
----------------
- Key must be non-empty for encrypt/decrypt
- Normalization transforms keys to uppercase letters only, removes spaces (define exact rules here)

Accessibility
-------------
- Support font scaling and keyboard navigation

Persistence
-----------
- Persist window size and last opened file path via eframe storage

Testing
-------
- Unit tests for normalization and data flow
- Manual integration tests with sample vectors from `dtc-core`

