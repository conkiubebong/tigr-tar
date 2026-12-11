# tigr-tar

Read and write TAR archives (ustar, pax, GNU) in Tigr. The streaming sans-IO design works on Windows x64 and Linux x64; gzip wrapping requires tigr-deflate.

## Install

```
daomai install tigr-tar
```

## Quick start

```tigr
import tar

# Read a tar archive from bytes
r = tar.TarReader()
r.feed(archive_bytes)
while True:
    ev = r.poll()
    if ev == tar.EV_NEED:
        break
    if ev == tar.EV_ENTRY:
        print(r.entry.name)
    if ev == tar.EV_DATA:
        process(r.data)
    if ev == tar.EV_EOF:
        break

# Write a tar archive
w = tar.TarWriter()
w.begin(tar.file_entry("hello.txt", 5))
w.write([104, 101, 108, 108, 111])
w.end_entry()
archive = w.finish()
```

## API

### `TarReader`
Incremental streaming tar parser. Feed bytes with `feed(chunk: list[int])`, then call `poll() -> int` repeatedly. Poll returns one of `EV_NEED`, `EV_ENTRY`, `EV_DATA`, `EV_END`, or `EV_EOF`. Access the current entry header via `r.entry` and body bytes via `r.data`.

### `TarWriter`
Incremental tar encoder. Call `begin(e: TarEntry)`, `write(data: list[int])`, and `end_entry()` for each member. Call `take() -> list[int]` between members to stream output. Call `finish() -> list[int]` to get the trailer.

### `TarEntry`
Describes one archive member: `name`, `size`, `mode`, `mtime`, `typeflag`, `linkname`, `uname`, `gname`.

### `file_entry(name: str, size: int) -> TarEntry`
Build a regular-file entry.

### `dir_entry(name: str) -> TarEntry`
Build a directory entry.

### `symlink_entry(name: str, target: str) -> TarEntry`
Build a symbolic-link entry.

### `hardlink_entry(name: str, target: str) -> TarEntry`
Build a hard-link entry.

### `read_all(data: list[int]) -> list[TarEntry]`
One-shot: parse an entire archive and return all entries with their body bytes.

### `GzipTarReader` / `GzipTarWriter`
Wrap a TarReader or TarWriter with gzip decompression or compression (requires tigr-deflate).

### `gzip_tar(data: list[int]) -> list[int]`
Compress an in-memory tar archive with gzip.

### `gunzip_tar(data: list[int]) -> list[int]`
Decompress a gzip-wrapped tar archive.

### `clean_components(path: str) -> list[str]`
Strip `.`, `..`, and leading slashes from a path, returning safe components.

### `safe_join(base: str, name: str) -> str`
Join a base directory and an archive member name safely (rejects path traversal).

### Constants
`FORMAT_AUTO`, `FORMAT_USTAR`, `FORMAT_PAX`, `FORMAT_GNU`, `FORMAT_V7` — archive format selectors.
`TYPE_REGA`, `TYPE_REG`, `TYPE_DIR`, `TYPE_SYMLINK`, `TYPE_LINK` — entry type codes.
`EV_NEED`, `EV_ENTRY`, `EV_DATA`, `EV_END`, `EV_EOF` — reader event codes.

## Platform support

| Platform | Status |
|----------|--------|
| Windows x64 | ✅ |
| Linux x64 | ✅ |
| Android ARM64 | ❌ |

## License
MIT or Apache-2.0 — see LICENSE files.
