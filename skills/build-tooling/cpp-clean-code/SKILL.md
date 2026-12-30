---
name: cpp-clean-code
description: >-
  Enforces modern, efficient C++20/23 architecture, memory safety, performance hygiene,
  build/link efficiency, and static quality gates. Mandates RAII and Rule of Zero/Five,
  smart pointers, string_view/span, zero-copy APIs, target-based CMake + Ninja + ccache/mold,
  ASan/UBSan/TSan CI checks, clang-format, clang-tidy, and strict file/function size limits.
---

# `cpp-clean-code` Skill: Modern, Efficient C++20/23 Standards

Enforces production standards for C++ projects. Code must be safe, fast by default, modular, warning-free, and backed by reproducible CMake builds and sanitizers.

---

## 1. Approval & Self-Healing Contract

Follow the Explicit Approval Protocol and Autonomous Self-Healing rules in `RULES.md`: explain **WHY**, **WHAT EFFECT**, and get approval before initial edits; once approved, fix any compiler, `clang-tidy`, test, sanitizer, or CI errors autonomously until green.

---

## 2. Zero Tolerance Rules (Non-Negotiable)

1. **No Raw Owning Memory**:
   - **Never** use owning raw `new`/`delete` or `malloc`/`free`.
   - Use value semantics first, then `std::unique_ptr`, and `std::shared_ptr` only for genuine shared ownership.
   - Raw pointers and references represent strictly non-owning borrows.
2. **No Unsafe Casts or Implicit Narrowing**:
   - **Never** use C-style casts `(T)x`. Use `static_cast`, `std::bit_cast`, or explicit checked conversions.
   - Avoid `reinterpret_cast` and `const_cast` unless isolated behind a documented low-level boundary.
3. **Header Hygiene**:
   - **Never** write `using namespace std;` in headers (`.hpp`/`.h`).
   - Always use `#pragma once` (or consistent include guards) and include what you use directly.
   - Forward-declare types in headers where complete definitions are unnecessary to cut compile times.
4. **Zero Compiler Warnings & No Blind Suppressions**:
   - Compile with `-Wall -Wextra -Wpedantic -Wconversion -Wshadow -Werror` (or `/W4 /WX` on MSVC).
   - **Never** add `#pragma clang diagnostic ignored`, `#pragma GCC diagnostic ignored`, or `NOLINT` without a specific upstream reason comment.
5. **Zero Undefined Behavior & Dead Code**:
   - Initialize all variables and class members at declaration.
   - Delete unused headers, dead variables, unreachable branches, and obsolete code immediately.

---

## 3. Efficiency & Performance Rules (Default Habits)

1. **Value Semantics, Move Semantics & Rule of Zero**:
   - Prefer Rule of Zero: rely on RAII members (`std::string`, `std::vector`, `std::unique_ptr`) instead of hand-writing destructors or copy/move ops.
   - When a custom resource wrapper requires one special member, apply the Rule of Five explicitly (`noexcept` move constructor/assignment).
   - Return values directly (RVO/NRVO); do not wrap local return values in `std::move(...)`.
2. **Avoid Unnecessary Copies & Allocations**:
   - Accept read-only strings as `std::string_view` and contiguous buffers as `std::span<const T>` (when non-owning and null-termination is not required).
   - Pass cheap trivially copyable types (`<= 2 * sizeof(void*)`) by value; pass larger types by `const T&` or sink-by-value with `std::move` when taking ownership.
   - Call `container.reserve(n)` before loops with a known or estimable size; prefer `emplace_back` when constructing in place.
   - Avoid allocating inside tight loops; reuse scratch buffers or arena/stack storage (`std::array`, small-buffer types).
3. **Cache-Friendly Data Structures**:
   - Default to `std::vector` and `std::array` over `std::list`, `std::deque`, or node-based maps on hot paths.
   - Consider flat/open-addressed maps (or sorted `std::vector` + binary search) when profiling shows `std::unordered_map` cache misses dominate.
   - Keep hot fields compact and grouped together to minimize padding and cache-line splits.
4. **Compile-Time Evaluation & Clear Contracts**:
   - Mark pure compile-time helpers and constants `constexpr` (or `consteval` when compile-time only).
   - Mark error codes, handles, and pure query functions `[[nodiscard]]`.
   - Use `std::expected<T, E>` (C++23) or explicit status/optional types for recoverable errors instead of throwing on hot paths.
