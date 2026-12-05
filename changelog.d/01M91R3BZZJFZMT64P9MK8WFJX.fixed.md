A capped file read re-checks the file type on the opened handle, and opens without blocking, so a FIFO swapped in after the path check cannot hang the read.
