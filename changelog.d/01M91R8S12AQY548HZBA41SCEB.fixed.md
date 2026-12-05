The Rust and C# test detection and the design model scan read each source file through a capped regular-file read, so a committed symlink to a device or a huge file can no longer exhaust memory.
