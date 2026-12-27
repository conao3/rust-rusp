<p align="center"><img src="docs/assets/banner.png" alt="rusp: A small Lisp interpreter written in Rust" width="880"></p>
<p align="center"><strong>A small Lisp interpreter written in Rust</strong></p>
<p align="center"><a href="LICENSE"><img src="https://img.shields.io/github/license/conao3/rust-rusp" alt="License"></a> <a href="https://github.com/conao3/rust-rusp/stargazers"><img src="https://img.shields.io/github/stars/conao3/rust-rusp?style=flat" alt="GitHub stars"></a></p>
<p align="center"><a href="#quick-start">Quick start</a> | <a href="#usage">Usage</a> | <a href="#built-ins">Built-ins</a> | <a href="#license">License</a></p>
<h1>rusp</h1>

Exploring Lisp evaluation semantics often requires pulling in a large runtime, macro system, or host toolchain. `rusp` implements a compact Lisp interpreter in Rust with an interactive REPL and scriptable batch evaluation. You get nested lexical environments, first-class lambdas, and cons-cell evaluation in a single self-contained binary.

## Quick start

`rusp` is built from source (the `rusp` crate on crates.io is an unrelated project):

```bash
git clone https://github.com/conao3/rust-rusp.git
cd rust-rusp
cargo build --release
./target/release/rusp
```

Launching the binary with no evaluation flags opens a `rustyline` REPL with persistent XDG history.

## Usage

Evaluate one or more S-expressions directly from the command line with `-e` / `--eval`. Repeated flags share a single environment:

```bash
cargo run -- --eval '(setq x 10) (* x 2)' -e '(+ x .5)'
```

Output:

```text
10
20
10.5
```

### CLI flags

| Flag | Description |
| --- | --- |
| `-e`, `--eval <forms>` | Evaluate S-expression forms in order; repeatable with a shared environment |
| `-v`, `--verbose` | Print verbose evaluation details |
| `-h`, `--help` | Display command-line usage information |

### Core language features

- **Data types**: integers, floating-point numbers, strings, symbols, keywords, and cons cells
- **Lexical scoping**: nested environments with first-class `lambda` closures
- **Syntax**: standard S-expressions with `;` line comments
- **Interactive workflow**: `rustyline`-backed REPL with persistent XDG command history

## Built-ins

| Category | Primitives |
| --- | --- |
| Arithmetic | `+`, `-`, `*`, `/` |
| Comparison | `=`, `!=`, `<`, `<=`, `>`, `>=` |
| Control & binding | `if`, `set`, `setq`, `quote` |
| Functions | `lambda`, `apply` |

## License

Licensed under the [Apache License 2.0](LICENSE). Maintained by `conao3`.
