# Hello Solana

A simple Solana program built with Anchor that demonstrates basic program initialization.

## Description

This project contains a basic Solana smart contract (program) that logs a greeting message when initialized. It's a starting point for building more complex Solana applications using the Anchor framework.

## Prerequisites

Before you begin, ensure you have the following installed:

- [Rust](https://www.rust-lang.org/tools/install)
- [Solana CLI](https://docs.solana.com/cli/install-solana-cli-tools)
- [Anchor CLI](https://www.anchor-lang.com/docs/installation)
- [Node.js](https://nodejs.org/) and [Yarn](https://yarnpkg.com/) (for running tests)

## Installation

1. Clone the repository:
   ```bash
   git clone <repository-url>
   cd hello-solana
   ```

2. Install dependencies:
   ```bash
   yarn install
   ```

## Building

Build the program:
```bash
anchor build
```

## Deployment

1. Start a local Solana validator:
   ```bash
   solana-test-validator
   ```

2. Deploy the program:
   ```bash
   anchor deploy
   ```

## Testing

Run the test suite:
```bash
anchor test
```

## Usage

The program exposes an `initialize` instruction that logs a greeting message.

## Project Structure

- `programs/hello-solana/`: The Solana program source code
- `tests/`: TypeScript tests
- `app/`: Frontend application (if applicable)
- `migrations/`: Deployment scripts

## Contributing

Contributions are welcome! Please open an issue or submit a pull request.

## License

This project is licensed under the MIT License.