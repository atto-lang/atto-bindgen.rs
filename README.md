# Generate Rust declarations for a C ABI

Emit Rust extern C declarations from explicit symbol signatures. Generated Rust names use a wire_ prefix and preserve the original linkage with link_name.

## Input

Rows are `SYMBOL PARAM_TYPES RESULT`. Use comma-separated types or `-` for no arguments. Supported types are signed and unsigned 32-bit and 64-bit integers, with `void` allowed only as the result.

## Run

```sh
cargo run --locked < examples/input.txt
```

Expected stdout:

```text
unsafe extern "C" {
    #[link_name = "counter_read"]
    pub fn wire_counter_read(arg0: u64) -> i64;
    #[link_name = "counter_reset"]
    pub fn wire_counter_reset();
}
```

Run the tests with `cargo test --locked`.

## Current scope

This generator writes declarations. It never loads libraries or validates a foreign implementation.

## Input limits

Standard input is limited to 1 MiB.

## CLI contract

Standalone source invocation: `cargo run --locked < examples/input.txt`. Reads explicit C ABI signatures and emits Rust declarations to stdout. It does not load foreign libraries or validate their implementation. No qualified launcher route is established.

### Specification and qualification

Follow candidate v1 [command inventory](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/commands-v1.md), [dispatch](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/dispatch-v1.md), [Rust layout](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/repository-layout-v1.md), [distribution](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/cli-manifest-v1.md) and [conformance](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/conformance-v1.md). The [recovered command reference PR](https://github.com/atto-lang/atto-cli-spec.md/pull/6) is a separate draft inventory. Source invocation above is README evidence, not a complete parser audit or executed qualification. Component-specific arguments belong to the Rust component; document all options, defaults, input/output and exit contracts before release. A descriptor or a help response alone is not managed release admission; direct and launcher-mediated real operations require executed positive and negative fixtures. Unsupported/not-executed are not passes.
