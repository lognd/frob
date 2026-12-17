<!-- mdtest: rule=FLOW007 -->
# FLOW007 flow-dependency-cycle

## A flow added against the dependency direction closes a cycle

```text expect=fire file=design/model.grmb
grimble = "2";
module m;
node api : trusted { kind component; owns "api/**"; }
node db : trusted { kind component; owns "db/**"; }
node d : trusted { owns "design/**"; }
flow f_api_db : api calls db { sends Public; }
flow f_db_api : db reads api { sends Public; }
=== api/__init__.py
=== api/routes.py
from db.session import open_session


def route():
    return open_session()
=== db/__init__.py
=== db/session.py
from api.routes import route


def open_session():
    return route
```

## An acyclic chain of flows is clean

```text expect=clean file=design/model.grmb
grimble = "2";
module m;
node api : trusted { kind component; owns "api/**"; }
node db : trusted { kind component; owns "db/**"; }
node cache : trusted { kind component; owns "cache/**"; }
node d : trusted { owns "design/**"; }
flow f_api_db : api calls db { sends Public; }
flow f_api_cache : api reads cache { sends Public; }
flow f_db_cache : db reads cache { sends Public; }
=== api/__init__.py
=== db/__init__.py
=== cache/__init__.py
```
