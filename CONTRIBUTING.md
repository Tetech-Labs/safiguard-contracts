# Contributing to SafiGuard Contracts

Thank you for your interest in contributing to SafiGuard! This guide will help you get started.

## Getting Started

1. **Fork** the repository
2. **Clone** your fork: `git clone https://github.com/YOUR_USERNAME/safiguard-contracts.git`
3. **Create a branch**: `git checkout -b feature/your-feature-name`
4. **Install prerequisites**: Rust stable, Soroban CLI, wasm32-unknown-unknown target
5. **Make your changes**
6. **Run tests**: `./scripts/test.sh`
7. **Submit a PR**

## Development Setup

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Add WASM target
rustup target add wasm32-unknown-unknown

# Install Soroban CLI
cargo install --locked soroban-cli

# Run tests
cargo test --workspace

# Format code
cargo fmt --all

# Run linter
cargo clippy --workspace --all-targets -- -D warnings
```

## Code Style

- Follow standard Rust conventions
- Run `cargo fmt` before committing
- All clippy warnings must be resolved
- Use meaningful variable and function names
- Add doc comments for public functions
- Keep functions focused and small

## Contract Development Guidelines

- Always use `#![no_std]` in contract crates
- Separate types, errors, and events into their own modules
- Use `contracttype` for all stored data structures
- Use `contracterror` for all error types
- Emit events for all state-changing operations
- Write tests for all public functions
- Consider storage costs and optimize data structures

## Testing

- Write unit tests in `test.rs` within each contract
- Use `env.mock_all_auths()` for test setup
- Test both success and error paths
- Test edge cases (zero values, max values, unauthorized access)

## Pull Request Process

1. Update tests for any changed functionality
2. Ensure all CI checks pass
3. Update documentation if applicable
4. Request review from at least one maintainer
5. Squash commits before merging

## Security

- Never hardcode private keys or secrets
- Always validate inputs and check authorization
- Consider reentrancy and overflow protections
- Report security vulnerabilities privately to the maintainers

## Questions?

Open an issue with the `question` label or reach out to the maintainers.
