DK004 no longer fires on text that is data: `RUN echo 'curl ... | sh'` and the body of a `RUN cat <<EOF` heredoc are not commands. A `RUN <<EOF` heredoc is still read as the script it is.
