# Formats

## Writing

| Constant | Behaviour |
|---|---|
| `FORMAT_AUTO` (default) | ustar when every field fits and there are no pax records, pax otherwise |
| `FORMAT_USTAR` | raises `ValueError` for anything that does not fit |
| `FORMAT_PAX` | writes an `x` entry only for the fields that need one, plus the records set with `pax_set` |
| `FORMAT_GNU` | `L` and `K` long entries and base-256 numbers; pax records are not written; user and group names longer than 32 bytes raise `ValueError` |

A field fits ustar when:

- names are ASCII; the name is at most 100 bytes or can be split at a `/` into a prefix of at most 155 bytes and a rest
  of at most 100 bytes; the link target is at most 100 bytes;
- user and group names are ASCII and at most 32 bytes;
- mode, uid, gid and device numbers are 0 to 2,097,151;
- size and mtime are 0 to 8,589,934,591.

In pax format, numbers too large for the octal field are also written as GNU base-256 in the ustar header, so a reader
that ignores pax still sees the value. A uid or gid that does not fit is written as 0 in the header and kept in the pax
record. The checksum is written as six octal digits, NUL, space.

```tigr
from tar import TarWriter, FORMAT_GNU, FORMAT_USTAR, read_all, file_entry, TarEntry

def main() -> None:
    w: TarWriter = TarWriter()
    w.set_format(FORMAT_GNU)
    w.add_file("gnu.txt", [1])
    print(read_all(w.finish())[0].format == FORMAT_GNU)

    e: TarEntry = file_entry("big-owner.txt", 0)
    e.uid = 3000000
    u: TarWriter = TarWriter()
    u.set_format(FORMAT_USTAR)
    try:
        u.add(e, [])
    except ValueError as err:
        print(str(err))    # tar: header does not fit in ustar format

main()
```

## Reading

Read: ustar, pax, GNU `L` and `K` entries, base-256 numbers (negative ones too) and old V7 headers
(`format == FORMAT_V7`). Both unsigned and signed checksums are accepted.

- A pax `x` header applies to the next entry.
- A pax `g` (global) header is reported by `TarReader` as an entry of type `TYPE_XGLOBAL` and is not applied to later
  entries, as Go's `archive/tar` does. `read_all` and `TarFile` leave it out.
- Fractions in pax times are dropped (rounded down).
- Sparse files (GNU type `S`, pax `GNU.sparse.*`) raise `ValueError`.
- A pax or GNU extension larger than 1 MiB raises `ValueError`.

## Differences from Go and tar-rs

Names are `str`, so bytes that are not UTF-8 become U+FFFD (Go keeps the raw bytes). `mtime` is whole seconds (Go and
tar-rs also keep pax fractions). Extraction does not restore mode, owner or time.