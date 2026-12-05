The shell scan now follows `-c` scripts behind `env`, `sudo`, `xargs` and `su -c` wrappers and reports a dynamic word before `-c` as unresolved instead of skipping it.
