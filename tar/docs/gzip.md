# Gzip (`.tar.gz`)

The gzip codec comes from [tigr-compression](https://github.com/conkiubebong/tigr-compression). Levels are 0 (stored) to
9, or -1 for the default 6. `max_output` caps the decompressed size, which limits decompression bombs. Concatenated gzip
members are accepted.

## In memory

```tigr
from tar import TarWriter, gzip_tar, gunzip_tar, read_all

def main() -> None:
    w: TarWriter = TarWriter()
    w.add_file("a.txt", [97, 97, 97, 97])
    archive: list[int] = w.finish()
    packed: list[int] = gzip_tar(archive, 6)
    plain: list[int] = gunzip_tar(packed, 1048576)
    print(plain == archive)              # True
    print(len(read_all(plain)))          # 1

main()
```

## Streaming

`GzipTarWriter(level)` has a `TarWriter` in `writer`; add members there, call `take()` for the compressed bytes ready so
far (possibly none, the encoder buffers) and `finish()` for the rest.

`GzipTarReader(max_output)` takes compressed chunks with `feed` and is polled like `TarReader`; the current entry and
data are in `reader.entry` and `reader.data`. `finish()` checks that both the gzip stream and the tar stream are complete.

```tigr
from tar import GzipTarWriter, GzipTarReader, EV_NEED, EV_ENTRY, EV_DATA, EV_EOF

def main() -> None:
    w: GzipTarWriter = GzipTarWriter(6)
    w.writer.add_file("a.txt", [104, 105])
    packed: list[int] = w.take()
    packed.extend(w.finish())

    r: GzipTarReader = GzipTarReader(1048576)
    r.feed(packed)
    while True:
        ev: int = r.poll()
        if ev == EV_ENTRY:
            print(r.reader.entry.name)
        elif ev == EV_DATA:
            print(r.reader.data)
        elif ev == EV_NEED or ev == EV_EOF:
            break
    r.finish()

main()
```

For `.tar.gz` files on disk see [Files on disk](files.md).