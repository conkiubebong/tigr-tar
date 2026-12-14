# Files on disk

`import tar_file` reads and writes archives on disk without loading them whole. It needs the `tar_sys` file layer (see
[Platforms](platforms.md)).

```tigr
from tar import file_entry, TarEntry
from tar_file import TarFile, TarFileWriter, Extractor, extract_file, list_file

def main() -> None:
    w: TarFileWriter = TarFileWriter("demo.tar.gz", 6)    # gzip level, or -1 for a plain .tar
    w.add(file_entry("notes.txt", 2), [104, 105])
    w.add_dir("sub")
    w.close()

    plain: TarFileWriter = TarFileWriter("demo.tar", -1)
    plain.add_path("copy.bin", "demo.tar.gz")             # name in the archive, then the file on disk
    plain.close()

    tf: TarFile = TarFile("demo.tar")                     # reads the headers only
    i: int = tf.find("copy.bin")
    print(tf.entries[i].size > 0, tf.read_range(i, 0, 2))    # True [31, 139]
    tf.close()

    for e in list_file("demo.tar.gz", 1048576):
        print(e.name, e.size)

    ex: Extractor = extract_file("demo.tar.gz", "demo_out", True, 1048576)
    print(ex.files, ex.dirs, ex.bytes_written, len(ex.skipped))    # 1 1 2 0

main()
```

The program writes its files into the current directory.

## `TarFile(path)`

An index over an uncompressed `.tar`. Opening reads one header at a time and skips the bodies.

| Member | Meaning |
|---|---|
| `entries` | the members in archive order, global pax headers left out |
| `find(name)` | index of the last entry with that name, or -1 |
| `read_range(i, offset, count)` | up to `count` body bytes from `offset` |
| `read(i, max_size)` | the whole body; `ValueError` when it is larger than `max_size` |
| `close()` | closes the file; safe to call twice |

## Extracting

`extract_file(path, dest, strict, max_output)` extracts a `.tar` or `.tar.gz`, detected by the gzip magic, below `dest`
and returns the `Extractor` with its counts `files`, `dirs`, `bytes_written` and the list `skipped`. `max_output` applies
to gzip input only. Existing files are overwritten and `dest` is created when missing. Only regular files and directories
are created; see [Path safety](safety.md).

For data that does not come from a file, create `Extractor(dest, strict)`, call `feed(chunk)` with tar bytes (not gzip)
and end with `finish()`, which raises `ValueError` for a truncated archive.

## Listing

`list_file(path, max_output)` returns the entries of a `.tar` (index only) or a `.tar.gz` (decompressed as a stream and
discarded; `max_output` applies here).

## `TarFileWriter(path, gzip_level)`

A `gzip_level` of 0 or more writes a `.tar.gz`, a negative one a plain `.tar`. Methods: `set_format`, `begin`, `write`,
`end_entry`, `add`, `add_dir`, `add_path`, `close`. They behave like the [TarWriter](writing.md) methods. There is no
`add_symlink` or `add_hardlink`; pass `symlink_entry(...)` or `hardlink_entry(...)` to `add` with an empty body.

`add_path(name_in_archive, path_on_disk)` copies the file in 64 KiB pieces. The entry gets mode 0644 and owner and time
0; the attributes of the source file are not copied. Always call `close()`, which writes the end of the archive.

`tar_file` also exports `make_dirs(path)` (create a directory and missing parents) and `is_gzip(head)` (the bytes start
with `1f 8b`).