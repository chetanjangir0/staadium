# AGENTS.md — Staadium (`openstaadpy` to Rust Port)

Guidance for AI coding agents working on **Staadium**, a Rust port of Bentley Systems' [`openstaadpy`](https://github.com/BentleySystems/openstaadpy) (the Python COM automation wrapper for STAAD.Pro's OpenSTAAD API).

---

## 1. Environment & Workspace Context (WSL + Windows COM)

- **Workspace Location:** This repository lives on **WSL (Linux)** at `/home/chetan/projects/staadium`.
- **Target Runtime Reality:** OpenSTAAD / STAAD.Pro is a **Windows-only COM out-of-process automation server**. Native Linux (`x86_64-unknown-linux-gnu`) binaries **cannot** invoke Windows COM directly.
- **Practical Implications for Agents:**
  - Keep source files and Cargo builds on the WSL Linux filesystem (not `/mnt/c/...`) for acceptable I/O performance.
  - Pure-Rust logic, mock/trait unit tests, `cargo fmt`, and host-compatible checks run directly in WSL.
  - Windows COM code (`windows` crate, `IDispatch`, `VARIANT`, `SAFEARRAY`, `CoInitializeEx`) must compile against a Windows target (`x86_64-pc-windows-msvc` via `flake.nix` + `cargo-xwin`) and requires a live Windows STAAD.Pro instance for end-to-end COM integration tests.
  - **Nix Flake Toolchain (NixOS-WSL):** System `rustc`/`cargo` on WSL only includes Linux targets. Always use `nix develop --command ...` for Windows cross-compilation (`x86_64-pc-windows-msvc` + `cargo-xwin` + `clang`/`lld`, cached under `.xwin-cache/`).
  - **WSL Interop Guardrail:** When invoking Windows `.exe` binaries from non-interactive WSL shells, always redirect stdin (`< /dev/null`) so Windows console apps do not hang waiting on input handles.
  - **Path & Line-Ending Hygiene:** Be explicit about Windows vs. WSL path translation when passing `.std` model paths to OpenSTAAD COM APIs (e.g., `open_file(filepath)` expects a Windows path), and respect `.gitattributes` / LF vs. CRLF conventions.
  - **Do not guess environment capabilities:** Check what toolchains (`nix develop`, `cargo-xwin`, WSL interop) are actually present before assuming a build/test command will run.

### Using OpenSTAAD MCP (`openstaad-mcp`) as a Porting Oracle

The user has Bentley's OpenSTAAD MCP server (`BentleySystems/openstaad-mcp`, exposing `discover_api`, `read_skills`, `list_instances`, `get_status`, and `execute_code`) installed on the Windows/client side. When those MCP tools are available in the active session, use them as a **live reference and differential-testing oracle**—not as a runtime dependency of `staadium`:

- **API & Skill Discovery:** Query `discover_api` and `read_skills` to inspect OpenSTAAD API conventions, parameter signatures, units, and flags before designing Rust wrappers.
- **Live COM Ground Truth (Bridging WSL -> Windows):** Use `list_instances`, `get_status`, and read-only `execute_code` checks against a running Windows STAAD.Pro instance to observe actual COM inputs/outputs, `SAFEARRAY` / `VARIANT` shapes, and status codes, and to capture realistic fixtures for Rust tests.
- **Separating Wrapper Bugs from COM Behavior:** When an `openstaadpy` method behaves strangely (see Section 6), compare `openstaadpy` against raw `comtypes` in `execute_code` to verify whether the bug is in `openstaadpy` or STAAD.Pro itself, then document any confirmed upstream bug.
- **Safety & Session Guardrails:**
  - Verify whether `openstaad-mcp` tools are actually connected to the current session (WSL sessions may not have Windows MCP tools exposed unless bridged).
  - **Read-only by default:** Never run model-mutating `execute_code` scripts (modifying geometry/loads/properties, running analysis, or saving over `.std` files) against a live user model without explicit user confirmation or a dedicated scratch test model.
  - `openstaad-mcp` complements—never replaces—compiling and testing the Rust crate(s) for Windows.

