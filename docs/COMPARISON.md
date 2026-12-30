<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Comparison

`oxml` against the command-line XML tools it is most often used in
place of.

| | `oxml` | `xmllint` | `xmlstarlet` | `xq` |
|---|---|---|---|---|
| XPath 1.0 | Yes | Yes | Yes | Yes |
| XSD validation | Yes | Yes | Yes | No |
| Editing | No | No | Yes | No |
| Formatting | No | Yes | Yes | Yes |
| XSLT | No | Yes | Yes | No |
| Single static binary | Yes | No | No | Depends |
| C dependency | None | libxml2 | libxml2 | Varies |
| Fetches external entities | **Never** | Configurable | Configurable | Varies |

## Why this approach

**One binary, no dependencies.** `xmllint` means libxml2, which means a
package manager, a shared library and a CVE stream. `oxml` is a static
binary produced by `cargo install`.

**Exit codes that mean something.** See [EXIT-CODES.md](EXIT-CODES.md).

**Memory safety.** The parser underneath forbids `unsafe`, and never
fetches external entities — so `oxml` cannot be made to read
`/etc/passwd` by a document that asks it to. For a tool routinely
pointed at files from elsewhere, that matters more than throughput.

**Predictable output.** One match per line, nothing else on stdout.
Diagnostics go to stderr. It is meant to be piped.
