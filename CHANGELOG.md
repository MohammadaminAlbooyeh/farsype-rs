# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Initial project scaffold: `OutboxStore` and `Publisher` traits, worker poll loop,
  retry/backoff policy, Postgres and MySQL store implementations (feature-gated),
  Kafka, RabbitMQ and webhook publishers (feature-gated), migrations, examples,
  integration tests and benchmarks.
