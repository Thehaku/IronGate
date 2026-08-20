# Middleware and Pipeline Examples

A collection of crates that provide examples of irongate web framework
`Middleware` and `Pipelines`.

`Middleware` has the ability to interact with both the `Request` and `Response`.
The irongate web framework combines a series of `Middleware` through `Pipelines`
allowing considerable flexibility for logic which is necessary across `Routes`
such as authentication and access control.

## Ordering

We recommend reviewing our middleware and pipline examples in the order shown
below:

1. [Introduction](introduction) - Introduces the `Middleware` and `Pipeline` concepts.
1. [Request Data](../handlers/request_data) - Accessing common request information.

## Help

You can get help for the irongate web framework at:

* [The irongate web framework website](https://irongate.dev/)
* [irongate web framework API documentation](https://docs.rs/irongate/)
* [Gitter chatroom](https://gitter.im/pouria-hamzehzadeh/irongate)
* [Twitter](https://twitter.com/irongate_rs)

## License

Licensed under your option of:

* [MIT License](../LICENSE-MIT)
* [Apache License, Version 2.0](../LICENSE-APACHE)

## Community

The following policies guide participation in our project and our community:

* [Code of conduct](../../CONDUCT.md)
* [Contributing](../../CONTRIBUTING.md)
