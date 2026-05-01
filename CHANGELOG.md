# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-05-01

### Added

- Initial release.
- `Interval<E, V>` with open/closed endpoint support via `EndpointOC` and symmetric `[a, b)` endpoints via `EndpointSymmetric`.
- `Intervals` trait with pull-based `head(pos)` API.
- Combinators: `IntervalsSingle`, `IntervalsFromArray`, `IntervalsAnd`, `IntervalsOr`, `IntervalsMap`, `IntervalsCache`, `IntervalShift`, `IntervalStretch`.
- `operators` feature flag enabling `&` (intersection) and `|` (union) operator overloads.
- `no_std` support; `std` is only used in tests.
