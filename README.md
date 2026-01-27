# Upstream Pinocchio Hello World

A simple escrow program used to test linking SBPF V0 binaries from upstream BPF and generating code coverage reports.


### Prerequisites

- `lcov` — install via your package manager (e.g. `brew install lcov` on macOS or `apt install lcov` on Debian/Ubuntu, or `dnf install lcov` on Fedora)

### Instructions

1. Clone and install the `sbpf-linker` from the `keep_debug` branch:
   ```
   git clone -b keep_debug https://github.com/procdump/sbpf-linker.git
   cd sbpf-linker
   cargo install --path .
   ```
2. Install `sbpf-coverage`:
   ```
   cargo install sbpf-coverage
   ```
3. `cargo +nightly build-bpf`
3. `cargo test`
4. Generate code coverage:
   ```
   sbpf-coverage --src-path=$PWD/src --sbf-path=$PWD/target/bpfel-unknown-none/release/ --sbf-trace-dir=$PWD/target/sbf/trace
   ```
5. Generate and open the HTML report:
   ```
   genhtml --output-directory coverage target/sbf/trace/*.lcov --rc branch_coverage=1 --ignore-errors empty && open coverage/index.html
   ```

**Note:** Coverage results may not be fully accurate because the escrow program can currently only be built with heavy optimizations, which can cause the compiler to reorder, inline, or eliminate code paths.