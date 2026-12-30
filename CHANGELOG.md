# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- **The command line documents itself.** `oxml --completions bash|zsh|fish`
  writes a completion script and `oxml --manpage` a manual page. Both
  come from the one definition the help text is written from.
- **Releases carry programs.** Static Linux binaries (x86-64 and ARM64),
  macOS and Windows binaries, Debian packages, and recipes for Homebrew,
  Arch, Nix and RPM, all under the release's checksums and provenance.
- `make install` and `make uninstall`, honouring `PREFIX` and `DESTDIR`.
- CI checks that two builds give the same bytes, that no API break goes
  unannounced, that the README's install and Quick Start run, that links
  resolve, and that the development container builds and opens in under a
  minute. `scripts/gate.sh` runs all but the container.
- `scripts/dependency-gate.py`: the set of third-party crates, actions,
  images and tools can only shrink.

### Changed

- **The documentation moved from `doc/` to `docs/`.** A link to a file
  under `doc/` on GitHub needs the new path.
- Updated `taiki-e/install-action` 2.91.10 and
  `github/codeql-action` 4.39.7.
- The README's images are served from cloudcdn.pro.

### Fixed

- The README and the user guide show what `oxml check` and `oxml stats`
  print today: namespace nodes are counted, so the sample has 23 nodes,
  not 21.

## [0.0.22] - 2026-12-09

### Changed

- Depends on the published oxml and xmlschema 0.0.22 (`=0.0.22`), the family's
  release this crate ships with. oxml 0.0.22 fixes GHSA-jxm2-mmgm-ggm5:
  the streaming reader held memory in proportion to the number of
  distinct names in a document.

## [0.0.21] - 2026-12-08

### Added

- **Repository files for contributors and verifiers:** `AGENTS.md`,
  `SUPPORT.md`, `DEVELOPMENT.md`, `.editorconfig`, a local-only
  pre-commit config, a dev container, `KEYS.asc` with the signing keys'
  fingerprints, and `doc/VERIFYING.md`, whose tag, checksum and
  provenance steps were run against v0.0.20. `SECURITY.md` states the
  support period.
- **REUSE-style licensing:** `LICENSES/` holds both licence texts,
  every Rust, Python and shell file carries an SPDX header, and
  `scripts/check-spdx.py` enforces both in the gate and CI.

### Changed

- Depends on the published oxml and xmlschema 0.0.21 (`=0.0.21`), the family's
  release this crate ships with. oxml 0.0.21 fixes GHSA-ccjf-58vf-f66c
  (CVE pending): denial of service through `<!ATTLIST>` defaults,
  quadratic entity expansion and deep serialisation.
- **Tags signed on the CachyOS workstation verify.**
  `.github/allowed_signers` lists its ED25519 key
  (`SHA256:6ikFVl77+EMgfPWWJIlHX5RFh3JMONgPABu/dT6nir8`), and every
  entry names the GitHub noreply address. Earlier tags still verify.

## [0.0.20] - 2026-12-05

### Added

- **Fuzzing on every pull request.** ClusterFuzzLite builds the fuzz
  targets from `.clusterfuzzlite/` and fuzzes the code a pull request
  changes for five minutes, starting from the tracked seeds.
- **The gate replays the fuzz seeds.** `make fuzz-replay`, also a step
  of `scripts/gate.sh`, runs every tracked seed through its target on
  the stable toolchain, without cargo-fuzz, so an input that once
  found a bug stays checked.

### Changed

- Depends on the published oxml and xmlschema 0.0.20 (`=0.0.20`),
  the family's release this crate ships with.
- The ClusterFuzzLite base image moves to its current digest.

## [0.0.19] - 2026-12-03

### Changed

- **No personal email address.** Security and conduct reports go
  through GitHub's private vulnerability reporting, and the Cargo
  `authors` field and SPDX headers name the GitHub noreply address.
  `.github/allowed_signers` keeps the original key's principal, so the
  0.0.17 tags still verify.
- **Provenance on the release page.** Each GitHub release attaches the
  build's SLSA attestation as `oxml-cli-<version>.sigstore.json` (check it
  with `gh attestation verify <file> --bundle`) and its in-toto envelope
  as `oxml-cli-<version>.intoto.jsonl`. The Checksums block lists every
  attached asset; it used to leave out the `.sha256` file.
