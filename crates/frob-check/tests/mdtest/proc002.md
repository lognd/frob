<!-- mdtest: rule=PROC002 -->
# PROC002 print macro outside the presenter crates

Only crates listed in `[check] output_presenters` may print to stdout or stderr. With the key absent the rule still runs (empty allow-list); `output_presenters = []` turns it off.

## A println in an unlisted crate fires

```text expect=fire
=== frob.toml
[check]
output_presenters = ["present"]
=== crates/other/src/lib.rs
//! Other.
pub fn f() {
    println!("hello");
}
```

## A println in a test module is clean

```text expect=clean
=== frob.toml
[check]
output_presenters = ["present"]
=== crates/other/src/lib.rs
//! Other.
#[cfg(test)]
mod tests {
    fn t() {
        println!("hello");
    }
}
```

## A println-like word in a string is clean

```text expect=clean
=== frob.toml
[check]
output_presenters = ["present"]
=== crates/other/src/lib.rs
//! Other.
pub const S: &str = "println!(x)";
```

## An absent list fires by default

```text expect=fire
=== crates/other/src/lib.rs
//! Other.
pub fn f() {
    println!("hello");
}
```

## An empty list turns the rule off

```text expect=clean
=== frob.toml
[check]
output_presenters = []
=== crates/other/src/lib.rs
//! Other.
pub fn f() {
    println!("hello");
}
```
