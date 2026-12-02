<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Migrating from `xmllint`

## Command for command

| `xmllint` | `oxml` |
|---|---|
| `xmllint --xpath '//title' f.xml` | `oxml query '//title' f.xml` |
| `xmllint --xpath 'string(//title)' f.xml` | `oxml query -t '//title' f.xml` |
| `xmllint --xpath 'count(//book)' f.xml` | `oxml query -c '//book' f.xml` |
| `xmllint --noout f.xml` | `oxml check f.xml` |
| `xmllint --schema s.xsd --noout f.xml` | `oxml validate s.xsd f.xml` |
| `xmllint --format f.xml` | not available |
| `xmllint --c14n f.xml` | not available |
| `xmllint --xinclude f.xml` | not available |
| `xmllint --nonet f.xml` | always; there is no network code |
| `xmllint --nsclean f.xml` | not available |

## Three behavioural differences

**Exit codes.** `xmllint --xpath` exits 0 when nothing matches. `oxml
query` exits 1, so `if oxml query -c '//error' f.xml` works as a
conditional. Scripts relying on the `xmllint` behaviour need rewriting;
see [EXIT-CODES.md](EXIT-CODES.md).

**External entities.** `xmllint` resolves them unless told otherwise.
`oxml` never does, and has no option to. A document that legitimately
depends on an external entity will lose that content silently.

**Namespace prefixes in expressions.** `xmllint` resolves a prefix
against the document's declarations. `oxml` resolves it against
bindings supplied with the query, `-n m=urn:example`, and an unbound
prefix is an error. `namespace-uri()` works without any binding.
See [NAMESPACES.md](NAMESPACES.md).

## What you gain

- A single static binary from `cargo install`. No libxml2, no shared
  library, no package manager.
- Exit codes a script can branch on.
- No XXE exposure to configure.
- Memory safety guaranteed by the compiler.

## What you give up

- `--format`, `--c14n`, `--xinclude`, XSLT via `xsltproc`.
- DTD validation. `oxml validate` takes an XSD.
- Decades of libxml2 behaviour that some documents depend on.

If you use `--format` or XSLT, keep `xmllint` installed. The two
coexist happily.

## From `xq` and `xmlstarlet`

| `xmlstarlet` | `oxml` |
|---|---|
| `xmlstarlet sel -t -v '//title' f.xml` | `oxml query -t '//title' f.xml` |
| `xmlstarlet val f.xml` | `oxml check f.xml` |
| `xmlstarlet val -s s.xsd f.xml` | `oxml validate s.xsd f.xml` |
| `xmlstarlet ed …` | not available: `oxml` does not write |

`xmlstarlet`'s template language is more capable and considerably
larger. `oxml query` is one expression and one output mode.
