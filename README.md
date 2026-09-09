# rust-data-engineering
A repo for Rust for Data Engineering course in LinkedIn Learning

## Step 1 - Create a New Repo in GitHub

* README.md
* Ignore file for Rust

## Step 2 - Clone to Local Drive

* `git clone git@github.com:seanzian2093/rust-data-engineering`

## Step 3 - Setup Git Config for Local Folder

* `cd **/rust-data-engineering`
* `git config -e .`
  * Add to `[core]` section
    * `sshCommand = /usr/bin/ssh -i ~/.ssh/mbp2ghpersonal`
  * Add `[user]` section
    * `name = seanzian2093`
    * `email = seanzhang1111@outlook.com`

## Step 4 - Initialize a Workspace

* Create the root `Cargo.toml` file
* Create the `crates` folder to house libraries or binaries
  * `cargo new crates/my-app`
  * `cargo new --lib crates/my-lib`
* Cross-reference one workspace member as a dependency of another using path dependencies:
  * ```
    # In crates/my-app/Cargo.toml
    [dependencies]
    my-lib = { path = "../my-lib" }
    ```
* Compile and run a package
  * Using the `-p` (or `--package`) flag to specify which member of the workspace to execute 
  * ```
    cargo build -p print-data-structs && cargo run -p print-data-structs
    ```
  * Alternatively run from package directory
    *  `cd crates/print-data-structs && cargo run` 
  * Add `Makefile` in each package folder
    * Use `tab` as separator, not spaces 

## TODO

* Chapter 11 - Using Rust and Python for LLMs, ONNX, Hugging Face, and PyTorch Pipelines
* Chapter 12 - Building SQL Solutions with Rust, GenAI and Cloud