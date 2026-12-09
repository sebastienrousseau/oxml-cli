#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau <sebastienrousseau@users.noreply.github.com>
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# XSD validation. The schema comes first because the document is the
# argument that defaults to standard input.
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

expect "a conforming document" 0 'valid' \
  -- validate "$DATA/schema.xsd" "$DATA/catalogue.xml"

finish
