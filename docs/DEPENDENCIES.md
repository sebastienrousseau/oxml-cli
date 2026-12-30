<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Dependencies

oxml-cli keeps third-party dependencies to the minimum, and the set may only
shrink. `scripts/dependency-gate.py` fails when a crate, GitHub Action,
container image or CI tool appears that is not in
`scripts/dependency-baseline.json`. Removing one always passes; run the
script with `--update` to record the smaller set. A new one needs the
maintainer's approval by name, recorded here.

## Compiled into your program

None from outside the oxml family. `oxml` and `xmlschema` are pinned to
the exact release this one ships with.

## Used only to test and release

CI's actions, images and tools are listed by name in the baseline. None
of them reaches the published crate.
