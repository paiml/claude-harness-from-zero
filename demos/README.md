# The demos of the lessons

Each file here belongs to one lesson. It holds what the lesson says, the commands, and what they print.

Nobody writes the printed text by hand. A small program makes a new copy of this repo at the tag of the lesson, runs each line after a `$`, and writes down what comes out. A later run must give the same text, letter by letter.

The gate runs all of them for each change. You can do it too: `cargo run --manifest-path proof/Cargo.toml --locked -- demos`.

You can type the same commands in a fresh clone. The numbers and the exit codes are the same. The look can differ a little:

- The recorded text is in English (`LC_ALL=C`). Your Git may speak your language.
- The recorded text went into a file, not to a screen. On a screen `ls` puts names side by side.
- `<time>` stands for the date and the time of your run.
- Windows can store longer line ends. Then `wc -c` counts more bytes.