---

## 2. Mandatory Decision Gate (CRITICAL)

The AI assistant **MUST NOT** unilaterally make architectural, structural, or strategic decisions.

Whenever a design fork or trade-off arises, the AI **MUST**:

1. **Stop immediately before writing or modifying code.**
2. **Present the options clearly** (`Option A` vs. `Option B`, and `Option C` if warranted), detailing:
   - **Pros & cons**
   - **Performance and UX / ergonomics trade-offs**
   - **Recommended approach (and why)**
3. **Wait for the user's explicit confirmation** before proceeding with the implementation.

### Examples That Always Trigger the Decision Gate
- Crate/workspace layout (single crate vs. workspace split such as core traits, COM backend, CLI/bindings).
- COM binding strategy (`windows` crate raw `IDispatch::Invoke` vs. typed COM interfaces/typelib generation vs. codegen).
- COM threading & lifecycle model (STA apartment ownership, `Send`/`Sync` boundaries, sync vs. async wrappers).
- Testability architecture (trait abstraction + mock COM backend for WSL testing vs. `#[cfg(windows)]`-only tests).
- Public Rust API design (matching `openstaadpy` `PascalCase` names vs. idiomatic `snake_case`, typed structs/enums vs. raw tuples/status codes).
- Error model (custom `thiserror` error hierarchy, COM `HRESULT` vs. OpenSTAAD integer error code mapping).
- Adding new dependencies to `Cargo.toml`, introducing `unsafe` abstractions, or resolving upstream `openstaadpy` bugs where Rust behavior diverges from Python.

---

## 3. Build, Lint & Quality Gate Commands

Run these checks before considering any task or commit complete:

- **Format check:** `cargo fmt --all -- --check`
- **Strict lints (host):** `cargo clippy --workspace --all-targets --all-features -- -D warnings`
- **Host tests (pure-Rust / mocked seams):** `cargo test --workspace --all-features`
- **Windows target lints & build (via Nix flake):**
  - `nix develop --command cargo xwin clippy --workspace --all-targets --all-features --target x86_64-pc-windows-msvc -- -D warnings`
  - `nix develop --command cargo xwin build --workspace --target x86_64-pc-windows-msvc`
- **Feature matrix:** Ensure `--no-default-features` and `--all-features` both compile cleanly on both Linux and `x86_64-pc-windows-msvc`.
- **Live STAAD.Pro smoke test:** `nix develop --command cargo xwin build --example smoke_geometry --target x86_64-pc-windows-msvc` (run the resulting `.exe` on Windows with a scratch `.std` model open).

### Locked-In Workspace Architecture

- **Crates:** `staadium-core` (`#![forbid(unsafe_code)]`, domain types, `thiserror` `Error`, `ComTransport`/`ComObject` seam, `MockTransport`), `staadium-com` (isolated `unsafe` Windows `IDispatch` + `SAFEARRAY` + STA `CoInitializeEx` backend), and `staadium` (public facade re-exporting `staadium-core` and wiring `staadium-com`).
- **API & Threading:** Synchronous, thread-pinned (`!Send` / `!Sync`) client; idiomatic `snake_case` methods with typed structs/enums and `#[doc(alias = "...")]` for `OpenSTAAD` names; optional `serde` and `mock` features.
- **Upstream Baseline & Parity:** Target baseline commit and module/method parity are tracked in `UPSTREAM_PARITY.md` (`BentleySystems/openstaadpy` `26.0.1.14` @ `233a74351e4903c0e0fc01bd1ef6ad11b584b87a`). Update `UPSTREAM_PARITY.md` in each porting or upstream-sync commit.
- **Upstream Bugs:** Logged in `UPSTREAM_BUGS.md`; never replicate `openstaadpy` wrapper bugs.

