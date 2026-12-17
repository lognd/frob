<!-- mdtest: rule=FLOW006 -->
# FLOW006 flow-unearned

## A flow no edge needs fires

```text expect=fire file=design/model.grmb
grimble = "2";
module m;
node api : trusted { kind component; owns "api/**"; }
node cache : trusted { kind component; owns "cache/**"; }
node d : trusted { owns "design/**"; }
flow f_api_cache : api reads cache { sends Public; }
=== api/__init__.py
=== api/routes.py
def route():
    return 1
=== cache/__init__.py
=== cache/store.py
def get():
    return 1
```

## A flow a Must edge needs is clean

```text expect=clean file=design/model.grmb
grimble = "2";
module m;
node api : trusted { kind component; owns "api/**"; }
node cache : trusted { kind component; owns "cache/**"; }
node d : trusted { owns "design/**"; }
flow f_api_cache : api reads cache { sends Public; }
=== api/__init__.py
=== api/routes.py
from cache.store import get


def route():
    return get()
=== cache/__init__.py
=== cache/store.py
def get():
    return 1
```

## A flow into a node that owns no code is not judged

```text expect=clean file=design/model.grmb
grimble = "2";
module m;
node api : trusted { kind component; owns "api/**"; }
node cache : trusted { kind external; }
node b : trusted { kind component; owns "b/**"; }
node d : trusted { owns "design/**"; }
flow f_api_cache : api reads cache { sends Public; }
=== api/__init__.py
=== api/routes.py
def route():
    return 1
=== b/__init__.py
```

## A call the model cannot place could be the crossing

```text expect=unresolved file=design/model.grmb
grimble = "2";
module m;
node api : trusted { kind component; owns "api/**"; }
node cache : trusted { kind component; owns "cache/**"; }
node d : trusted { owns "design/**"; }
flow f_api_cache : api reads cache { sends Public; }
=== api/__init__.py
=== api/routes.py
def route(client):
    return client.get()
=== cache/__init__.py
=== cache/store.py
class Store:
    def get(self):
        return 1
```
