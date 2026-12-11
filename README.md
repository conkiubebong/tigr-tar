# tigr-tar

Tar archives for Tigr: reading and writing ustar, pax (POSIX.1-2001) and GNU tar formats, gzip wrapping through
[tigr-compression](https://github.com/conkiubebong/tigr-compression), streaming in any chunking, files on disk without loading
the archive, and path safety for extraction (zip-slip, absolute names, link escapes).

## Install

```sh
daomai install tigr-tar
```

Dependencies (`tigr-compression` and what it needs: `tigr-deflate`, `tigr-base64`, `tigr-bytesutil`) are listed in `update.json`.

## Import

```python
from tar import TarWriter, TarReader, file_entry, read_all, EV_NEED, EV_ENTRY, EV_DATA, EV_END, EV_EOF
from tar_file import TarFile, TarFileWriter, extract_file, list_file     # needs the platform layer, see Platforms
```

## Example

```python
from tar import TarWriter, read_all

w = TarWriter()                       # FORMAT_AUTO: ustar when everything fits, pax otherwise
w.add_file("docs/hello.txt", [104, 101, 108, 108, 111])
w.add_dir("docs/empty")
archive: list[int] = w.finish()       # two zero blocks included

for e in read_all(archive):
    print(e.name, e.size)             # docs/hello.txt 5, docs/empty/ 0
    body: list[int] = archive[e.data_offset:e.data_offset + e.size]
```

Streaming read, any chunking (this is what `read_all`, `TarFile` and `Extractor` are built on):

```python
from tar import TarReader, EV_NEED, EV_ENTRY, EV_DATA, EV_END, EV_EOF

r = TarReader()
for chunk in chunks:                  # list[int] pieces of the archive
    r.feed(chunk)
    while True:
        ev = r.poll()
        if ev == EV_ENTRY:   print(r.entry.name, r.entry.size)    # pax and GNU long names already applied
        elif ev == EV_DATA:  use(r.data)                          # next piece of the body
        elif ev == EV_END:   pass                                 # body and padding done
        elif ev == EV_NEED or ev == EV_EOF: break
r.finish()                            # ValueError when the input ended inside a header or body
```

Files on disk:

```python
from tar_file import TarFile, TarFileWriter, extract_file
from tar import file_entry

w = TarFileWriter("out.tar.gz", 6)          # gzip level, or -1 for a plain .tar
w.add_path("data/big.bin", "big.bin")       # streams the source file in 64 KiB pieces
w.add(file_entry("notes.txt", 2), [104, 105])
w.close()

tf = TarFile("out.tar")                     # reads the headers only
part = tf.read_range(0, 1000000, 4096)      # bytes 1,000,000.. of entry 0, read from the file
tf.close()

extract_file("out.tar.gz", "dest", True, 1099511627776)   # strict: unsafe names raise ValueError
```

## API

Everything is exported from `tar` unless noted. All data is `list[int]` with values 0..255.

| Name | Purpose |
| --- | --- |
| `TarEntry` | One member: `name mode uid gid size mtime typeflag linkname uname gname devmajor devminor format pax_keys pax_values data_offset`, `is_dir() is_regular() is_symlink() is_hardlink() pax_get(k) pax_set(k, v)` |
| `file_entry(name, size)`, `dir_entry(name)`, `symlink_entry(name, target)`, `hardlink_entry(name, target)` | Entry constructors (mode 0644, 0755, 0777, 0644) |
| `TarWriter` | Sans-IO writer: `set_format`, `begin(e)`, `write(data)`, `end_entry()`, `add(e, body)`, `add_file`, `add_dir`, `add_symlink`, `add_hardlink`, `pending()`, `take()`, `finish()` |
| `encode_header(e, fmt, out)` | The header block(s) of one entry, extension entries included |
| `TarReader` | Sans-IO reader: `feed(chunk)`, `poll()` returning `EV_NEED EV_ENTRY EV_DATA EV_END EV_EOF`, fields `entry` and `data`, `finish()`, `finished()` |
| `read_all(archive)` | All entries of an in-memory archive with `data_offset` of each body |
| `GzipTarReader(max_output)`, `GzipTarWriter(level)`, `gzip_tar(archive, level)`, `gunzip_tar(data, max_output)` | gzip wrapping (decoder cap against decompression bombs) |
| `enclosed_name(name)`, `safe_join(base, name)`, `clean_components(name)`, `link_is_safe(entry_name, linkname, hard)` | Path safety, lexical, same on every host |
| `FORMAT_AUTO FORMAT_USTAR FORMAT_PAX FORMAT_GNU` (`FORMAT_V7` reported by the reader), `TYPE_*`, `BLOCK` | Constants |
| `utf8_encode(text)`, `utf8_decode(bytes, start, end)` | UTF-8 helpers (bad bytes become U+FFFD) |
| `tar_file.TarFile(path)` | Indexed file: `entries`, `find(name)`, `read(i, max_size)`, `read_range(i, offset, count)`, `close()` |
| `tar_file.Extractor(dest, strict)` | Streaming extraction: `feed(chunk)`, `finish()`; counts `files dirs bytes_written skipped` |
| `tar_file.extract_file(path, dest, strict, max_output)` | Extract a `.tar` or `.tar.gz` (detected by magic) |
| `tar_file.list_file(path, max_output)` | Entries of a `.tar` (index only) or `.tar.gz` (streamed) |
| `tar_file.TarFileWriter(path, gzip_level)` | Streaming writer to disk: `set_format begin write end_entry add add_dir add_path close` |

Formats written. `FORMAT_AUTO` writes ustar when every field fits (ASCII names of at most 100 bytes or splittable into the
155 byte prefix, ids below 2,097,152, sizes below 8 GiB, mtime 0..8589934591, uname and gname up to 32 bytes) and pax
otherwise. `FORMAT_USTAR` raises `ValueError` for anything that does not fit. `FORMAT_PAX` writes an `x` entry only for
the fields that need one, plus the records set with `pax_set`. `FORMAT_GNU` writes `L` and `K` long entries and base-256
numbers. Read: ustar, pax (`x`, and `g` reported as an entry of type `g` and not applied, as Go does), GNU `L` `K`, base-256
numbers (including negative), old V7 headers. Sparse files (GNU `S`, pax `GNU.sparse.*`) are rejected with `ValueError`.

## Design

- **Sans-IO core.** `TarReader` and `TarWriter` only move `list[int]` between caller and state machine; no OS call.
  Memory is bounded by the chunk size, one header and the pax/GNU extension data (at most 1 MiB). The file adapters are
  thin loops over them, so memory, in-memory and on-disk archives and gzip streams all share one parser.
- **Event protocol instead of callbacks or iterators.** `poll()` returns small integers because Tigr has no tagged unions and
  the Linux back end of DaoMai 0.2.4 rejects virtual calls. The same `TarReader` also lists files without reading bodies:
  `TarFile` feeds it one 512 byte block at a time and skips each body with `skip_body()`.
- **Choice of format follows Go's `archive/tar`**: ustar if it fits, otherwise pax; GNU only on request. Numbers that do
  not fit octal are written as GNU base-256 in the header and as a pax record, like tar-rs, so readers that ignore pax still
  see the value. Checksum is written as six octal digits, NUL, space (GNU tar convention).
- **Path safety is lexical and strict by default.** `enclosed_name` rejects NUL, absolute names, drive letters and `..` that
  climbs out, treating `\` as a separator because an archive made on Unix may be unpacked on Windows. `Extractor` never
  creates links, devices or fifos (a link planted first can redirect a later write outside the destination) and lists them in
  `skipped` with the reason, including links whose target escapes. On Windows a name containing `:` is also refused
  (alternate data streams). It does not follow or check symlinks that already exist inside `dest`.
- **Differences from the originals.** Names are `str`, so bytes that are not UTF-8 become U+FFFD (Go keeps raw bytes).
  `mtime` is whole seconds (Go and tar-rs also keep fractions from pax). No `chmod`, `chown` or time restoration on extract.

## Platforms

The compiler cannot pick code by target (no `sys.platform`, no conditional import), so file access sits behind the module
`tar_sys` with eight functions (`sys_open_read sys_create sys_size sys_read_at sys_write sys_mkdir sys_is_dir sys_close`).
The installed `tar_sys.tg` is the Windows layer (kernel32). A Linux program puts a one-line file named `tar_sys.tg` next to
its sources, or earlier on `--path`:

```python
from tar_sys_linux import *
```

then `daomai build app.tg --target=linux -o app`. `tests/select_linux/` is a working example. The sans-IO core (`import tar`)
needs neither. `daomai run` cannot execute the file layer (FFI is not interpreted); use `daomai build`. The Linux layer uses libc
`calloc` instead of `mem.alloc`, which crashes at run time on the Linux back end of DaoMai 0.2.4.

## Test

```sh
powershell -NoProfile -ExecutionPolicy Bypass -File tests/run_tests.ps1 -Daomai <path to daomai> [-NoLinux] [-NoRust]
```

Needs sibling checkouts of `tigr-compression`, `tigr-deflate`, `tigr-base64`, `tigr-bytesutil`, Go on PATH and (without `-NoRust`)
cargo; WSL Debian for the Linux half. It runs `tests/test_tar.tg` (202 checks: numeric fields, every format, chunk sizes 1 to
100000, long names, pax and base-256 numbers, truncation, bad checksum, sparse, zero-block rules, gzip, path safety, files on disk,
zip-slip, symlink escapes), then the golden comparison. `tests/golden/spec.tsv` describes 17 members (ASCII and Unicode names, a name
that needs the ustar prefix, a 150 byte unsplittable name, a long symlink target, ids above the octal limit, a long user name,
mtime before 1970 and after 2242, empty and 512/513 byte bodies, a 70,000 byte body, directory, symlink, hard link).

- Tigr writes ustar, pax, GNU, auto and tar.gz archives; Go `archive/tar` and Rust `tar` 0.4.46 list them; the listings (type, name,
  size, mode, uid, gid, uname, gname, mtime, linkname, CRC-32 of the body) must equal the expected listing byte for byte.
- Go writes ustar, pax, GNU and tar.gz, Rust writes ustar, GNU and tar.gz; Tigr reads each with 1021 byte chunks and its listing
  must equal Go's or Rust's own listing of the same file.
- The same programs built for Linux x64 and run in WSL Debian: all 202 checks, byte-identical archives to the Windows build, and the
  Linux reader equals Go and Rust.

Last run (Windows 10, DaoMai 0.2.4, Go 1.27.4, Rust 1.100.1, WSL Debian): all passed, 202 unit checks on each OS, 34 golden comparisons.
Targets run: `windows-x64` and `linux-x64` natively compiled. The archives written by Tigr and Go have the same size for ustar, pax and GNU.

## Performance

Native `--release` build, Windows x64, 16 files of 1 MiB (`tests/bench.tg`): in-memory write 42 MB/s, in-memory read 54 MB/s (64 KiB
chunks, bodies handed out as `list[int]`), writing to a file 84 MB/s, indexing 16 entries 12 ms (reads headers only), extracting to
disk 37 MB/s. Not measured on Linux: the Linux back end cannot build the benchmark because `time.monotonic` returns a float.
gzip adds the cost of tigr-compression (about 4 MB/s compress, 13 MB/s decompress, see its README).

## Origin

Ported from two libraries; field layout, header decisions and tests of behavior follow them, the code is written for Tigr.

- Go `archive/tar` (Go 1.27.4, https://github.com/golang/go, BSD-3-Clause): reader.go (numeric parsing, pax and GNU handling,
  header-only types), writer.go and format.go (format selection, ustar prefix split `splitUSTARPath`, pax records).
- Rust `tar` 0.4.46 (https://github.com/alexcrichton/tar-rs, MIT OR Apache-2.0): header layout, GNU `L`/`K` and base-256 numbers.

Both licenses are reproduced in `LICENSE-UPSTREAM`. Go and Rust are used as test oracles in `tests/golden/` (a Go program and a Rust
program; the Rust program depends on `tar` and `flate2`, both MIT OR Apache-2.0, and is never shipped in the module package).

See [MODULE_MAP.md](MODULE_MAP.md).
