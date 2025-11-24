# Robot Pathfinding

A high-performance pathfinding visualization tool built with Rust and WebAssembly. This project implements the Breadth-First Search (BFS) algorithm to find the shortest path between two points on a grid, handling obstacles and boundaries.

![Robot Pathfinding Example](example.png)

## Features

- **Core Logic in Rust**: Pathfinding algorithms are implemented in Rust for performance and safety.
- **WebAssembly (Wasm)**: The Rust code is compiled to WebAssembly to run in the browser at near-native speed.
- **BFS Algorithm**: Guarantees the shortest path in an unweighted grid.
- **Interactive Visualization**: A web interface to visualize the pathfinding process (served via `www`).

## Prerequisites

Before you begin, ensure you have the following installed:

- [Rust](https://www.rust-lang.org/tools/install) (latest stable version)
- [wasm-pack](https://rustwasm.github.io/wasm-pack/installer/) (for building Wasm)
- [Node.js](https://nodejs.org/) (optional, for `npm` scripts)
- Python 3 (optional, for serving the web app)

## Installation & Setup

1.  **Clone the repository:**

    ```bash
    git clone https://github.com/EmanuelFeij/robot-pathfinding.git
    cd robot-pathfinding
    ```

2.  **Build the WebAssembly package:**

    This command compiles the Rust code into WebAssembly and generates the JavaScript bindings in `www/pkg`.

    ```bash
    wasm-pack build --target web --out-dir www/pkg
    ```

    *Alternatively, if you have `npm` installed, you can run:*
    ```bash
    npm run build
    ```

## Usage

To run the web interface and see the pathfinding in action:

1.  **Serve the `www` directory:**

    You can use Python's built-in HTTP server:

    ```bash
    cd www
    python3 -m http.server 8000
    ```

    *Or use the npm script from the root directory:*
    ```bash
    npm run start
    ```

2.  **Open in Browser:**

    Navigate to `http://localhost:8000` in your web browser.

## Project Structure

- `src/`: Contains the Rust source code.
    - `lib.rs`: The library entry point.
    - `grid.rs`: Implements the grid structure and BFS algorithm.
- `www/`: The web application frontend.
    - `index.html`: The main HTML file (frontend implementation heavily assisted by AI).
    - `pkg/`: Generated Wasm and JS glue code (created after build).
- `Cargo.toml`: Rust package configuration.
- `package.json`: NPM scripts for building and running the project.

## Testing

The project includes unit tests for the pathfinding logic. To run them:

```bash
cargo test
```