5. **Measure Before Micro-Optimizing**:
   - Never guess bottlenecks. Profile Release builds with `perf record`/`perf report`, Google Benchmark, or Tracy before rewriting clear code for speed.
   - Keep virtual dispatch and `std::function` off tight inner loops; use templates, concepts, or `std::variant` when static polymorphism fits cleanly.

---

## 4. Quantitative Size Limits & Modularity

Keep headers, implementation files, and functions small to improve both readability and incremental compile speed:

| Metric | Soft Limit | Hard Limit | Action if Exceeded |
| :--- | :--- | :--- | :--- |
| **File Length** | 300 lines | **400 lines** | Split into cohesive headers/translation units |
| **Function Length** | 40 lines | **60 lines** | Extract private helpers or free functions in anonymous namespace |
| **Function Parameters** | 1–3 parameters | **4 parameters** | Group inputs into a config/options struct |
| **Nesting Depth** | 2 levels | **3 levels** | Guard clauses, early returns, helper decomposition |
| **Files per Folder** | 3–5 files | **7 files** | Subdivide into role-based subdirectories |

---

## 5. Role-Based Folder Architecture

Organize projects by architectural role and keep public headers distinct from internal code:

```text
CMakeLists.txt
CMakePresets.json
include/<project>/
├── domain/          # Pure types, value objects, interfaces (no OS/network I/O)
├── infra/           # Filesystem, OS, storage, platform adapters
├── api/             # Network/IPC clients and protocol DTOs
└── cli/             # Argument parsing and command dispatch
src/
├── main.cpp         # Minimal entrypoint only
├── domain/
├── infra/
├── api/
└── cli/
tests/               # Unit and integration tests (Catch2 / GoogleTest)
```

- Keep heavy template bodies out of widely included headers when explicit instantiation or `.cpp` definitions suffice.
- Keep `domain/` free of OS, filesystem, and network dependencies.

---

## 6. Build, Link & CI Efficiency

1. **Modern Target-Based CMake (3.20+)**:
   - Configure properties on targets (`target_include_directories`, `target_compile_options`, `target_link_libraries`) with `PRIVATE`/`PUBLIC`/`INTERFACE`, never global directory commands.
   - Set `CMAKE_EXPORT_COMPILE_COMMANDS ON` so `clang-tidy` and `clangd` share exact flags.
   - Provide `CMakePresets.json` for `debug`, `asan-ubsan`, `tsan`, and `release` presets.
2. **Faster Compiles & Links**:
   - Use Ninja (`-G Ninja`) instead of Make for parallel builds.
   - Enable compiler caching via `ccache` or `sccache` (`CMAKE_CXX_COMPILER_LAUNCHER`).
   - Use `mold` or `lld` on Linux (`-fuse-ld=mold` / `-fuse-ld=lld`).
   - Enable precompiled headers (`target_precompile_headers`) only for stable, heavy standard/third-party headers.
3. **Release Profile**:
   - Use `-O3` (or `-Os`/`-Oz` for size-sensitive tools), `-DNDEBUG`, interprocedural optimization (`CMAKE_INTERPROCEDURAL_OPTIMIZATION`), and symbol stripping for release artifacts.
   - Strip build bloat with `-ffunction-sections -fdata-sections -Wl,--gc-sections` on Linux.
4. **Sanitizers & CI Offloading**:
   - Run `clang-format --dry-run --Werror`, `clang-tidy`, and `ctest --output-on-failure` under `-fsanitize=address,undefined` (and a separate TSan job for concurrent code) in `.github/workflows/ci.yml`.
   - Add `paths-ignore: ['**.md', 'assets/**', 'LICENSE']` to `ci.yml` so docs commits do not waste runner minutes.
   - Prefer GitHub Actions CI over heavy local clean rebuilds when iterating on large C++ targets.

---

## 7. Pre-Commit Quality Gates (Not Runtime Verification)

```bash
# Format check
find include src tests -name '*.[ch]pp' -o -name '*.h' | xargs clang-format --dry-run --Werror

# Configure, build, and test (ASan + UBSan preset)
cmake --preset asan-ubsan
cmake --build --preset asan-ubsan
ctest --preset asan-ubsan --output-on-failure

# Static analysis
clang-tidy -p build/asan-ubsan src/**/*.cpp
```

> These are quality gates only. Verify changed behavior by actually running the compiled binary/CLI/UI with real inputs and inspecting outputs, exit codes, and side effects per `systematic-code-verification`.
