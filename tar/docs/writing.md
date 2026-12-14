# Writing archives

`TarWriter` builds an archive in memory without any OS call. `finish()` adds the two zero blocks and returns every byte
that was not taken yet.

```tigr
from tar import TarWriter, file_entry, read_all

def main() -> None:
    w: TarWriter = TarWriter()
    w.add_file("a.txt", [104, 105])
    w.add_dir("sub")
    w.add_symlink("sub/link", "../a.txt")
    w.add_hardlink("hard", "a.txt")
    w.begin(file_entry("streamed.bin", 4))    # the size is declared first
    w.write([1, 2])
    w.write([3, 4])
    w.end_entry()
    archive: list[int] = w.finish()
    for e in read_all(archive):
        print(e.name, e.size, e.linkname)

main()
```

## Writer methods

| Method | Does |
|---|---|
| `add_file(name, body)` | regular file, mode 0644 |
| `add_dir(name)` | directory, mode 0755; a trailing `/` is added |
| `add_symlink(name, target)` | symbolic link, mode 0777 |
| `add_hardlink(name, target)` | hard link to another member, mode 0644 |
| `add(entry, body)` | a whole member; `entry.size` is set from `body` for types that carry data |
| `begin(entry)`, `write(data)`, `end_entry()` | one member in pieces; exactly `entry.size` bytes must be written |
| `set_format(fmt)` | format of the following entries, see [Formats](formats.md) |
| `pending()` | number of bytes waiting |
| `take()` | returns the bytes produced so far and forgets them |
| `finish()` | writes the end marker and returns what is left |

`write` with too many bytes, `end_entry` with too few, `begin` while a member is open or after `finish`, and `finish`
while a member is open raise `ValueError`.

To keep memory small, call `take()` between members or between `write()` calls and send the result on.

## Entries

`file_entry(name, size)`, `dir_entry(name)`, `symlink_entry(name, target)` and `hardlink_entry(name, target)` return a
`TarEntry`. Change its fields before passing it to `add` or `begin`. The fields are listed in
[Reading archives](reading.md#entry-fields). `mtime`, `uid` and `gid` are 0 and `uname` and `gname` are empty unless set.

```tigr
from tar import TarWriter, TarEntry, file_entry, read_all

def main() -> None:
    e: TarEntry = file_entry("run.sh", 0)
    e.mode = 493                  # 0755
    e.uid = 1000
    e.uname = "alice"
    e.mtime = 1700000000
    e.pax_set("SCHILY.xattr.user.k", "v")    # makes FORMAT_AUTO choose pax
    w: TarWriter = TarWriter()
    w.add(e, [101, 120, 105, 116])
    back: TarEntry = read_all(w.finish())[0]
    print(back.name, back.mode, back.size, back.uname)
    print(back.pax_get("SCHILY.xattr.user.k"))

main()
```

`encode_header(entry, format, out)` appends only the header block or blocks of one entry, extension entries included, to
the list `out`. Unlike `TarWriter` it writes no body, padding or end marker.