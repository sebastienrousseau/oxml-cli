#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau <sebastienrousseau@users.noreply.github.com>
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# `stats` and `check`: finding out what is in a document, and whether
# it is well-formed at all.
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

# The lines add up to `nodes`: the sample declares one namespace, and
# `xml` is bound implicitly in every document, so two of the 23 are
# namespace nodes and one is the document root.
expect "stats counts by node kind" 0 \
'nodes       23
elements    7
attributes  4
text        8
comments    1
namespaces  2
other       1
max depth   4' -- stats "$DATA/catalogue.xml"

expect "check accepts a well-formed document" 0 \
  'well-formed (23 nodes)' -- check "$DATA/catalogue.xml"

# Exit 1 and a line:column position. The position counts characters,
# so it is the column an editor shows.
expect "check rejects a truncated document" 1 \
  'not well-formed at 1:12: at byte 11: input ended unexpectedly' \
  -- check "$DATA/broken.xml"

# Exit 2 is a usage error, distinct from exit 1 for a bad document.
expect "an unknown command is a usage error" 2 \
  "oxml: unknown command \`bogus\`; try \`oxml --help\`" -- bogus

finish
