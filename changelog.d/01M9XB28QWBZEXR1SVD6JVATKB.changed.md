gob-walk gains WalkConfig::source_scan and any_file (skip_dirs, ignore_files); the frob-evidence coverage providers use them instead of their own recursive directory walks and skip lists
gob-plan rule discovery uses gob-walk instead of its own recursive read_dir and skip list