---

## 4. Rust Porting Standards & Idioms

Derived from proven large-scale Rust ports (e.g., Anthropic's Python-to-Rust port, Turso, `codex-rs`, `ruff`/`uv`):

### Idiomatic Translation (Avoid Literal Transliteration)
- **Port semantics, not Python quirks:** Model OpenSTAAD's actual COM contract cleanly in Rust rather than copying Python's dynamic patterns verbatim.
- **Out-parameters -> Return values:** COM `[out]` parameters (e.g., `SAFEARRAY` lists, node coordinates, load details) must become idiomatic Rust return values (`Vec<T>`, structs, or tuples), not `&mut` out-params unless there is a clear zero-allocation buffer reuse reason approved by the user.
- **Null / Error codes -> `Option<T>` & `Result<T, E>`:** Replace `None`, sentinel integers, and negative status returns with `Option<T>` and typed `Result<T, Error>` (using `thiserror` in library crates).
- **No panics in library code:** Never use `.unwrap()`, `.expect()`, or `panic!` in library paths. Propagate errors with `?` or structured early returns (`let ... else`).
- **Borrowing over cloning:** Prefer `&str`, `&[T]`, and borrowed views over unnecessary `.clone()` or heap allocations.
- **Exhaustive matching:** Match enum variants and status codes explicitly. Avoid lazy `_ =>` catch-alls that silently swallow new or unexpected variants.

### `unsafe` & COM Boundary Discipline
- **Minimize and isolate `unsafe`:** Keep all FFI / COM `unsafe` code (`IDispatch`, `VARIANT`, `SAFEARRAY`, `BSTR`, `CoInitializeEx`) strictly quarantined inside a dedicated low-level COM layer. Safe public wrappers must have zero `unsafe` in user-facing modules.
- **Mandatory `// SAFETY:` comments:** Every `unsafe` block must include a concrete `// SAFETY:` comment documenting pointer validity, COM apartment guarantees, `VARIANT`/`SAFEARRAY` ownership, and lifetime invariants.

### Code Integrity & Anti-Shortcut Rules
- **Never fake tests or silence checks:** Never hardcode expected values, weaken assertions, or insert `#[allow(clippy::...)]` without an explicit technical justification.
- **Fix root causes, not symptoms:** Do not paper over COM marshaling or ownership bugs with retries or silent fallbacks.
- **Dependency discipline:** Never manually edit `Cargo.lock`. Ask before adding new crates to `Cargo.toml`.
- **No emojis in code or comments:** Keep identifiers, log strings, comments, and docs plain ASCII/standard technical text.
- **Continuous rule refinement:** Whenever a mistake or subtle COM pitfall is discovered and fixed, encode it as a test, lint, or rule in `AGENTS.md` so it cannot recur:
  - Several `OpenSTAAD` boolean-returning COM methods (`NewSTAADFile`, `SetInputUnits`, `SaveModel`) return `VT_I4(-1)` (`VARIANT_TRUE`); use `check_com_bool_return` rather than treating `< 0` as an `OpenSTAAD` error code.
  - `StaadPro.OpenSTAAD` is a single-instance LocalServer (`CoCreateInstance` attaches to an active `Bentley.Staad.exe` if one is already running), and `NewSTAADFile`/`OpenSTAADFile`/post-analysis result loading finish asynchronously on the STAAD UI thread.
  - `CoGetObject` rejects `.std` paths (`HRESULT 0x800401e6`); open `.std` models via `OpenSTAADFile` on a connected `IDispatch` root.

---

## 5. Git Practices for Agentic Rust Ports

Follow disciplined, incremental Git workflows proven in high-velocity agentic Rust ports:

1. **Atomic, Single-Seam Commits:**
   - Port **one module, subsystem, or vertical slice at a time** (e.g., COM connection/root -> `geometry` -> `load` -> `output`).
   - Every commit must compile cleanly and pass `cargo fmt`, `cargo clippy ... -D warnings`, and relevant tests. Never bundle massive multi-module rewrites into a single commit.
2. **Test-First Seam Workflow:**
   - First document/capture the exact upstream `openstaadpy` + OpenSTAAD COM behavior and write unit/fixture/integration tests for the seam.
   - Implement the minimal safe Rust code to pass those tests.
   - Verify parity (and explicitly flag any upstream bugs found — see Section 6) before committing.
3. **Commit Message Convention:**
   - Use structured Conventional Commits referencing the upstream module/method:
     - `port(load): implement GetEnvelopeIDs and GetLoadListfromLoadEnvelope`
     - `fix(com): handle empty VT_ARRAY SAFEARRAY bounds safely`
     - `test(geometry): add fixture tests for node and beam queries`
     - `docs(bugs): document upstream osload envelope return bug`
4. **Workspace State Verification:**
   - Run `git status --short --branch` and review `git diff` before starting work and before every commit.
   - Never commit `target/`, compiled `.exe`/`.pdb` artifacts, scratch files, credentials, or proprietary Bentley binaries / un-sanitized `.std` models.
5. **Strict Git Safety Bans:**
   - **NEVER** run destructive or history-rewriting commands (`git reset --hard`, `git clean -fd`, `git push --force`, `git rebase` on shared branches).
   - **NEVER** use `git stash` / `git stash pop` or delete/modify branches, worktrees, or in-progress user experiments unless explicitly instructed by the user.

---

## 6. Upstream `openstaadpy` Bug Policy & Known Bugs

### Mandatory Bug Discovery & Documentation Rule
`openstaadpy` contains real bugs in its Python COM wrappers. **Do not blindly replicate wrapper bugs** under the guise of "parity." When porting a module:
1. Verify what the underlying OpenSTAAD COM method actually accepts and returns (types, `[in]`/`[out]` `VARIANT` arrays, status codes), rather than trusting the Python wrapper's return statement alone.
2. If you encounter any bug, discrepancy, wrong return value, type mismatch, or broken `SAFEARRAY` handling in `openstaadpy`:
   - **Document it immediately** (using the exact report structure below — in a project bug log such as `UPSTREAM_BUGS.md` once the user approves creating it, and report it directly to the user).
   - **Stop at the Decision Gate** if resolving the bug introduces a non-obvious design or compatibility choice.

---

### Known Upstream Bug #1 (Canonical Format & Seed Report)

> Use this exact structure when documenting newly discovered upstream `openstaadpy` bugs.

````markdown
# [bug] openstaadpy: `GetEnvelopeIDs` / `GetLoadListfromLoadEnvelope` return the status code instead of the load-case array

**Label:** bug

**Posted:** Bentley Communities — <https://bentleysystems.service-now.com/community?id=community_question&sys_id=b0bf0a84879cdb50cbbf0fa6cebb35c1>

## Versions
- openstaadpy **26.0.1.14**
- STAAD.Pro **26.00.01.491** (OpenSTAAD 26)
- Python 3.13, Windows 11

## Summary
Two load-envelope getters in `os_analytical/osload.py` build and pass their
pre-sized `[out] VARIANT` SAFEARRAY correctly, but then **return the integer
status code instead of the filled array**. As a result:
- `Load.GetEnvelopeIDs()` returns a bare scalar instead of the list of envelope IDs.
- `Load.GetLoadListfromLoadEnvelope(envNo)` raises `TypeError: 'int' object is not iterable`.

`Load.GetEnvelopeCount()` and `Load.GetLoadEnvelopeDetails()` (plain `long&`
out-params) work correctly, which confirms STAAD itself is returning the data —
only these two array wrappers discard it.

## Steps to reproduce
Open a model that defines at least one load envelope (e.g. two envelopes, a
Strength envelope with 49 primary/combination cases and a Serviceability
envelope with 25), then:

```python
from openstaadpy import os_analytical
s = os_analytical.connect()

print(s.Load.GetEnvelopeCount())            # 2                 (correct)
print(s.Load.GetLoadEnvelopeDetails(1))     # (5, 49)           (correct: type, n_cases)
print(s.Load.GetEnvelopeIDs())              # 1                 (WRONG: expected [1, 2])
print(s.Load.GetLoadListfromLoadEnvelope(1))# TypeError inside the wrapper
```

## Expected vs actual
| Call | Expected | Actual |
|---|---|---|
| `GetEnvelopeIDs()` | `[1, 2]` | `1` (scalar status code) |
| `GetLoadListfromLoadEnvelope(1)` | `[1001, 1002, …, 1049]` | `TypeError: 'int' object is not iterable` |

## Error message
```
TypeError: 'int' object is not iterable
  at list(retval)  in GetLoadListfromLoadEnvelope
```

## Root cause
In `os_analytical/osload.py`, both methods mirror the working array getters
(`GetPrimaryLoadCaseNumbers`, `GetLoadCombinationCaseNumbers`) in how they
allocate the VARIANT array, but return the wrong value at the end:

```python
# GetEnvelopeIDs (current)
retVal = self._load.GetEnvelopeIDs(EnvelopeIdList)
if retVal < 0:
    raise_os_error_if_error_code(retVal)
return retVal                       # <-- returns status code, not EnvelopeIdList[0]
```
```python
# GetLoadListfromLoadEnvelope (current)
retval = self._load.GetLoadListfromLoadEnvelope(EnvNo, LoadCaseList)
if retval < 0:
    raise_os_error_if_error_code(retval)
if retval <= 0:
    return []
return list(retval)                 # <-- list(int) -> TypeError
```

Compare the working `GetPrimaryLoadCaseNumbers`, which returns
`list(primaryLoadCaseIdArray[0])` — the filled array, not `retVal`.

## Proposed fix
```python
# GetEnvelopeIDs
     EnvelopeIDCount = self._load.GetEnvelopeCount()
+    if EnvelopeIDCount <= 0:
+        return []
     EnvelopeId_safe_list = make_safe_array_long(EnvelopeIDCount)
     ...
-    return retVal
+    return list(EnvelopeIdList[0])
```
```python
# GetLoadListfromLoadEnvelope
     LoadEnvelopeDetails = self.GetLoadEnvelopeDetails(EnvNo)
+    if LoadEnvelopeDetails[1] <= 0:
+        return []
     LoadCase_safe_list = make_safe_array_long(LoadEnvelopeDetails[1])
     ...
-    if retval <= 0:
-        return []
-    return list(retval)
+    return list(LoadCaseList[0])
```
(Guarding `<= 0` before `make_safe_array_long(...)` is critical: when `GetEnvelopeCount()` is `0` or an envelope has `0` cases, returning `[]` up front avoids allocating a 0-length `SAFEARRAY` or invoking the array-filling COM call on an empty range.)

Verified: reading `LoadCaseList[0]` / `EnvelopeIdList[0]` after the call returns
the correct arrays — the underlying OpenSTAAD COM call is filling them; only the
Python return statement is wrong.

## Impact
Any code that reads load envelopes through openstaadpy cannot enumerate
envelopes or get their load cases — it either gets a meaningless scalar or
crashes. Envelope-driven post-processing (design checks, result extraction per
envelope) is blocked. Workaround today is to drop to `comtypes` and read the
pre-sized SAFEARRAY by reference, which is what the fix above makes unnecessary.

## Minor, related (optional)
`GetPrimaryLoadCaseNumbers` returns `list(...[0])` while
`GetLoadCombinationCaseNumbers` returns the bare `...[0]` (a COM array, not a
`list`). Not a bug, but wrapping both in `list(...)` would make the return types
consistent.
````
