Reading a blob or a worktree file without a caller cap is now bounded by a 256 MiB default instead of allocating whatever size it finds.
