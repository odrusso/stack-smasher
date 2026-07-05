# Agent Instructions: Architecture & SDLC Tenants

You are assisting with an embedded Rust project using the Embassy async framework. To maintain velocity, ensure reliable firmware, and avoid the typical "write-flash-debug" bottlenecks, you must strictly follow these high-level architectural and development tenets.

---

## 1. Core Architectural Separation

The codebase must maintain a strict line of demarcation between pure business logic and concrete hardware execution.

* **The Logic Domain (Target-Agnostic):** State machines, protocol parsers, data processing, and decision-making logic must remain 100% decoupling from specific microcontroller peripherals. This domain must compile flawlessly on standard host development architectures (`x86_64`, `aarch64`).
* **The Hardware Domain (Target-Specific):** This layer handles hardware initialization, pin configurations, runtime executor setup, and explicit peripheral assignments. It acts exclusively as the "thin glue" that passes hardware capabilities into the Logic Domain.

---

## 2. Zero-Overhead Testing Philosophy

Testing must happen as close to the developer's loop as possible. Do not compromise production firmware efficiency for testing convenience.

* **Compile-Time Abstraction:** Use Rust’s static polymorphism (generics and trait bounds) to abstract hardware capabilities. Never use dynamic dispatch or heap-allocated trait objects (`dyn`) to mock peripherals, as they introduce unacceptable runtime overhead and code bloat.
* **Mocks Stay Statically Bounded:** When testing business logic, pass compile-time mock implementations that mirror hardware behavior. The compiler must be able to completely optimize away these abstractions in the final production release.
* **Host-First Execution:** 90% of unit and integration testing should occur on the host development machine, running in milliseconds. Hardware-in-the-loop (HIL) testing or physical bench testing should be reserved strictly for verifying final hardware integration, timing constraints, and peripheral initialization.

---

## 3. SDLC and Environment Constraints

* **Logging Sanitization:** The Logic Domain must remain generic in its logging abstractions (e.g., standard `log` or `tracing` facades). Target-specific, low-overhead logging frameworks (like `defmt`) must be contained entirely within the Hardware Domain or managed conditionally so they do not break host-native compilation.
* **Target-Aware Commands:** You must partition your testing and compilation commands. Always verify logical changes using host-targeted test commands. Only switch to cross-compilation toolchains when building or validating the final embedded executable.
* **Continuous Integration Safety:** Every pull request enforces this boundary via automation. If changes to the Logic Domain cause the codebase to fail to compile natively on a generic Linux environment, the architecture has been violated.
