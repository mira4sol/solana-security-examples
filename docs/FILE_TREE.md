# Canonical File Tree for Vulnerability Examples

Each vulnerability example must follow this layout so that structure is consistent across all examples.

## Anchor programs

```
vulnerabilities/NN-name/anchor/
├── Anchor.toml
├── Cargo.toml
├── package.json
├── tsconfig.json
├── programs/<program_name>/
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs
│       ├── state.rs
│       ├── errors.rs
│       └── instructions/
│           ├── mod.rs
│           ├── vulnerable.rs
│           └── secure.rs
└── tests/
    └── test.ts
```

**Rules:**

- **`instructions/`**  
  All instruction logic and `#[derive(Accounts)]` structs live here.  
  - `mod.rs`: shared contexts and handlers (e.g. `Initialize`, `Deposit`), `pub mod` / `pub use` for vulnerable and secure.  
  - `vulnerable.rs`: vulnerable instruction(s) and their account structs.  
  - `secure.rs`: secure instruction(s) and their account structs.

- **`state.rs`**  
  Account layouts and `#[account]` structs. Use this for all program-specific state. If an example has no custom state (e.g. only SPL types), keep `state.rs` with a brief comment instead of removing it.

- **`errors.rs`**  
  Custom `#[error_code]` enums. Add only when the program defines its own errors.

## Pinocchio programs

```
vulnerabilities/NN-name/pinocchio/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── constants.rs
│   ├── state.rs
│   └── instructions/
│       ├── mod.rs
│       ├── vulnerable.rs
│       └── secure.rs
└── tests/
    └── test.rs
```

**Rules:**

- **`instructions/`**  
  All instruction handlers and dispatch logic.  
  - `mod.rs`: shared handlers (e.g. `initialize`, `deposit`), `pub mod` / `pub use` for vulnerable and secure.  
  - `vulnerable.rs`: vulnerable instruction handler(s).  
  - `secure.rs`: secure instruction handler(s).

- **`constants.rs`**  
  Instruction discriminators, error codes, account sizes, sysvar IDs, and other literals. Use this for any shared constants.

- **`state.rs`**  
  Account layout comments and helpers (e.g. `get_*` / `set_*` for fields). Use for all program-specific state.

## Per-example root

Each `vulnerabilities/NN-name/` directory also has:

```
vulnerabilities/NN-name/
├── README.md
├── assets/
│   └── illustration.svg
├── anchor/    # as above
└── pinocchio/ # as above
```

## Summary

| Location        | Anchor                    | Pinocchio                |
|----------------|---------------------------|--------------------------|
| Instructions   | `instructions/` only      | `instructions/` only     |
| State          | `state.rs`                | `state.rs`               |
| Constants      | —                         | `constants.rs`           |
| Errors         | `errors.rs` (if needed)   | —                        |

Keep all instruction logic inside `instructions/`, and use `state` and `constants` (Pinocchio) as above so every example matches the same file tree.
