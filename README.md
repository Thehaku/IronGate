# IronGate

<div align="center">

  <img src="logo.svg" alt="IronGate Logo" width="110" height="110">

![License: MIT / Apache 2.0](https://img.shields.io/badge/License-MIT%20%2F%20Apache--2.0-blue.svg?style=for-the-badge)
![Rust Edition](https://img.shields.io/badge/Rust-2021%20%7C%20Stable-orange?style=for-the-badge&logo=rust)
![Async Runtime](https://img.shields.io/badge/Async-Tokio%20%2B%20Hyper-red?style=for-the-badge)
![Safety](https://img.shields.io/badge/Safety-Type--Safe%20Compile--Time-brightgreen?style=for-the-badge)

<p align="center">
  <strong>Type-Safe, Ultra-Fast & Asynchronous Web Engine for Rust</strong>
</p>

</div>

---

## Overview

**IronGate** is a high-performance web framework built from the ground up for the Rust ecosystem. It emphasizes **static typing, memory safety, compile-time correctness, and microsecond-level latency**. By leveraging the power of **Tokio** and **Hyper**, IronGate provides an asynchronous architecture capable of handling heavy workloads with ironclad reliability.

---

## Core Highlights

- **Compile-Time Safety**: Request parameters, state extractors, and response types are validated at compile time, eliminating an entire class of runtime errors.
- **Microsecond Latency**: Engineered for speed and zero-cost abstractions, delivering p99 response times measured in microseconds ($\mu s$).
- **Fully Asynchronous**: Native non-blocking I/O powered by Tokio and Hyper out of the box.
- **Pipeline Architecture**: Composable, type-safe middleware chains (Pipelines) for authentication, logging, session management, and templating.
- **Modular Middleware**:
  - `irongate_middleware_jwt`: JSON Web Token authentication and claim validation.
  - `irongate_middleware_diesel`: Connection pool management and database transactions.
  - `irongate_middleware_template`: High-speed HTML rendering with Askama / Tera.

---

## Getting Started

Add IronGate to your `Cargo.toml`:

```toml
[dependencies]
irongate = "0.8"
irongate_derive = "0.8"
tokio = { version = "1", features = ["full"] }
```

### Minimal Hello World

```rust
use irongate::state::State;

pub fn say_hello(state: State) -> (State, &'static str) {
    (state, "Hello from IronGate!")
}

fn router() -> irongate::router::Router {
    irongate::router::builder::build_simple_router(|route| {
        route.get("/").to(say_hello);
    })
}

#[tokio::main]
async fn main() {
    let addr = "127.0.0.1:7878";
    println!("IronGate listening on http://{}", addr);
    irongate::init_server(addr, router()).await.unwrap();
}
```

---

## Workspace Structure

```
IronGate/
├── irongate/                  # Core HTTP router and engine
├── irongate_derive/           # Procedural macros for state/query extraction
├── middleware/
│   ├── diesel/                # Diesel ORM integration
│   ├── jwt/                   # JWT verification & claims extraction
│   └── template/              # Template engine adapters
├── examples/                  # Comprehensive real-world samples
└── misc/                      # Shared utility bags
```

---

## Building & Testing

```shell
# Build entire workspace
cargo build --workspace

# Run test suite
cargo test --workspace
```

---

## License

IronGate is dual-licensed under:
- **MIT License** ([LICENSE-MIT](LICENSE-MIT))
- **Apache License, Version 2.0** ([LICENSE-APACHE](LICENSE-APACHE))