# Contributing to TC_PickMeApply

Thank you for your interest in contributing to TC_PickMeApply! This document provides guidelines and instructions for contributors.

## Code of Conduct

This project adheres to a Code of Conduct. By participating, you are expected to uphold this code. Please report unacceptable behavior to [contact@thunderconstellations.com](mailto:contact@thunderconstellations.com).

## How to Contribute

### Reporting Bugs

If you find a bug, please report it by creating an issue on GitHub. When reporting a bug, please include:

- A clear and descriptive title
- Steps to reproduce the bug
- Expected behavior
- Actual behavior
- Screenshots if applicable
- Your operating system and application version

### Suggesting Features

We welcome feature suggestions! To suggest a feature:

1. Check existing issues to make sure it hasn't been suggested already
2. Open a new issue with the "feature request" label
3. Provide a clear description of the proposed feature
4. Explain why the feature would be useful

### Contributing Code

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Make your changes
4. Add tests if applicable
5. Ensure your code follows the project's style guidelines
6. Commit your changes (`git commit -m 'Add some amazing feature'`)
7. Push to the branch (`git push origin feature/amazing-feature`)
8. Open a Pull Request

## Development Setup

1. Clone the repository: `git clone https://github.com/ThunderConstellations/tc_pickmeapply.git`
2. Install Rust: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
3. Build the project: `cargo build`
4. Run tests: `cargo test`

## Code Style

- Follow the Rust style guidelines
- Use `cargo fmt` to format your code
- Use `cargo clippy` to catch common mistakes
- Write clear, concise comments
- Use meaningful variable and function names

## Pull Request Guidelines

- Keep pull requests small and focused
- Update documentation as needed
- Add tests for new functionality
- Ensure all tests pass
- Update the README if needed
- Your pull request should have a clear title and description

## Adding New Job Boards

To add a new job board:

1. Create a new module in `src/job_boards/`
2. Implement the `JobBoard` trait
3. Add the job board to `JobBoardManager` in `src/job_boards/mod.rs`
4. Add tests for the new job board
5. Update documentation

## Adding New AI Providers

To add a new AI provider:

1. Create a new module in `src/ai/`
2. Implement the `AIProvider` trait
3. Add the provider to the AI manager
4. Add tests for the new provider
5. Update documentation

## Questions?

If you have any questions about contributing, feel free to open an issue or contact us at [contact@thunderconstellations.com](mailto:contact@thunderconstellations.com).

Thank you for your interest in contributing to TC_PickMeApply!
