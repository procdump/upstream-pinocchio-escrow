# Upstream Pinocchio Hello World

A simple escrow program used to test linking SBPF V0 binaries from upstream BPF and generating code coverage reports.


### Prerequisites

- `lcov` — install via your package manager (e.g. `brew install lcov` on macOS or `apt install lcov` on Debian/Ubuntu, or `dnf install lcov` on Fedora)

### Instructions

1. Clone and install the `sbpf-linker`:
   ```
   git clone https://github.com/blueshift-gg/sbpf-linker.git
   cd sbpf-linker
   cargo install --path .
   ```
2. Install `sbpf-coverage`:
   ```
   cargo install sbpf-coverage
   ```
3. Build with a nightly toolchain. LLVM 22 has been released and nightly is working correctly:
   ```
   cargo +nightly build-bpf
   ```
   If you experience issues, nightly `2026-01-28` is known to work:
   ```
   cargo +nightly-2026-01-28 build-bpf
   ```
3. `cargo test`
4. Generate code coverage:
   ```
   sbpf-coverage --src-path=$PWD/src --sbf-path=$PWD/target/bpfel-unknown-none/release/ --sbf-trace-dir=$PWD/target/sbf/trace
   ```
5. Generate and open the HTML report:
   ```
   genhtml --output-directory coverage target/sbf/trace/*.lcov --rc branch_coverage=1 --ignore-errors empty && open coverage/index.html
   ```

### Trace Disassembly

To get a disassembled trace (useful for debugging), set `SBF_TRACE_DISASSEMBLE=true` when running tests:
```
SBF_TRACE_DISASSEMBLE=true cargo test
```
You can also pass `--trace-disassemble` to `sbpf-coverage` to include disassembly in the coverage output:
```
sbpf-coverage --src-path=$PWD/src --sbf-path=$PWD/target/bpfel-unknown-none/release/ --sbf-trace-dir=$PWD/target/sbf/trace --trace-disassemble
```

**Note:** Coverage results may not be fully accurate because the escrow program can currently only be built with heavy optimizations, which can cause the compiler to reorder, inline, or eliminate code paths.