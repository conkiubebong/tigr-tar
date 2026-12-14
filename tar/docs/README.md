# tigr-tar documentation

- [Writing archives](writing.md): `TarWriter`, entries, streaming output.
- [Reading archives](reading.md): `read_all`, `TarReader` events, entry fields.
- [Formats](formats.md): ustar, pax, GNU, and what the reader accepts or rejects.
- [Gzip](gzip.md): `.tar.gz` in memory and streaming.
- [Files on disk](files.md): `TarFile`, `extract_file`, `list_file`, `TarFileWriter`, `Extractor`.
- [Path safety](safety.md): what extraction refuses and the functions behind it.
- [Platforms](platforms.md): Windows and Linux file layers.
- [Troubleshooting](troubleshooting.md): errors and what causes them.
- [Development](development.md): design, dependencies, tests, performance, origin.

Everything is imported from `tar` except the file classes and functions, which come from `tar_file`. All data is a
`list[int]` with values 0 to 255.

The [module map](../MODULE_MAP.md) lists each file and its public names.