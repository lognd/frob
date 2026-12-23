<!-- mdtest: rule=GUAR005 -->
# GUAR005 infra-graph-mismatch

The infrastructure permits what the model does not declare, or denies what it does.

## What it does

Reads the allow rows a node's `config SEL;` clause names and compares them with the flows of the model. Only SQL `GRANT` statements in `.sql` files are read. The node that writes `config` is the grant target B. A role in `TO` is the node whose name (or last name segment) is that role; `PUBLIC` is everyone. Reasons: `permits-undeclared` (a role may reach B and no flow has the dependency role => B), `verb-wider` (a role may write B and every flow from it only reads, or a flow `X writes B` is declared and no row of X writes; the second form is checked only when every row is decided), `wildcard` (`PUBLIC` is granted on a B whose trust is above `foreign`, or has no declared trust), `denies-declared` (a flow into B is declared and no row permits its caller; checked only when every row is decided). Anything undecided is a required Unresolved `config-opaque`, never clean: a templated or unparsable statement, a privilege with no row meaning, a role that names no node, a `config` that selects no file, and a config file that is not `.sql`. The reason `shared-identity` and every format other than SQL `GRANT` (Kubernetes, IAM, Kafka ACLs, bucket policies) are not built. Adding a flow, a row or a resting node never removes a finding.

## Why it matters

The model says who may reach what, and the infrastructure decides who can. When the two differ, a reviewed design is not the deployed system: either the model understates the real access, or a declared dependency fails at run time.

## Remedy

Narrow or add the grant so it matches the flows, or declare the flow in the model (a reviewed model edit). Run `grimble explain GUAR005` for this page.

## Examples

### Fires case 1

```grmb expect=fire file=design/m.grmb
grimble = "2";
module m;
node app : trusted { kind component; owns "app/**"; }
node db : trusted { kind component; owns "db/**"; config "db/grants.sql"; }
node d : trusted { owns "design/**"; }

```

```sql file=db/grants.sql
GRANT SELECT ON t TO app;
```

### Fires case 2

```grmb expect=fire file=design/m.grmb
grimble = "2";
module m;
node app : trusted { kind component; owns "app/**"; }
node db : trusted { kind component; owns "db/**"; config "db/grants.sql"; }
node d : trusted { owns "design/**"; }
flow f : app reads db { }
```

```sql file=db/grants.sql
GRANT ALL PRIVILEGES ON t TO app;
```

### Fires case 3

```grmb expect=fire file=design/m.grmb
grimble = "2";
module m;
node app : trusted { kind component; owns "app/**"; }
node db : trusted { kind component; owns "db/**"; config "db/grants.sql"; }
node d : trusted { owns "design/**"; }
flow f : app reads db { }
```

```sql file=db/grants.sql
GRANT SELECT ON t TO PUBLIC;
```

### Fires case 4

```grmb expect=fire file=design/m.grmb
grimble = "2";
module m;
node app : trusted { kind component; owns "app/**"; }
node db : trusted { kind component; owns "db/**"; config "db/grants.sql"; }
node d : trusted { owns "design/**"; }
node other : trusted { kind component; owns "other/**"; }
flow f : app calls db { }
flow g : other calls db { }
```

```sql file=db/grants.sql
GRANT SELECT ON t TO other;
```

### Clean case 5

```grmb expect=clean file=design/m.grmb
grimble = "2";
module m;
node app : trusted { kind component; owns "app/**"; }
node db : trusted { kind component; owns "db/**"; config "db/grants.sql"; }
node d : trusted { owns "design/**"; }
flow f : app reads db { }
```

```sql file=db/grants.sql
GRANT SELECT ON t TO app;
```

### Unresolved case 6

```grmb expect=unresolved reason=config-opaque file=design/m.grmb
grimble = "2";
module m;
node app : trusted { kind component; owns "app/**"; }
node db : trusted { kind component; owns "db/**"; config "db/grants.sql"; }
node d : trusted { owns "design/**"; }
flow f : app reads db { }
```

```sql file=db/grants.sql
GRANT SELECT ON t TO ${ROLE};
```
