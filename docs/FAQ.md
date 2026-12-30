<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# FAQ

## Why is the binary called `oxml` and the crate `oxml-cli`?

Because `oxml` on crates.io is the library. The crate has to be
`oxml-cli`; the thing you type should be short.

## Why does a query that matches nothing exit 1?

So a shell script can test it. `if oxml query -c '//error' log.xml`
reads naturally and does the right thing. Exit 2 is reserved for "you
made a mistake", which is a different situation and needs a different
response.

## Can it read gzipped XML?

Not directly. Pipe it: `gunzip -c f.xml.gz | oxml query …`.

## How do I query a document with namespaces?

Bind the prefix on the command line:

```bash
oxml query -n m=urn:example:meta -t '//m:item' catalogue.xml
```

The binding lives with the *query*, not the document, so the same
command works against a document that spells the prefix differently —
only the URI has to match. `-n` is repeatable, and later bindings for
the same prefix win.

**An unbound prefix is an error**, not a silent match on the local
part:

```console
$ oxml query -t '//m:item' catalogue.xml
oxml: bad XPath: unbound namespace prefix `m`; bind it with --ns m=URI
```

An **unprefixed** name test matches only nodes in no namespace, which
is what XPath 1.0 specifies. If your document declares a default
namespace, `//item` matches nothing — bind a prefix to that URI.

`namespace-uri()` still works and needs no binding, which is useful
when you know the URI and not the prefix:

```bash
oxml query -t "//*[namespace-uri()='urn:example' and local-name()='item']" f.xml
```

## Is the output stable enough to parse?

`query -t` and `query -c` are: one result per line, nothing else on
stdout. `stats` and the default `query` output are human-facing and may
change.

## Does it fetch anything over the network?

No. There is no network code anywhere in the dependency tree, and
external entities are never dereferenced — a document containing
`<!ENTITY xxe SYSTEM "file:///etc/passwd">` cannot make it read that
file. See
[oxml's SECURITY-MODEL.md](https://github.com/sebastienrousseau/oxml/blob/main/docs/SECURITY-MODEL.md).

## Why no `--format`?

The core supports serialization, but this CLI does not expose a format
subcommand. Use the core serializer or the MCP `xml_format` tool when
formatting is required.

## What happens on a document that is not well-formed?

It is rejected, with a line and column. There is no recovery mode. A
parser that guesses at what a malformed document meant produces a tree
that no two tools agree on.

## Can I use it in CI?

That is the intended use.

```yaml
- run: oxml check config.xml
- run: oxml validate schema.xsd config.xml
```

Both exit non-zero on failure, which is all a CI step needs.

## Does it work on Windows?

Yes. CI builds and tests on Linux, macOS and Windows.
