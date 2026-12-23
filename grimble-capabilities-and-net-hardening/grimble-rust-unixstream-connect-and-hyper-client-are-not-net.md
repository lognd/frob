+++
id = "01M9NBAM0Z6VF6R2AB40H8ZZ7X"
title = "grimble Rust: UnixStream::connect and hyper::Client are not net.connect uses"
type = "bug"
category = "todo"
priority = "medium"
points = 2
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-12T14:43:16Z"
updated = "2026-12-23T06:59:09Z"
persona = "a repo owner relying on grimble to deny undeclared effects"
capability = "grimble reports net.connect for std and common crate clients"
outcome_text = "a local-socket or hyper client connect is a denied net.connect or Unresolved"

[[acceptance]]
text = "Given std::os::unix::net::UnixStream::connect When grimble check runs with no grants Then CAP001 net.connect is reported"
bound = false
+++

Repro: std::os::unix::net::UnixStream::connect("a") and hyper::Client::new() yield nothing, while TcpStream::connect, UdpSocket::bind and reqwest::get are reported. Source: docs/audits/grimble-redteam-2026-12d.md
