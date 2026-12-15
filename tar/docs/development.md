# Development

## Design

- **Sans-IO core.** `TarReader` and `TarWriter` only move `list[int]` between the caller and a state machine. The reader
  holds at most the chunk that was fed, one header and the pax or GNU extension data (at most 1 MiB). The file adapters
  are thin loops over them, so in-memory archives, files and gzip streams share one parser.
- **Event protocol instead of callbacks or iterators.** `poll()` returns small integers because Tigr has no tagged unions
  and the Linux back end of DaoMai 0.2.4 rejected virtual calls. `TarFile` uses the same reader: it feeds one 512 byte
  block at a time and skips each body with `skip_body()`.
- **Format choice follows Go's `archive/tar`**: ustar if it fits, otherwise pax; GNU only on request.

## Dependencies

`tigr_tar` imports `compression.compression_stream` from `tigr_compression`, and its tests also import
`compression.compression_checks`. These names need a `tigr_compression` with the `compression/` folder layout, which is
newer than its v0.2.0 release. `tigr_compression` needs `tigr_deflate`, `tigr_base64` and `tigr_bytesutil`.

With checkouts next to each other:

```sh
daomai build app.tg --path ../tigr_tar --path ../tigr_compression --path ../tigr_deflate --path ../tigr_base64 --path ../tigr_bytesutil
```

## Tests

```sh
powershell -NoProfile -ExecutionPolicy Bypass -File tests/run_tests.ps1 -Daomai <path to daomai> [-NoLinux] [-NoRust]
```

Needs sibling checkouts of the four dependencies, Go on PATH, cargo (`CARGO` may name it; without it the Rust comparisons are skipped with a message) and WSL for
the Linux half.

- `tests/test_tar.tg` (202 checks): numeric fields, every format, chunk sizes from 1 to 100000, long names, pax and
  base-256 numbers, truncation, bad checksum, sparse, zero-block rules, gzip, path safety, files on disk, zip-slip and
  symlink escapes.
- Golden comparison. `tests/golden/spec.tsv` describes the members (ASCII and Unicode names, a name that needs the ustar
  prefix, an unsplittable long name, a long link target, large ids, a long user name, times before 1970 and after 2242,
  empty and 512/513 byte bodies, a 70,000 byte body, directory, symlink, hard link). Tigr writes ustar, pax, GNU, auto
  and tar.gz archives that Go `archive/tar` and the Rust `tar` crate 0.4.46 must list as expected; Tigr must list Go and
  Rust archives the way they do themselves.
- The same programs built for Linux x64 run in WSL: the unit checks, archives byte-identical to the Windows build, and the
  Linux reader compared with Go and Rust.

Last run: Windows 10 with WSL Debian, DaoMai 0.2.7, Go 1.27.4, Rust 1.100.0: 202 checks on each OS and 34 golden
comparisons passed.

## Performance

`tests/bench.tg` writes and reads 16 files of 1 MiB and prints MB/s. One run with a `--release` build of DaoMai 0.2.7:

| Measure | Windows x64 | Linux x64 (WSL, files on a Windows drive) |
|---|---|---|
| in-memory write | 41 MB/s | 23 MB/s |
| in-memory read, 64 KiB chunks | 75 MB/s | 21 MB/s |
| writing to a file | 94 MB/s | 25 MB/s |
| indexing 16 entries | 9 ms | 12 ms |
| extracting to disk | 33 MB/s | 9 MB/s |

Gzip adds the cost of tigr_compression. The archives Tigr writes for the golden spec have the same size as Go's for ustar,
pax and GNU.

## Origin

Ported from two libraries; field layout, header decisions and behaviour follow them, the code is written for Tigr.

- Go `archive/tar` (Go 1.27.4, <https://github.com/golang/go>, BSD-3-Clause): numeric parsing, pax and GNU handling,
  header-only types, format selection, ustar prefix split, pax records.
- Rust `tar` 0.4.46 (<https://github.com/alexcrichton/tar-rs>, MIT OR Apache-2.0): header layout, GNU `L`/`K` and
  base-256 numbers.

Both licences are reproduced in [LICENSE-UPSTREAM](../LICENSE-UPSTREAM). The Go and Rust programs in `tests/golden/` are
test oracles only and are not part of the module package.