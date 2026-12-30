// SPDX-FileCopyrightText: 2026 Sebastien Rousseau <sebastienrousseau@users.noreply.github.com>
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! What the `oxml` command line accepts, defined once.

use crate::command_line::{
    COMPLETIONS, Cmd, HELP, MANPAGE, Opt, Spec, VERSION,
};

/// Print text.
pub const TEXT: Opt = Opt {
    short: Some('t'),
    long: "text",
    value: "",
    choices: &[],
    help: "Print matched nodes' text rather than a summary",
};
/// Print a count.
pub const COUNT: Opt = Opt {
    short: Some('c'),
    long: "count",
    value: "",
    choices: &[],
    help: "Print only the number of matches",
};
/// Bind a prefix.
pub const NS: Opt = Opt {
    short: Some('n'),
    long: "ns",
    value: "P=URI",
    choices: &[],
    help: "Bind a namespace prefix for `query`, repeatable",
};

/// The command line. The help text, the manpage and the completions
/// are written from this, and the parser reads its options from it.
pub const SPEC: Spec = Spec {
    name: "oxml",
    about: "query, validate and inspect XML",
    version: env!("CARGO_PKG_VERSION"),
    usage: &["oxml <COMMAND> [OPTIONS] [FILE]"],
    commands: &[
        Cmd {
            name: "query",
            argument: "<XPATH>",
            help: "Evaluate an XPath expression",
        },
        Cmd {
            name: "validate",
            argument: "<XSD>",
            help: "Validate against an XML Schema",
        },
        Cmd {
            name: "stats",
            argument: "",
            help: "Summarise the document",
        },
        Cmd {
            name: "check",
            argument: "",
            help: "Report whether the document is well-formed",
        },
    ],
    options: &[TEXT, COUNT, NS, HELP, VERSION, COMPLETIONS, MANPAGE],
    sections: &[
        (
            "INPUT",
            "FILE defaults to standard input, so oxml composes with pipes:\n\
             \n\
             curl -s https://example.com/feed.xml | oxml query '//item/title' -t",
        ),
        (
            "EXIT STATUS",
            "0   success, and for `validate` the document conforms\n\
             1   the document is invalid, or no nodes matched\n\
             2   a usage or I/O error",
        ),
    ],
};
