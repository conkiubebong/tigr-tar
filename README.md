# tigr-tar

Tar archives for Tigr: reading and writing the ustar, pax (POSIX.1-2001) and GNU formats, gzip wrapping, streaming in
any chunking, files on disk without loading the whole archive, and path safety for extraction (zip-slip, absolute names,
link escapes). Tested on Windows x64 and Linux x64.

## Install

```sh
daomai install tigr-tar
```

`update.json` does not list a release yet. Until it does, use a checkout and pass it and its dependencies with `--path`
(see [Dependencies](tar/docs/development.md#dependencies)).

## Quick start

```tigr
from tar import TarWriter, read_all

def main() -> None:
    w: TarWriter = TarWriter()
    w.add_file("docs/hello.txt", [104, 101, 108, 108, 111])
    w.add_dir("docs/empty")
    archive: list[int] = w.finish()
    for e in read_all(archive):
        print(e.name, e.size)    # docs/hello.txt 5, then docs/empty/ 0

main()
```

Data is a `list[int]` of bytes (0 to 255).

## Imports

| Import | Gives | Page |
|---|---|---|
| `tar` | `TarWriter`, `TarReader`, entry constructors | [Writing](tar/docs/writing.md), [Reading](tar/docs/reading.md) |
| `tar` | gzip wrapping (`.tar.gz`) | [Gzip](tar/docs/gzip.md) |
| `tar` | path safety checks | [Path safety](tar/docs/safety.md) |
| `tar_file` | archives on disk: index, ranged reads, extraction, file writer | [Files on disk](tar/docs/files.md) |
| `tar_sys`, `tar_sys_linux` | Windows and Linux file layers used by `tar_file` | [Platforms](tar/docs/platforms.md) |

Full index: [tar/docs/README.md](tar/docs/README.md). Licence: MIT or Apache-2.0.