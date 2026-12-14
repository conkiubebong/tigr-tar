# Reading archives

## Whole archive in memory

`read_all(archive)` returns the entries. The body of an entry is `archive[e.data_offset:e.data_offset + e.size]`. Global
pax headers are left out.

```tigr
from tar import TarWriter, read_all

def main() -> None:
    w: TarWriter = TarWriter()
    w.add_file("hello.txt", [104, 101, 108, 108, 111])
    archive: list[int] = w.finish()
    for e in read_all(archive):
        body: list[int] = archive[e.data_offset:e.data_offset + e.size]
        print(e.name, body)

main()
```

## Streaming

`TarReader` takes the archive in chunks of any size. After each `feed`, call `poll()` until it asks for more.

| Event | Meaning |
|---|---|
| `EV_NEED` | feed more bytes, or call `finish()` when the input has ended |
| `EV_ENTRY` | `r.entry` is the next member; pax records and GNU long names are already applied |
| `EV_DATA` | `r.data` is the next piece of the body (at most 65536 bytes) |
| `EV_END` | the body and its padding are done |
| `EV_EOF` | the end marker was seen; later bytes are ignored |

```tigr
from tar import TarWriter, TarReader, EV_NEED, EV_ENTRY, EV_DATA, EV_END, EV_EOF

def main() -> None:
    w: TarWriter = TarWriter()
    w.add_file("a.txt", [97, 98, 99])
    archive: list[int] = w.finish()
    r: TarReader = TarReader()
    total: int = 0
    at: int = 0
    while at < len(archive):
        r.feed(archive[at:at + 100])
        at += 100
        while True:
            ev: int = r.poll()
            if ev == EV_ENTRY:
                print("entry", r.entry.name, r.entry.size)
            elif ev == EV_DATA:
                total += len(r.data)
            elif ev == EV_END:
                print("done", total)
            elif ev == EV_NEED or ev == EV_EOF:
                break
    r.finish()    # ValueError when the input ended inside a header or body

main()
```

Also on the reader:

- `finished()` is true after `EV_EOF`.
- `skip_body()`, called right after `EV_ENTRY`, tells the reader that the caller skips the body and its padding itself
  (for example by seeking). The next bytes fed must be the next header.

## Entry fields

| Field | Content |
|---|---|
| `name`, `linkname` | member name and link target |
| `mode`, `uid`, `gid`, `uname`, `gname` | permissions and owner |
| `size` | body length; 0 for links, directories, devices and fifos |
| `mtime` | whole seconds since 1970 |
| `typeflag` | header type byte, compare with the `TYPE_*` constants |
| `devmajor`, `devminor` | device numbers |
| `format` | set by the reader, a `FORMAT_*` constant |
| `pax_keys`, `pax_values` | pax records that have no field of their own; use `pax_get(key)` and `pax_set(key, value)` |
| `data_offset` | position of the body, set by `read_all` and `TarFile` |

Methods: `is_dir()`, `is_regular()`, `is_symlink()`, `is_hardlink()`.

Constants: `TYPE_REGA TYPE_REG TYPE_LINK TYPE_SYMLINK TYPE_CHAR TYPE_BLOCK TYPE_DIR TYPE_FIFO TYPE_CONT TYPE_XGLOBAL
TYPE_XHEADER TYPE_GNU_LONGLINK TYPE_GNU_LONGNAME TYPE_GNU_SPARSE`, `BLOCK` (512), and `has_body(typeflag)`.

## Text

Names are `str`. The reader turns bytes that are not valid UTF-8 into U+FFFD. The same conversion is available as
`utf8_encode(text)` and `utf8_decode(bytes, start, end)`.

```tigr
from tar import utf8_encode, utf8_decode

def main() -> None:
    raw: list[int] = utf8_encode("h\u00e9")
    print(len(raw))                         # 3
    print(utf8_decode(raw, 0, len(raw)))

main()
```