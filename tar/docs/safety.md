# Path safety

Archive names are untrusted. These checks are lexical, so they give the same result on every host. Both `/` and `\` count
as separators, because an archive made on Unix may be unpacked on Windows.

```tigr
from tar import clean_components, enclosed_name, safe_join, link_is_safe

def main() -> None:
    print(enclosed_name("a/./b/../c"))               # a/c
    print(enclosed_name("../etc/passwd") == "")      # True
    print(safe_join("out", "a\\b"))                  # out/a/b
    print(clean_components("/abs"))                  # []
    print(link_is_safe("d/link", "../x", False))     # True
    print(link_is_safe("d/link", "../../x", False))  # False

main()
```

| Function | Returns |
|---|---|
| `clean_components(name)` | path parts with `.` removed and `..` applied; `[]` when unsafe, `["."]` for the root |
| `enclosed_name(name)` | the cleaned relative name, or `""` when unsafe |
| `safe_join(base, name)` | `base/name` cleaned, or `""` when unsafe |
| `link_is_safe(entry_name, linkname, hard)` | whether a link target stays inside the archive root |

A name is unsafe when it is empty, contains NUL, is absolute, starts with a drive letter, or climbs out with `..`.

## What `Extractor` does

- Unsafe names raise `ValueError` when `strict` is true, and are listed in `skipped` otherwise. On Windows a name that
  contains `:` is treated as unsafe too (alternate data streams).
- Symbolic links, hard links, devices and fifos are never created, because a link planted first can redirect a later
  write outside the destination. They are listed in `skipped` with the reason, including whether the target escapes.
- It does not follow or check symbolic links that already exist inside `dest`. Extract into a directory you control.
- There is no cap on the number of members or on the extracted size of a plain `.tar`.