The effect detector no longer counts `gob_cli::clap::Command::new`, the re-exported clap builder, as a process spawn, so CLI definitions need no `process.spawn` grant.
