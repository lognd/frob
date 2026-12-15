gob-walk gains WalkConfig::source_scan and any_file (skip_dirs, ignore_files); the frob-evidence coverage providers use them instead of their own recursive directory walks and skip lists
gob-plan rule discovery uses gob-walk instead of its own recursive read_dir and skip list
gob-dev registry scan, inline-block source listing and docs index use gob-walk instead of their own recursive read_dir walkers
