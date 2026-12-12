A socket returned by `accept()` through tuple unpacking is typed as an accepted connection, so `conn.sendall(...)` is no longer reported as an unresolved `net.connect` use.
