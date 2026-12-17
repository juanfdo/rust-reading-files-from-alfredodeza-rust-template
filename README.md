# Reading Files in Rust

This lab project demonstrates how to read a text file and print it line by line using Rust's standard library. It was created for the [Rust Fundamentals Coursera course](https://www.coursera.org/learn/rust-fundamentals/home/welcome).

## Features

- Accepts a file path as a command-line argument
- Opens and reads the file with `BufReader`
- Prints each line to standard output
- Reports missing files, permission errors, and other file-open failures

## Prerequisites

- Rust and Cargo (stable)

Verify your installation:

```bash
rustc --version
cargo --version
```

## Build

Build the project in debug mode:

```bash
make build
```

Build an optimized executable:

```bash
make release
```

The executables are written to `target/debug/reading-files` and `target/release/reading-files`.

## Usage

Pass the path to a text file when running the program:

```bash
cargo run <file-path>
```

For example:

```bash
cargo run Cargo.toml
```

You can also run the built executable directly:

```bash
./target/debug/reading-files Cargo.toml
```

If no file path is provided, the program exits with a request for a file path.

## Development Commands

The Makefile provides shortcuts for common Cargo tasks:

```bash
make build
make release
make lint
make fmt
make clean
```

Format source code with:

```bash
cargo fmt
```