- **Scorecard can read branch protection.** The Scorecard analysis uses
  a read-only `SCORECARD_TOKEN` when the secret is set, so the
  Branch-Protection check no longer ends in an internal error.
- **CI on the latest actions and tools.** Every pinned action and
  CI-installed tool moves to its latest release (codeql-action 4.39.5,
  install-action 2.90.12, cargo-deny-action 2.1.5, cargo-audit 0.23.0,
  cargo-llvm-cov 0.9.2 and others), the same in every family repository.
- **Built on the family's 0.0.19.** The `oxml` and `xmlschema` pins move
  from `=0.0.18` to `=0.0.19`, published on crates.io, so every
  member of the suite ships the same version.

## [0.0.18] - 2026-12-03

### Added

- **Markdown lint.** markdownlint-cli2 runs in CI (`markdown` job), in
  `scripts/gate.sh` and as `make markdown`, with the rule exceptions
  and their reasons in `.markdownlint-cli2.jsonc` (ADR 0001).
- **Decision records** in `doc/adr/`, starting with the Markdown lint
  dependency and Scorecard publication.

### Changed

- **Release tags may be signed with the maintainer's Secretive key.**
  `.github/allowed_signers` lists it beside the original ED25519 key,
  and the trust test proves an ECDSA signer verifies.
- **The OpenSSF Scorecard score is published.** The workflow uses
  `ossf/scorecard-action` pinned by commit SHA in a job that passes the
  publishing service's checks; the README shows the template's score
  badge (ADR 0002).
- **The README links the family manual** at
  <https://oxmllib.com/cli/>.
- **Built on the family's 0.0.18.** The `oxml` and `xmlschema` pins
  move from `=0.0.17` to `=0.0.18`, published on crates.io, so every
  member of the suite ships the same version.

### Fixed

- Four code fences in `doc/ARCHITECTURE.md`, `doc/FAQ.md` and
  `doc/NAMESPACES.md` had no language, `doc/TESTING.md` ended with a
  blank line, and the 0.0.7 changelog entry had two `Changed` headings.

## [0.0.17] - 2026-12-02

### Changed

- **Family version 0.0.17.** The oxml family re-syncs on one version:
  this crate moves from 0.0.15 to 0.0.17, skipping 0.0.16, as the
  maintainer authorised. Package and fuzz harness metadata are aligned at
  `0.0.17`. The `oxml` and `xmlschema` pins move from `=0.0.13` and
  `=0.0.14` to the published `=0.0.17`, with both lockfiles regenerated
  from the registry.
- **README follows the portfolio template.** Sections are in the
  template's order. The FAQ moved to `doc/FAQ.md`, the full comparison
  to `doc/COMPARISON.md`, the `xmlstarlet` table to
  `doc/MIGRATION-FROM-XMLLINT.md`, and the toolchain floor to
  `doc/POLICIES.md`.
- **Argument handling split into small functions.** `run` was cyclomatic
  32; it is now 6, with `dispatch`, `query_command`, `validate_command`
  and three helpers each within the complexity ceilings. Behaviour is
  unchanged. Unit tests moved from `src/lib.rs` to `src/tests.rs`.

### Added

- **Complexity ratchet in CI.** `scripts/check-complexity.py`, ported from
  oxml, fails on a function over cyclomatic 10, cognitive 15, Halstead
  difficulty 30 or 60 lines that is not in `complexity-baseline.tsv`, or
  one that got worse. `make complexity` runs it.
- **README check in CI.** `scripts/check-readme.py` compares the
  README's headings, placeholders and header block with the template,
  checked out from the standards repository at a pinned commit.
- **Issue and pull request templates**, and `make gate`.

### Fixed

- **Action pin tests.** The fuzz-licence and Scorecard contract tests
  compared action pins to one hardcoded SHA, so every Dependabot bump
  failed CI; they now check for a full 40-character SHA pin.
- **Stale documentation.** `doc/ARCHITECTURE.md` described a single
  `main.rs`; the migration guide and doc index said `--ns` did not exist.

### Security

