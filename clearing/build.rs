//! Track additions to the embedded application migrations.
fn main() {
    println!("cargo::rerun-if-changed=database/migrations");
}
