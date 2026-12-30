<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Policies

## Minimum supported Rust version

**1.89.0**, the `rust-version` in `Cargo.toml`, and the same floor as
the rest of the oxml family.

The `msrv` job in CI reads that field, installs exactly that toolchain,
and runs `cargo check --all-features` with `RUSTUP_TOOLCHAIN` set on
the step. Setting it there matters: `rust-toolchain.toml` pins a newer
compiler and would otherwise win, turning the job into a check of the
pinned version that proves nothing about the stated floor.
`scripts/gate.sh` runs the same check locally.

## Development toolchain

`rust-toolchain.toml` pins **1.98.0** exactly, not `stable`, so clippy
and rustfmt locally are the same programs CI runs. A lint added in one
release and absent from another otherwise makes a green local run and
a red CI one.

## Raising the floor

The floor moves with the family: oxml documents when and why in
[MSRV and deprecation policy](https://github.com/sebastienrousseau/oxml/blob/main/docs/MSRV-AND-DEPRECATION.md),
and a raise is recorded in this crate's CHANGELOG.
