+++
id = "01M9P03S8SXT6WZD5QNGG6RX67"
title = "grimble: Python vocabulary gaps (importlib spec exec_module, yaml.load and other loaders, getpass, operator.methodcaller)"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-12T20:46:33Z"
updated = "2026-12-25T14:46:10Z"
labels = ["grimble", "redteam"]

[[acceptance]]
text = "importlib.util.spec_from_file_location + exec_module is code.eval"
bound = false

[[acceptance]]
text = "getpass.getpass is stdio.read; yaml.load without SafeLoader and torch.load / joblib.load / numpy allow_pickle are code.eval"
bound = false
+++

Measured p15 p29 p31 p47 q01 q18 q28 q45-q48 q56 q68.

Why this text is new: os.environ, logging.FileHandler and os.killpg are rows in capvocab.rs. A constant eval string, folded too, is scanned and its effects charged (canon.rs emit_dynamic_code), so it is not meant to be code.eval. Decided in docs/design/shared/open-points-2026-12/05-tickets.md. The old text stands in the history of this ticket.
