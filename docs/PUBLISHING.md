# Publishing the Rust crate

GitHub release .crate archives and the tagged Git dependency are usable without crates.io publication. They are not registry listings.

The maintainer can verify registry readiness from a clean checkout:

```sh
cargo test --locked
cargo package --locked
cargo publish --dry-run --locked
```

For first publication, review crate ownership/name availability and the current official crates.io publishing instructions before the owner explicitly authorizes publication. Use a secure authenticated session or an appropriately configured crates.io trusted publisher. Do not send or commit registry tokens. [Official Cargo publishing documentation](https://doc.rust-lang.org/cargo/reference/publishing.html).

GitHub Actions CI checks tests/build/package. The manual registry-readiness workflow is non-publishing and requires no credentials. Registry publication remains disabled until account ownership and authorized authentication are verified.
