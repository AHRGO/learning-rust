
# Cargo

## Setting up a project
Cargo is the Rust Depedency Manager. Dependencies in Rust are called *crates*.

To create a project using cargo, you can use `cargo new <project_name>`

You can transform a project into a cargo project using `cargo init`

A project create with cargo have the `/src` directory, where the code is stored. It also creates a `.toml` file, which contains the project configurations and it's dependencies.

## Building and running

The Cargo tool also comes with a build tool, that can be used by typing `cargo build` on the project directory.

When it's built, the executable is stored in `./target/debug/<project_name>`

The build tool can also build for relesease, using `cargo build --release`. The build will take longer, but it will be optimized.

Besides the build tool, cargo comes with a executable tool also. Just run `cargo run` on the project directory.

Cargo also have the `cargo check` tool, that checks if the code compiles, but doesn't produce any executable.

Finally, for any further info about cargo, check the [docs](https://doc.rust-lang.org/cargo/)
