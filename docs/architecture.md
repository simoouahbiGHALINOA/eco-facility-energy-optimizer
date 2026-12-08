# Architecture

## Scope

A Rust starter that greedily selects declared loads within a wattage budget using priority density. It is a heuristic planning example, not an optimal solver or a building-control integration.

## Design

The starter keeps domain logic in a small library and exposes a deterministic command-line example. Inputs and validation are explicit; no external service or credential is required.

## Production considerations

Before adapting this prototype for production, define persistence, authentication, observability, operational limits, threat model, and integration tests for the target environment.
