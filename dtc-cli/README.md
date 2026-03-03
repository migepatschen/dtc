# dtc-cli

Command-line tool for the double transposition cipher using the `dtc-core` crate.

Usage examples

- Encrypt a string (normalization is mandatory for encrypt):

```powershell
cargo run -p dtc-cli -- --mode encrypt -k zebra -K cargo -t "attack at dawn"
```

- Decrypt by piping ciphertext into the CLI:

```powershell
"<ciphertext>" | cargo run -p dtc-cli -- --mode decrypt -k zebra -K cargo
```

Notes

- If `--text` is omitted, the CLI reads the message from stdin.
- `--key1` and `--key2` are required arguments and must be provided on the command line.
- The CLI prints the result to stdout and prints errors to stderr.

File-based input/output

- Read from an input file and write the result to a default output file next to the input:

```powershell
cargo run -p dtc-cli -- --mode encrypt -k zebra -K cargo -i message.txt
# writes to message_output.txt by default
```

- Read from an input file and write to a specified output file:

```powershell
cargo run -p dtc-cli -- --mode encrypt -k zebra -K cargo -i message.txt -o out.txt
```

When `--input-file` is used the CLI writes the processed text to a file (either the provided `--output-file` or `<input-stem>_output.txt` in the same directory). When no input file is used the CLI prints the result to stdout (canonical output).

Normalization

The CLI uses `dtc-core`'s canonical normalization helper when encrypting text by
default. The normalization rules are:

- German characters: `Ä/ä -> AE`, `Ö/ö -> OE`, `Ü/ü -> UE`, `ß -> SS`.
- ASCII letters are converted to uppercase (A..Z).
- ASCII digits `0-9` are preserved.
- All other characters (spaces, punctuation, and non-ASCII letters) are dropped.

Normalization is mandatory for `encrypt` in order to provide a consistent,
canonical ciphertext format. Decrypted output will equal the normalized plaintext.
