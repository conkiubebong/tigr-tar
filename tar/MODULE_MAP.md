# Module map

## Capabilities

Distribution `tigr_tar` exposes `import tar` (sans-IO core), `import tar_file` (files), `tar_sys` and `tar_sys_linux` (platform layers).

| Capability | Public API | Source | Verified targets |
| --- | --- | --- | --- |
| Entry model, constructors | `TarEntry`, `file_entry`, `dir_entry`, `symlink_entry`, `hardlink_entry` | `tar/_header.tg` | windows-x64, linux-x64 |
| Encode headers: ustar, pax, GNU, auto | `encode_header`, `FORMAT_*` | `tar/_header.tg` | windows-x64, linux-x64 |
| Streaming writer | `TarWriter` | `tar/_writer.tg` | windows-x64, linux-x64 |
| Streaming reader (ustar, pax, GNU, V7) | `TarReader`, `EV_*`, `read_all` | `tar/_reader.tg` | windows-x64, linux-x64 |
| gzip wrapping | `GzipTarReader`, `GzipTarWriter`, `gzip_tar`, `gunzip_tar` | `tar/_gzip.tg` | windows-x64, linux-x64 |
| Path safety | `enclosed_name`, `safe_join`, `clean_components`, `link_is_safe` | `tar/_safe.tg` | windows-x64, linux-x64 |
| UTF-8 helpers | `utf8_encode`, `utf8_decode` | `tar/_text.tg` | windows-x64, linux-x64 |
| Indexed file, ranged reads | `TarFile` | `tar/_file.tg` via `tar_file.tg` | windows-x64, linux-x64 |
| Extraction, listing, file writer | `Extractor`, `extract_file`, `list_file`, `TarFileWriter`, `make_dirs` | `tar/_file.tg` via `tar_file.tg` | windows-x64, linux-x64 |
| Platform file layer | `sys_open_read`, `sys_create`, `sys_size`, `sys_read_at`, `sys_write`, `sys_mkdir`, `sys_is_dir`, `sys_close` | `tar_sys.tg` (Windows), `tar_sys_linux.tg` | windows-x64, linux-x64 |

## Source ownership

- `tar/__init__.tg` re-exports the core. `tar_file.tg` (root) re-exports the file layer in `tar/_file.tg`. `tar_sys.tg` and `tar_sys_linux.tg` (root) are the platform layers. Documentation is in `tar/docs/`. Tests and golden helpers are under `tests/`.

## Dependencies

- `tar` imports `compression.compression_stream` from `tigr_compression` (`GzipTarReader`, `GzipTarWriter`, `gzip_tar`, `gunzip_tar`).
- `tar_file` imports `tar_sys` (this module) and `compression.compression_stream`.
- The tests also import `compression.compression_checks`.
- `tigr_compression` needs the `compression/` folder layout, which is newer than its v0.2.0 release; it in turn needs `tigr_deflate`, `tigr_base64` and `tigr_bytesutil`.
