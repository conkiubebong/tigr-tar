# Platforms

Verified: Windows x64 and Linux x64. Other targets have not been verified.

`import tar` (reading, writing, gzip, path checks) makes no OS call. `import tar_file` needs the module `tar_sys`,
because the compiler cannot pick code by target.

## Windows

The installed `tar_sys.tg` is the Windows layer (kernel32). Nothing to configure:

```sh
daomai build app.tg
```

With DaoMai 0.2.7 on Windows, `daomai run app.tg` executes the file layer too.

## Linux

Put a file named `tar_sys.tg` next to your program, or earlier on `--path`, with this one line:

```
from tar_sys_linux import *
```

then build with:

```sh
daomai build app.tg --target=linux -o app
```

[`tests/select_linux/`](../../tests/select_linux/tar_sys.tg) is the selector the tests use.

Without the selector the program still builds, then stops at run time with `native DLL calls (@extern) are not
supported on Linux`. The Linux layer uses libc
`calloc` instead of `mem.alloc`, which crashed at run time on the Linux back end of DaoMai 0.2.4.

## A custom file layer

`tar_sys` must provide `SYS_NAME` (`"windows"` turns on the `:` name check) and `sys_open_read`, `sys_create`, `sys_size`,
`sys_read_at`, `sys_write`, `sys_mkdir`, `sys_is_dir`, `sys_close`, with the signatures in
[`tar_sys.tg`](../../tar_sys.tg). Handles are integers and -1 means failure.