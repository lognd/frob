+++
id = "01M9P03S8SXT6WZD5QNGG6RX67"
title = "grimble: Python vocabulary gaps (os.environ subscript, importlib spec exec_module, constant eval, yaml.load, logging.FileHandler, os.killpg, getpass, operator.methodcaller)"
type = "bug"
category = "todo"
priority = "medium"
points = 3
parent = "01MA2PTDJ3SZXGSGV2DD5XG0P9"
reporter = "lognd"
created = "2026-12-12T20:46:33Z"
updated = "2026-12-23T07:16:27Z"
labels = ["grimble", "redteam"]

[[acceptance]]
text = "os.environ['HOME'] is env.read; importlib.util.spec_from_file_location + exec_module is code.eval; eval of a constant string that is not a bare literal is code.eval in CAP001"
bound = false

[[acceptance]]
text = "logging.FileHandler is fs.write; os.killpg is process.spawn or signal; getpass.getpass is stdio.read; yaml.load without SafeLoader and torch.load / joblib.load / numpy allow_pickle are code.eval"
bound = false
+++

Also eval('os.sys'+'tem') shows the inner os.system in LOG001 but no code.eval in CAP001. Measured p15 p29 p31 p47 q01 q18 q28 q45-q48 q56 q68.
