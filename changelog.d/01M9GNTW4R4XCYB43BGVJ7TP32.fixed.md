The Windows CI job puts Git for Windows bash first on PATH before `install-action`, whose wrapper failed to start a bare `bash` on three runs in a row.
