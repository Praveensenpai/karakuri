---
name: rust-style-python
description: >-
  Enforces Rust/Go-style error handling for Python scripts and modules, where failures are explicit
  typed values instead of surprise exceptions mid-run. Mandates Result/Option types, boundary-only
  exception conversion, exhaustive matching, structured error context, exit-code mapping in main,
  and mypy --strict compliance. Activate for any Python code touching files, network, subprocesses,
  parsing, or concurrency where reliability matters.
---

# `rust-style-python` Skill: Explicit, Typed Error Handling

Write Python the way Rust and Go are written: every failure path is explicit, typed, and handled at the boundary rather than raised as a surprise exception deep inside core logic.

---

## 1. Failure-Mode Analysis (Before Coding)

Before writing functions that touch files, network, subprocesses, parsing, or concurrency, list each operation and its failure modes in a short table:
- Invalid input / malformed payload -> typed validation error (`Err(ValidationError)`)
- Missing resource / permission denied / timeout -> typed I/O or transport error
- Interrupted process (`KeyboardInterrupt`) -> exit code `130`

---

## 2. Typed `Result` and `Option` Values

Functions that can fail return `Result[T, E]` (never bare `None` on failure or untyped `Exception`). Use either `returns.result.Result` or a minimal frozen dataclass pair:

```python
from dataclasses import dataclass
from typing import Generic, TypeVar

T = TypeVar("T")
E = TypeVar("E")

@dataclass(frozen=True, slots=True)
class Ok(Generic[T]):
    value: T

@dataclass(frozen=True, slots=True)
class Err(Generic[E]):
    error: E

Result = Ok[T] | Err[E]
```

Use `T | None` strictly for "absent optional value" (never to signal an error).

---

## 3. Domain Error Types (Discriminated Unions)

Model errors as frozen dataclasses grouped into a `Union` so callers can match exhaustively:

```python
@dataclass(frozen=True, slots=True)
class NotFoundError:
    path: Path

@dataclass(frozen=True, slots=True)
class ParseError:
    source: str
    detail: str

@dataclass(frozen=True, slots=True)
class SubprocessError:
    cmd: tuple[str, ...]
    returncode: int
    stderr: str

AppError = NotFoundError | ParseError | SubprocessError
```

---

## 4. Boundary-Only `try / except`

`try / except` lives **only** in thin boundary adapters (disk, HTTP, subprocess, JSON/TOML parsing) and `main`. Core domain functions are pure and never raise or catch exceptions:

```python
def read_text_file(path: Path) -> Result[str, NotFoundError | ParseError]:
    try:
        return Ok(path.read_text(encoding="utf-8"))
    except FileNotFoundError:
        return Err(NotFoundError(path=path))
    except UnicodeDecodeError as exc:
        return Err(ParseError(source=str(path), detail=str(exc)))
```

Never catch bare `Exception` inside core logic or swallow errors silently.

---

## 5. Exhaustive `match` Handling

Handle every error variant explicitly using structural pattern matching (`match` / `case` with `assert_never` from `typing` on the default branch when needed):

```python
match read_text_file(config_path):
    case Ok(raw):
        return parse_config(raw)
    case Err(err):
        return Err(err)
```

---

## 6. Structured Error Context

Attach context (`operation`, `path`, `url`, `field`) when wrapping lower-level failures rather than passing bare strings. Keep original details in structured fields so logs stay machine-readable.

---

## 7. Subprocesses, Timeouts & External I/O

- Always pass explicit `timeout=...` on network requests and `subprocess.run(..., check=False, capture_output=True, text=True, timeout=...)`.
- Check `returncode != 0` explicitly and return `Err(SubprocessError(...))`.
- Use context managers (`with`) for files, locks, and connections so cleanup is deterministic even on `Err`.

---

## 8. Pure Core Logic

Separate pure transformations (validation, scoring, formatting, diffing) from I/O boundaries. Core functions accept parsed domain values and return `Result[T, DomainError]` without side effects.

---

## 9. Entrypoint & Exit-Code Mapping

`main(argv: list[str]) -> int` returns an exit code, and the entry is `if __name__ == "__main__": raise SystemExit(main(sys.argv[1:]))`.
- `main` is the only place that maps `Err` to a log line and an exit code: `0` ok, `1` runtime error, `2` usage/validation error, `130` interrupted.
- One last-resort `try/except BaseException` in `main` logs the full traceback and returns nonzero. It is a safety net, never normal control flow.

---

## 10. Logging

- Structured logging (`logging` with `extra=` key/values, or `structlog`).
- Log each error once, at the boundary that handles it, not at every layer it passes through.
- No `print` for diagnostics.

---

## 11. Typing and Tooling

Full type hints everywhere, no `Any` unless justified in a comment. Code must pass `mypy --strict` (or `pyright --strict`) and `ruff`.

```toml
[tool.mypy]
strict = true
warn_unreachable = true

[tool.ruff]
target-version = "py312"

[tool.ruff.lint]
select = ["E", "F", "B", "BLE", "TRY", "ERA", "S", "SIM", "UP", "RET", "PL", "ANN"]
```

---

## 12. Tests

- `pytest` tests for every `Err` path, not just the happy path: malformed input, missing file, permission denied, timeout, partial failure, empty input, huge input, unicode edge cases.
- Use `hypothesis` for parsers and validators.

---

## 13. Output Format

Deliver in this order:

1. Failure-mode analysis (the pre-code table)
2. Error type definitions
3. Result/Option helpers (skip if using `returns`)
4. Boundary functions (I/O, parsing) returning `Result`
5. Pure core logic
6. `main` with exit-code mapping
7. `pyproject.toml` tooling config
8. Tests
9. A short failure-mode table: failure -> error variant -> how it's handled

---

## 14. Hard Constraints

- No `try/except` in core logic. It lives only in boundary functions and `main`.
- No exceptions for control flow.
- If a user requirement conflicts with these rules (for example, they want a quick `sys.exit` in the middle of a helper), point it out and propose the closest compliant alternative rather than silently breaking the rules.
- Match the scope to the task: a 30-line script still gets typed errors and a `main` with exit codes, but does not need an elaborate framework. Skip sections that genuinely don't apply (no concurrency means no concurrency section) and say so.
