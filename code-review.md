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
  3. Ensure invalid argument paths always return non-zero exit codes.
- **Suggested test updates**:
  - Add integration test asserting missing key args returns failure status.

### 2) Padding mode conflicts with required exact round-trip behavior (`High`)
- **Where**: `dtc-core/src/double_transposition.rs:20-28`, `dtc-core/src/double_transposition.rs:279-284`, `dtc-cli/src/main.rs:60-71`, `dtc-cli/src/main.rs:125-133`
- **What**: The implementation supports pad/no-pad modes and strips trailing pad chars in decrypt when padding is enabled.
- **Why this is a problem**: This creates unavoidable ambiguity for plaintexts ending in the pad character and violates exact round-trip requirements.
- **Impact**: Lossy behavior in core API and extra CLI surface (`--no-pad`, `--pad-char`) that should not exist.
- **Change request**:
  1. Remove padding modes from `dtc-core` API and internals.
  2. Make encrypt/decrypt strictly length-preserving and exactly invertible.
  3. Remove `--no-pad` and `--pad-char` from CLI and docs/tests.
- **Suggested test updates**:
  - Add exact round-trip tests including plaintexts ending with `X` and arbitrary trailing characters.

### 3) README claims interactive key prompt that is not implemented and not required (`Medium`)
- **Where**: `dtc-cli/README.md:30`
- **What**: README states missing keys trigger interactive prompting.
- **Observed behavior**: No interactive prompt exists; app prints help and exits.
- **Why this is a problem**: Documentation diverges from behavior and from agreed non-interactive requirements.
- **Change request**:
  1. Remove interactive prompt wording from README.
  2. Explicitly document that keys are required CLI arguments.

### 4) CLI test assertions are partially permissive (`Low`)
- **Where**: `dtc-cli/tests/cli_integration.rs:62`, `dtc-cli/tests/cli_integration.rs:101`, `dtc-cli/tests/cli_integration.rs:130`
- **What**: Some tests use `contains(...)` for output checks.
- **Why this is a problem**: Can hide regressions if unexpected extra output is introduced.
- **Change request**:
  1. Prefer exact output assertions (allowing only terminal newline trimming where needed).
  2. Keep `contains` only for tests explicitly validating substring behavior.

## Confirmed Product Decisions
1. Pad mode is removed entirely to ensure exact round-trip behavior.
2. CLI normalization on encrypt is mandatory.
3. Interactive key prompting is out of scope; CLI remains non-interactive.

## Updated Execution Plan for Follow-up Agent
1. **Refactor core API first**: remove pad-mode types/branches and enforce exact invertibility.
2. **Simplify CLI surface**: remove padding-related flags and keep required `--key1`/`--key2` with non-zero failures.
3. **Align docs**: update `README.md`, `dtc-core/README.md`, and `dtc-cli/README.md` to reflect mandatory normalization and non-interactive usage.
4. **Rework tests**: remove pad-mode cases, add exact round-trip and stricter output assertions.
5. Run:
   - `cargo test --manifest-path C:\_DEV\dtc\Cargo.toml`
   - (Optional) `cargo clippy --workspace --all-targets -- -D warnings`

## Quick Wins
- Mark `--key1` and `--key2` as required in clap and remove manual success-exit help branch.
- Remove `--no-pad` and `--pad-char` parsing and related branches in `dtc-cli`.
- Remove pad-mode stripping logic from `dtc-core` decryption path.
- Update `dtc-cli/README.md` to remove interactive prompt statement and document required keys.
