# Code Review - dtc

## Metadata
- Reviewer: Copilot
- Executed at: 2026-03-03T13:56:47+01:00
- Workspace: `C:\_DEV\dtc`
- Scope: Full workspace review (`dtc-core`, `dtc-cli`, docs, tests)
- Verification run: `cargo test --manifest-path C:\_DEV\dtc\Cargo.toml` (all tests passed)

## Severity Legend
- `High`: likely user-visible incorrect behavior or misleading success state
- `Medium`: behavior surprises, data-loss risk in common usage, or weak validation
- `Low`: quality/maintainability/documentation issues that reduce confidence

## Findings (Ordered by Severity)

### 1) Invalid CLI usage exits with success code (`High`)
- **Where**: `dtc-cli/src/main.rs:103-109`, `dtc-cli/src/main.rs:24-33`
- **What**: `--key1` and `--key2` are configured as optional, then missing args trigger printing help and `std::process::exit(0)`.
- **Why this is a problem**: Missing required inputs are errors. Returning exit code `0` makes scripts/CI treat invalid invocations as success.
- **Impact**: Automation cannot reliably detect failure; UX is inconsistent with standard CLI behavior.
- **Change request**:
  1. Make `--key1` and `--key2` required at clap definition level.
  2. Remove manual `is_none` gate and `exit(0)` path.
  3. If custom handling is kept, return non-zero exit code for invalid arguments.
- **Suggested test updates**:
  - Add integration test asserting missing key args returns failure status.

### 2) README claims interactive key prompt that does not exist (`High`)
- **Where**: `dtc-cli/README.md:30`
- **What**: README says missing keys cause an interactive prompt.
- **Observed behavior**: No interactive prompt is implemented; app prints help and exits.
- **Why this is a problem**: Documented behavior diverges from implementation and can mislead users and other agents.
- **Change request**:
  1. Either implement interactive prompt for missing keys, or
  2. Update README to match current non-interactive behavior.
- **Suggested test updates**:
  - Add doc/behavior consistency check in CLI integration tests or a documentation task in release checklist.

### 3) Decryption with padding strips all trailing pad chars, causing data loss ambiguity (`Medium`)
- **Where**: `dtc-core/src/double_transposition.rs:279-284`
- **What**: In pad mode, decryption removes all trailing occurrences of the pad char.
- **Why this is a problem**: Plaintexts that legitimately end with the pad char (default `X`) cannot be recovered exactly.
- **Impact**: Lossy round-trip even when no normalization is used.
- **Change request**:
  1. Decide and document explicit policy: canonical lossy mode vs lossless mode.
  2. For lossless mode, include plaintext length metadata (or provide dedicated API) so only added padding is removed.
  3. At minimum, warn in docs that trailing pad characters in original plaintext are ambiguous/lost.
- **Suggested test updates**:
  - Add tests for plaintext ending in pad char (`"HELLOX"`, custom pad char endings).

### 4) `--pad-char` silently truncates multi-character input and is not validated against `--no-pad` (`Medium`)
- **Where**: `dtc-cli/src/main.rs:127-130`
- **What**: CLI accepts any string for `--pad-char` and silently uses only first character; `--pad-char` + `--no-pad` can be provided together without error.
- **Why this is a problem**: Hidden coercion causes surprising behavior; conflicting options should be rejected by argument parser.
- **Change request**:
  1. Enforce exactly one Unicode scalar for `--pad-char`.
  2. Add clap conflict rule between `--no-pad` and `--pad-char`.
  3. Return clear argument error when validation fails.
- **Suggested test updates**:
  - Add tests for `--pad-char "AB"` (should fail) and `--no-pad --pad-char X` (should fail).

### 5) Several CLI tests assert `contains(...)` instead of exact output (`Low`)
- **Where**: `dtc-cli/tests/cli_integration.rs:62`, `dtc-cli/tests/cli_integration.rs:101`, `dtc-cli/tests/cli_integration.rs:130`
- **What**: Tests allow partial matches for decrypted output.
- **Why this is a problem**: False positives possible if extra text/noise appears (warnings, debug text, accidental prefixes/suffixes).
- **Change request**:
  1. Compare normalized expected output exactly (after trimming newline where needed).
  2. Keep one `contains` test only when explicitly validating substring behavior.

## Open Questions / Assumptions
1. Is lossy behavior in pad mode an intentional product decision, or should exact round-trip be available by default?
2. Should CLI normalization on encrypt be mandatory, optional via flag, or moved entirely to caller control?
3. Is interactive key prompting still a requirement, or should CLI stay purely flag/stdin-driven?

## Recommended Execution Plan for Follow-up Agent
1. **Fix CLI argument contract first**: required keys, proper non-zero failures, option conflicts/validation.
2. **Align documentation** with implemented behavior immediately after CLI changes.
3. **Decide and implement pad-mode policy** (lossless option or explicit lossy warnings/tests).
4. **Harden test assertions** to exact outputs and add new negative tests for argument validation.
5. Run:
   - `cargo test --manifest-path C:\_DEV\dtc\Cargo.toml`
   - (Optional) `cargo clippy --workspace --all-targets -- -D warnings`

## Quick Wins
- Mark `--key1` and `--key2` as required in clap and remove manual exit branch.
- Add clap `conflicts_with` between `no-pad` and `pad-char`.
- Update `dtc-cli/README.md` line describing key prompts.
- Add regression tests for trailing-pad ambiguity and invalid pad-char input.

