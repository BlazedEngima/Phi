# φ Phi — Compiler Optimization Backend

<p align="center">
  <strong>A compiler optimization backend built in Rust.</strong>
  <br />
  Exploring compiler internals, dataflow analysis, and optimization techniques through <a href="https://www.cs.cornell.edu/courses/cs6120/">Cornell's CS 6120</a>.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/language-Rust-orange?logo=rust" />
  <img src="https://img.shields.io/badge/IR-Bril-blue" />
  <img src="https://img.shields.io/badge/edition-2024-black?logo=rust" />
  <img src="https://img.shields.io/badge/status-learning%20project-yellow" />
</p>

---

## 📖 About

**Phi (φ)** is a compiler optimization backend written in Rust, developed as part of my journey into compiler construction and optimization.

Inspired by [CS 6120: Advanced Compilers — The Self-Guided Online Course]([https://www.cs.cornell.edu/courses/cs6120/](https://www.cs.cornell.edu/courses/cs6120/2025fa/self-guided/)) from Cornell University, Phi explores how compilers analyze programs, reason about control flow, and transform code to improve its efficiency.

The project uses **[Bril](https://capra.cs.cornell.edu/bril/)** (Big Red Intermediate Language) as its intermediate representation (IR).

Rather than treating compiler optimizations as black boxes, Phi implements their underlying algorithms from the ground up, with the goal of understanding their theoretical foundations, practical trade-offs, and interactions.

## 🎯 Goals

- 🧠 **Understand compiler internals** — Explore intermediate representations, control-flow graphs, and compiler architecture.
- 🔍 **Explore dataflow analysis** — Implement classical static analyses using dataflow equations and worklist algorithms.
- ⚡ **Implement optimizations** — Build practical optimization passes that transform programs while preserving their semantics.
- 🦀 **Practice systems programming** — Use Rust to build modular, type-safe compiler infrastructure.
- 🧩 **Build extensible infrastructure** — Develop reusable foundations for analyses and transformations.
- 📚 **Support the Bril ecosystem** — Expand Phi's support to cover all official Bril language extensions, including their instructions, types, semantics, and associated control-flow behavior.
- 🧬 **Explore modern IRs** — Investigate SSA-based optimizations and potential integrations with MLIR and LLVM IR.

## ✨ Features

### 🏗️ Intermediate Representation & Control Flow

- Bril JSON input and output.
- Control-flow graph (CFG) construction.
- Basic block representation.
- Function-level and program-level CFG abstractions.
- IR builders and utilities for manipulating instructions, blocks, and labels.

### 🔬 Dataflow Analysis

A reusable dataflow analysis framework built around abstract domains, analysis traits, and a worklist algorithm.

Currently implemented analyses:

| Analysis | Description |
| --- | --- |
| Reaching Definitions | Determines which variable definitions may reach each program point. |
| Live Variables | Determines which variables may be used in the future. |
| Defined Variables | Tracks variables that have been defined along control-flow paths. |
| Constant Propagation | Tracks and propagates constant values throughout a program. |
| Available Expressions | Identifies expressions that have already been computed and remain valid. |

The framework supports both forward and backward analyses, with reusable set and map abstractions.

### ⚡ Optimization Passes

| Optimization | Description |
| --- | --- |
| Local Value Numbering (LVN) | Identifies redundant computations within basic blocks and reuses previously computed values. |
| Total Dead Code Elimination (TDCE) | Removes instructions whose results are never used and which have no observable side effects. |
| Constant Folding | Evaluates expressions at compile time when their operands are known constants. |

## 🛠️ Tech Stack

| Technology | Purpose |
| --- | --- |
| **Rust** | Core implementation language |
| **Bril** | Intermediate representation |
| **bril-rs** | Bril parsing and serialization |
| **AHash** | Efficient hash-based data structures |
| **IndexMap** | Ordered map data structures |
| **Snafu** | Error handling |
| **argh** | Command-line argument parsing |

## 🚀 Getting Started

### Prerequisites

Before building Phi, make sure you have the following installed:

| Tool | Purpose | Installation |
| --- | --- | --- |
| **Rust** | Build and run Phi | [rustup.rs](https://rustup.rs/) |
| **uv** | Install Python-based Bril utilities | [uv installation guide](https://docs.astral.sh/uv/getting-started/installation/) |
| **Git** | Clone the Bril toolchain | [git-scm.com](https://git-scm.com/) |

You'll also need the following utilities from the official Bril repository:

- **`bril2json`** — Converts human-readable Bril programs into their canonical JSON representation, which Phi consumes.
- **`bril2txt`** — Converts Bril JSON back into human-readable Bril source code.
- **`turnt`** — A snapshot-based testing tool used to run Bril test cases and verify expected outputs.

### 📦 Install the Bril Toolchain

Phi relies on the official [Bril repository](https://github.com/sampsyo/bril) for its input/output utilities and testing infrastructure.

First, clone the repository:

```bash
git clone https://github.com/sampsyo/bril.git
```

Install the Bril text-format utilities:

```bash
cd bril/bril-txt
uv tool install .
```

This installs both `bril2json` and `bril2txt`.

Next, install Turnt:

```bash
uv tool install turnt
```

Make sure the uv tool installation directory is available in your `PATH`.

You can verify the installations with:

```bash
bril2json --help
bril2txt --help
turnt --help
```

For more information about the Bril toolchain and its other utilities, refer to the [official Bril repository](https://github.com/sampsyo/bril).

### 🔨 Build Phi

Clone the repository:

```bash
git clone <your-repository-url>
cd phi
```

Build the project in release mode:

```bash
cargo build --release
```

### ▶️ Run

Phi accepts Bril programs in JSON format through standard input or as a file, depending on the invocation.

Convert a Bril source file into JSON and run Phi:

```bash
bril2json < input.bril | cargo run
```

Phi will output in a human-readable format so to save it as a JSON
use the `bril2json` tool.

```bash
bril2json < input.bril | cargo run --m <optimization> | bril2json > output.json
```

Convert the resulting JSON back into readable Bril:

```bash
bril2txt < output.json
```

Dump the generated control-flow graph:

```bash
bril2json < input.bril | cargo run -- -m cfg
```

### ⚡ Enable Optimizations

Optimization passes can be selected using the `-m` flag.

```bash
# Local Value Numbering
bril2json < input.bril | cargo run -- -m lvn | bril2txt

# Total Dead Code Elimination
bril2json < input.bril | cargo run -- -m tdce | bril2txt

# Run both optimizations
bril2json < input.bril | cargo run -- -m lvn,tdce | bril2txt

# Compact module syntax
bril2json < input.bril | cargo run -- -m lt | bril2txt
```

### 🔬 Run Dataflow Analyses

Phi also supports running individual dataflow analyses:

```bash
# Reaching Definitions
bril2json < input.bril | cargo run -- -m reaching

# Live Variables
bril2json < input.bril | cargo run -- -m live

# Defined Variables
bril2json < input.bril | cargo run -- -m defined

# Constant Propagation
bril2json < input.bril | cargo run -- -m cprop

# Available Expressions
bril2json < input.bril | cargo run -- -m aexpr
```

### 🧪 Run Tests

Phi uses [Turnt](https://github.com/cucapra/turnt) to run its Bril test cases and verify expected outputs.

Run an individual test:

```bash
turnt test/lvn/<test-name>.bril
```

For the complete list of available command-line options:

```bash
cargo run -- --help
```

## 🗺️ What's Next?

Phi is an ongoing learning project. Some directions I'd like to explore further:

- [ ] **Broader Bril Support** — Expand compatibility to cover all official Bril language extensions.
- [ ] **Advanced Optimizations** — Explore more sophisticated optimization techniques, particularly SSA-based analyses and transformations.
- [ ] **Compiler Infrastructure** — Investigate integrating or expanding Phi around modern intermediate representations such as MLIR and LLVM IR.
- [ ] **Improved Optimization Pipeline** — Explore better pass composition, ordering, correctness testing, and performance evaluation.

The long-term goal is to bridge the gap between classical compiler theory and modern compiler infrastructure, evolving Phi into a more capable and extensible optimization backend.

## 📚 Learning Resources

- 🎓 [CS 6120 — Advanced Compilers: The Self-Guided Online Course](https://www.cs.cornell.edu/courses/cs6120/) — Cornell University.
- 📘 [Bril — Big Red Intermediate Language](https://capra.cs.cornell.edu/bril/) — Introduction and documentation for the Bril intermediate representation.
- 📖 [Bril Language Reference](https://capra.cs.cornell.edu/bril/lang/index.html) — Detailed language specification, including syntax, core instructions, types, and language extensions.
- 💻 [Bril GitHub Repository](https://github.com/sampsyo/bril) — Official implementation, utilities, and testing infrastructure.
- 🧪 [Turnt](https://github.com/cucapra/turnt) — Snapshot-based testing framework used by Bril.
