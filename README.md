# embedded-hal-waiot

`embedded-hal-waiot` implements [embedded-hal](https://github.com/rust-embedded/embedded-hal) traits for WebAssembly (Wasm).
`embedded-hal` defines the Hardware Abstraction Layer (HAL) traits for embedded systems and is the de facto standard in the Rust embedded ecosystem.
Standard Wasm runtimes do not provide access to hardware peripherals, so `embedded-hal-waiot` converts `embedded-hal` API calls into corresponding Wasm function calls.
[waiot](https://github.com/mewz-project/waiot) provides the runtime and implementation of `embedded-hal-waiot` APIs.
Using `embedded-hal-waiot` and `waiot`, you can write device applications with `embedded-hal` and run them in a Wasm environment.