# GEMINI.md

## Project Overview

`axe` is a command-line utility written in Rust that monitors files for modifications and executes a specified command in response. It is designed to be a simple yet powerful tool for automating tasks based on file system events. The project uses the `patrol` library for file watching and `argparse` for command-line argument parsing.

## Building and Running

### Building the Project

To build the project, you can use the standard Cargo command:

```bash
cargo build
```

For a release build, use:

```bash
cargo build --release
```

### Running the Project

To run the `axe` utility, you can use `cargo run` with the desired arguments. The basic syntax is:

```bash
cargo run -- <file_to_watch> <command_to_run>
```

For example, to run a Ruby script whenever `hoge.rb` changes, you would use:

```bash
cargo run -- hoge.rb ruby hoge.rb -o outputfile
```

### Running Tests

To run the test suite, use the following command:

```bash
cargo test
```

## Development Conventions

The project follows standard Rust conventions. The code is formatted using `rustfmt` and checked for common issues with `clippy`. The project uses `cargo-husky` for pre-commit hooks to ensure that tests and clippy checks are run before committing code.
