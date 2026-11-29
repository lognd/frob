frob check no longer opens git for every file it reads: a file without a carriage return is read as it is, and only a CRLF file is normalized through git.
