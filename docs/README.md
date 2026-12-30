<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Documentation

`docs/` documents the decisions. The [README](../README.md) is the
reference for what the commands do.

| File | Subject |
|---|---|
| [USER-GUIDE.md](USER-GUIDE.md) | Recipes, and the shell idioms that go with them |
| [NAMESPACES.md](NAMESPACES.md) | The `--ns` flag, and why bindings live with the query |
| [EXIT-CODES.md](EXIT-CODES.md) | Why "no match" and "you made a mistake" are different codes |
| [ARCHITECTURE.md](ARCHITECTURE.md) | How the binary is put together |
| [SECURITY-MODEL.md](SECURITY-MODEL.md) | What it will not do to a file you point it at |
| [MIGRATION-FROM-XMLLINT.md](MIGRATION-FROM-XMLLINT.md) | Command for command, from `xmllint` and `xmlstarlet` |
| [COMPARISON.md](COMPARISON.md) | Against `xmllint`, `xmlstarlet` and `xq`, in full |
| [FAQ.md](FAQ.md) | Questions the README used to answer inline |
| [POLICIES.md](POLICIES.md) | Toolchain floor and how it is enforced |
| [TESTING.md](TESTING.md) | How the examples double as the test suite |
| [adr/](adr/index.md) | Decision records: Markdown linting, Scorecard publication |
| [DEPENDENCIES.md](DEPENDENCIES.md) | What each dependency is for, and the baseline |

The oxml library's own documentation covers the parser, the tree, XPath
and the threat model in depth:
<https://github.com/sebastienrousseau/oxml/tree/main/doc>.
