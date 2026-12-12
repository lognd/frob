`grimble shrink` no longer proposes `owns "<dir>/**"` for an unowned file in a directory whose subdirectories other nodes own; it proposes `owns "<dir>/*"` so the new selector cannot overlap them.
