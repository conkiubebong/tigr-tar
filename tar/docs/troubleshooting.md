# Troubleshooting

Errors are `ValueError`.

| Message starts with | Cause |
|---|---|
| `tar: invalid header checksum` | not a tar archive, or damaged data |
| `tar: invalid octal field` | not a tar archive, for example a `.tar.gz` given to a plain tar reader (a very small one reports `unexpected end of archive`) |
| `tar: unexpected end of archive` | the input ended inside a header or body |
| `tar: invalid header after a zero block` | data follows a single zero block |
| `tar: sparse files are not supported` | GNU or pax sparse member |
| `tar: extension header too large` | pax or GNU extension above 1 MiB |
| `tar: header does not fit in ustar format` | use `FORMAT_AUTO`, `FORMAT_PAX` or `FORMAT_GNU` |
| `tar: user or group name too long for GNU format` | use pax |
| `tar: unsafe path in archive` | strict extraction met a name that would leave the destination |
| `tar: cannot open`, `tar: cannot create` | file system error for the path in the message |
| `tar: read error`, `tar: write failed` | a file operation returned less than asked |
| `tar: more data than the entry size`, `tar: entry is shorter than its size` | the written bytes do not match `entry.size` |

Errors from the gzip layer start with `tigr-compression:`.

## Build errors

- ``module `compression.compression_stream` not found`` or a similar name: the installed `tigr-compression` is missing or
  has the old flat layout (v0.2.0 and earlier releases). See [Dependencies](development.md#dependencies).
- On Linux, `native DLL calls (@extern) are not supported on Linux` at run time means the program still uses the Windows
  layer: add the `tar_sys.tg` selector from [Platforms](platforms.md#linux).

## `daomai run` stops with `trap: index out of range`

With DaoMai 0.2.7, a program that decompresses a `.tar.gz` in memory and then reads the result can stop this way under
`daomai run`, although the same program works when built. Use `daomai build`, or `daomai run --native`.