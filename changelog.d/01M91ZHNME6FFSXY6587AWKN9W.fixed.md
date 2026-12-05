Loading the seen store reads through a capped regular-file read, so an oversized file or a FIFO is an error instead of a hang.