- **CI actions updated**: the CodeQL group, `taiki-e/install-action`
  2.90.10 and `EmbarkStudios/cargo-deny-action` 2.1.4 (Dependabot #82,
  #87, #88).

## [0.0.15] - 2026-11-01

### Changed

- **Upgrade to `oxml` 0.0.13 and `xmlschema` 0.0.14.** Advance exact core
  parser and XSD validator pins to `oxml = "=0.0.13"` and
  `xmlschema = "=0.0.14"`, and align package and fuzz harness metadata at
  `0.0.15`.

## [0.0.14] - 2026-11-01

### Changed

- **Ecosystem release cycle v0.0.14.** Align package and fuzz harness
  metadata at `0.0.14` across the `oxml` suite.

## [0.0.13] - 2026-10-31

### Security

- **Dual-lockfile security auditing.** Enforce `cargo audit --deny warnings`
  across both `Cargo.lock` and `fuzz/Cargo.lock` in
  `.github/workflows/security.yml`.

### Changed

- **Ecosystem release cycle v0.0.13.** Align package and fuzz harness
  metadata at `0.0.13` across the `oxml` suite.

## [0.0.12] - 2026-10-31

### Changed

- **Upgrade to `oxml` 0.0.12 and `xmlschema` 0.0.13.** Align package and
  fuzz harness metadata at `0.0.12` and refresh root and fuzz lockfiles.
- **Automated GitHub release pipeline.** Add the `release-page` workflow
  job to verify the published crates.io archive, generate CycloneDX SBOMs
  and SHA-256 checksums, and attach SLSA build provenance attestations.
- **Scorecard pull-request SARIF parity.** Normalize `pull_request`
  Scorecard SARIF output so `supply-chain/branch-protection` and
  `supply-chain/online-scm` configurations are always reported.
- **CI and release action updates.** Advance `Swatinem/rust-cache` to
  v2.9.3, `taiki-e/install-action` to v2.88.0, `github/codeql-action` to
  v4.39.1, and `rust-lang/crates-io-auth-action` to v1.0.6.

## [0.0.11] - 2026-10-17

### Changed

- Pin Scorecard execution by verified container digest and disable public
  results publication. Retain SARIF artifacts, categorize posture findings
  in GitHub code scanning, and display workflow status instead of a score.

- Permit NCSA only for libfuzzer-sys 0.4.13 in the fuzz workspace;
  retain the root license policy and check both graphs in CI.
- Require an annotated tag signed by the approved public key, with the
  exact project/version subject, and use crates.io Trusted Publishing
  instead of a stored publishing token. Registry configuration still
  requires independent confirmation before tagging.

- Align unpublished harnesses at 0.0.11 and match example coverage to
  exact source paths, with negative regression contracts in local/CI gates.
- Wait for all actual release prerequisites before compiling, propagate
  publication failures and keep the laptop helper dry-run-only.

- Apply explicit untrusted-document resource limits at the application
  boundary; query frontends also use per-call XPath evaluation budgets.

- Align the publishable package and family dependencies at 0.0.11,
  refresh root/fuzz lockfiles, and retain Rust 1.89.0 as the minimum.
- Validate closed issue/dependency changes against current sources and
  use pinned compiler, coverage, fuzz and audit tools in CI.

- **Breaking: the MSRV is now Rust 1.89.0** (was 1.86.0), one floor
  shared with the maintainer's other Rust crates.
- **The MSRV job checks its toolchain first.** It already set
  `RUSTUP_TOOLCHAIN`; it now also asserts `rustc --version` before
  building.

## [0.0.10] - 2026-10-05

### Changed

- **Upgrade to `oxml` 0.0.10 and `xmlschema` 0.0.10.** `//a[1]` now returns
  the first `a` under every parent, as XPath 1.0 specifies; write `(//a)[1]`
  for the first match in the document. `!=` and `<`/`>` on node-sets are
  existential. Expressions over 10,000 operators or 256 nesting levels are
  rejected at compile time.
- **Ecosystem release cycle v0.0.10.** Begin next iteration cycle across the
  entire lockstep suite.
- **Documentation migration.** Migrated website and rendered manual to
  `oxmllib.com/cli` (`oxmllib.github.io`) using the Lucid SSG theme.

## [0.0.9] - 2026-10-04

### Changed

- **Upgrade to `oxml` 0.0.9 and `xmlschema` 0.0.9.** Leverage generational
  slot recycling, memoized entity validation, and chunked SWAR scanning.

## [0.0.8] - 2026-08-29

### Added

- A fuzz target over the hand-rolled argument parser, run for 300
  seconds on every pull request.

- **The examples are measured against the public API.** Every `pub fn`
  must be *executed* by an example, not merely mentioned. The README
  claimed this coverage; nothing checked it.

### Security

- **`cargo audit` and `cargo deny` now actually run.** The Best
  Practices badge stated they ran against the RustSec advisory
  database. They did not -- only `oxml` had the workflow, and the
  claim had been copied here with the rest of the badge answers. This
  crate has a real dependency tree, so nothing was watching it for a
  published advisory between releases.

- Every action pinned by commit SHA, branch coverage gated, CodeQL
  added, and the Developer Certificate of Origin enforced.

## [0.0.7] - 2026-08-28

### Added

- **A library target.** Every command moved from `src/main.rs` to
  `src/lib.rs`, and `run` now takes its output and error streams as
  parameters rather than calling `println!`. The binary supplies the
  process's own streams.

  This is what the unit tests had been missing. They could previously
  only assert `is_ok()`, because output went straight to the process's
  stdout -- a query that exited 0 having printed the wrong answer
  passed. They now assert the text.

- `benches/commands.rs`, measuring each subcommand per invocation with
  process spawn excluded. Argument handling and file I/O add roughly
  9% over the bare parse on a 200 KB file, measured as a paired
  comparison.

- An **Examples** job in CI.

### Changed

- Built on oxml 0.0.7 and xmlschema 0.0.7. The suite ships one version
  number across all six crates.

- **`stats` reports namespace nodes and a remainder.** Its lines
  stopped at comments while `nodes` counted everything, so on any
  document declaring a namespace the breakdown was two short of its
  own total and looked like an arithmetic error. Every kind is now
  printed and the sum is asserted.

### Fixed

- **The examples were not run by CI**, though README.md and
  doc/TESTING.md both said they were. Two assertions in `inspect.sh`
  had been failing against the published `oxml` for a release: the
  sample document's node total moved from 21 to 23 when namespace
  nodes entered the arena, and nothing noticed.

- `cmd_query` took a fresh lock on the process's stdout inside its
  node-set branch. Harmless while the only caller was the binary;
  found immediately once the stream became a parameter.

## [0.0.6] - 2026-08-26

### Changed

- Built on oxml 0.0.6 and xmlschema 0.0.6. The suite ships one version
  number across all six crates.

  xmlschema 0.0.6 is the substantial half of this release: its W3C
  conformance pass rate moved from 71.7% to 95.6%, and its coverage of
  the suite -- the share of tests that produce an answer meaning
  anything -- from 27.0% to 87.6%. Schemas this crate previously read
  as valid, and did not enforce, are now either enforced or reported
  as unenforceable.

## [0.0.5] - 2026-08-24

### Changed

- Built on oxml 0.0.5, which completes `XPath` 1.0: all thirteen axes
  and all 27 functions.

  **One behaviour change reaches expressions passed through this
  crate.** A function name outside the specification's library, or a
  call with the wrong number of arguments, used to compile and evaluate
  to an empty node-set. Both are now compile errors, reported with an
  offset. `starts-with("abc")` answered `true` before, because the
  absent argument read as the empty string.

  Six functions that previously answered `""` now work:
  `substring-before`, `substring-after`, `translate`, `name`, `id` and
  `lang`. So do the `following`, `preceding` and `namespace` axes.

## [0.0.4] - 2026-08-24

### Added

- `-n, --ns PREFIX=URI`, binding a namespace prefix for the query.
  oxml 0.0.4 resolves prefixes in `XPath` name tests instead of matching
  on the local part alone, so a prefixed expression needs a binding.

## [0.0.3] - 2026-08-22

### Added

- Initial release. Command-line XML querying, validation and formatting, powered by oxml
- Tracks the version line of the [`oxml`](https://github.com/sebastienrousseau/oxml)
  core, so a given version of any suite member is built and tested against
  the matching core.

[0.0.3]: https://github.com/sebastienrousseau/oxml-cli/releases/tag/v0.0.3
