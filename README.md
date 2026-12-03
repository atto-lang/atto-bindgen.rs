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
