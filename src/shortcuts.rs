//! The shortcuts, one block per column: the key to press, then what it does.
//! To change them, edit this file and run `./install.sh`.

pub type Column = &'static [(&'static str, &'static str)];

pub const CONTROL: &[Column] = &[
    &[
        ("A", "Start of line"),
        ("E", "End of line"),
        ("R", "Search history"),
        ("_", "Undo"),
    ],
    &[
        ("W", "Delete word"),
        ("U", "Delete line"),
        ("K", "Delete to end of line"),
        ("Y", "Paste deleted text"),
    ],
    &[
        ("C", "Stop command"),
        ("Z", "Pause (fg to resume)"),
        ("L", "Clear screen"),
        ("D", "Close shell"),
    ],
];

pub const OPTION: &[Column] = &[
    &[
        ("B", "Back one word"),
        ("F", "Forward one word"),
    ],
    &[
        ("⌫", "Delete word"),
        ("D", "Delete next word"),
    ],
    &[
        (".", "Reuse last argument"),
        ("T", "Swap two words"),
        ("U", "UPPERCASE word"),
    ],
];
