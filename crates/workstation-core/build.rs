//! Builds the kit in again when one of its files changes: `include_dir!` doesn't tell Cargo what it read.

fn main() {
    println!("cargo::rerun-if-changed=../../kit");
}
