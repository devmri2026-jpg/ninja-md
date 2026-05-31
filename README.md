# Terminal Markdown Viewer (MDV)

A lightweight, high-performance terminal markdown viewer written in Rust. Developed under the strict constraints of **Code Olympics 2026**.

## 4D Constraints

1. **D1: Core Constraint (Short-Name Ninja)**:
   - All variable names must be at most 3 characters in length.
   - Complied by mapping all bindings (like arguments, parameters, iterators, patterns) to short mnemonics:
     - `s`, `ln`, `txt` for string data/lines/text content.
     - `ags` for CLI arguments.
     - `pts` for split parts vectors.
     - `o1`, `o2`, `o3` for format stage outputs.
     - `icb` for code block state.
     - `i`, `p`, `t` for temporary bindings.

2. **D2: Line Budget (Mini Builder)**:
   - The program must fit in 100 lines maximum.
   - The entire implementation is exactly 86 lines including spacing, fully written in the standard library.

3. **D3: Project Domain**:
   - **Text Processing**: Renders markdown files with beautiful terminal styling and colors.

4. **D4: Language**:
   - **Rust**: Uses zero-cost abstractions, pattern matching, memory safety, and stdlib.

---

## Features

- **Header Styling**: Renders `#` (H1) as bold cyan with custom double-line rules, `##` (H2) as green with thin line rules, and `###` (H3) as magenta.
- **Inline Styling**:
  - `**bold**` text using ANSI bold sequences.
  - `*italic*` text using ANSI italic sequences.
  - `` `inline code` `` highlighted in bright orange on a dark grey background.
- **Lists & Blockquotes**:
  - Unordered list items (`-` or `*`) formatted as styled bullet points.
  - Blockquotes (`> `) rendered with a left border and italicized text.
- **Code Blocks**:
  - Enclosed inside clean horizontal lines with code lines indented and bordered.

---

## Installation & Running

Ensure you have Rust and Cargo installed.

1. **Build**:
   ```bash
   cargo build --release
   ```

2. **Run**:
   ```bash
   cargo run -- test.md
   ```
   Or run the compiled binary:
   ```bash
   ./target/release/mdv test.md
   ```

---

## Verification & Self-Assessment

### Constraint Checklist
- [x] Variable names $\le 3$ chars: Verified static analysis of all bindings.
- [x] Line count $\le 100$ lines: Verified file length is exactly 86 lines.
- [x] Zero external dependencies: Compiled using only Rust standard library.

### Refraction / Insights
Writing idiomatic Rust under a 100-line limit forces a deep focus on Rust's built-in string slicing, iteration, and shadowing. Redeclaring shadowed variables like `pts` in different processing blocks was key to saving variable space while keeping the variable names within the 3-character limit.
# ninja-md
# ninja-md
