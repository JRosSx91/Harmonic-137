# 🌌 Universo-Rust: The Harmonic 173 Project

\![Version](https://www.google.com/search?q=https://img.shields.io/badge/version-v18.0%2520"The Architect"-blue.svg?style=for-the-badge)
[](<https://www.google.com/search?q=%5Bhttps://arxiv.org/%5D(https://arxiv.org/)>)

A cosmological simulator in Rust designed to explore the hypothesis of **Cosmic Natural Selection** and the emergence of fine-tuned physical constants.

---

## 📖 Table of Contents

- [About The Project](https://www.google.com/search?q=%23about-the-project-%E2%9C%A8)
- [Getting Started](https://www.google.com/search?q=%23getting-started-%F0%9F%9A%80)
  - [Prerequisites](https://www.google.com/search?q=%23prerequisites)
  - [Installation](https://www.google.com/search?q=%23installation)
- [Usage](https://www.google.com/search?q=%23usage-%F0%9F%94%AC)
  - [📚 Library Mode](https://www.google.com/search?q=%23-library-mode)
  - [🎯 Alpha-Fixed Mode](https://www.google.com/search?q=%23-alpha-fixed-mode)
  - [📐 Geometric Mode](https://www.google.com/search?q=%23-geometric-mode)
  - [🗺️ Map Mode](https://www.google.com/search?q=%23%EF%B8%8F-map-mode)
- [Project Structure](https://www.google.com/search?q=%23project-structure-%F0%9F%8F%97%EF%B8%8F)
- [Roadmap](https://www.google.com/search?q=%23roadmap-%F0%9F%9B%A4%EF%B8%8F)
- [Contributing](https://www.google.com/search?q=%23contributing-%F0%9F%A4%9D)
- [License](https://www.google.com/search?q=%23license-%E2%9A%96%EF%B8%8F)
- [Acknowledgments](https://www.google.com/search?q=%23acknowledgments-%F0%9F%99%8F)

---

## About The Project ✨

This project investigates a fundamental question: **Are the laws of physics a lucky accident, or the result of an evolutionary process on a cosmic scale?**

Our central thesis, **"The Harmonic 137"**, is built upon the theory of Cosmic Natural Selection. It posits that:

1.  Universes "reproduce" through the creation of black holes, with each new universe inheriting the physical laws of its parent with slight mutations.
2.  Over countless generations, a form of natural selection favors universes whose fundamental constants maximize the production of black holes.
3.  The dimensionless constants we observe (like the fine-structure constant $\\alpha \\approx 1/137$) are not random but are evolutionary stable "harmonics" — resonant configurations that foster complexity and, ultimately, fecundity.

`universo-rust` is our laboratory. It's not an N-body simulation, but a tool to generate and evaluate entire universes, each with its own unique "Cosmic DNA" (`CosmicLaw`), to calculate their `fitness` for producing complexity and the conditions for reproduction.

---

## Getting Started 🚀

To get a local copy up and running, follow these simple steps.

### Prerequisites

- **Rust Toolchain**: Install via `rustup`. [https://www.rust-lang.org/tools/install](https://www.rust-lang.org/tools/install)
- **Python 3.x**: For running analysis and plotting scripts.

### Installation

1.  Clone the repo:

    ```bash
    git clone [https://github.com/your_username/universo-rust.git](https://www.google.com/search?q=https://github.com/your_username/universo-rust.git)
    cd universo-rust
    ```

2.  Build the project in release mode for optimal performance:

    ```bash
    cargo build --release
    ```

    The executable will be located at `target/release/universo-rust`.

---

## Usage 🔬

The simulator is controlled via a command-line interface with several modes to conduct different experiments.

### 📚 Library Mode

Scans "The Cosmic Library" by systematically testing universes with different values of the fine-structure constant $\\alpha$. This is the primary experiment to find "masterpiece" universes and test the special nature of 1/137.

```bash
cargo run --release -- library --min-alpha 130 --max-alpha 145 --samples-per-book 500
```

This will generate `cosmic_library.csv` with the results.

### 🎯 Alpha-Fixed Mode

Tests the "Primacy of Alpha" premise. It fixes $\\alpha$ to a specific value (e.g., 1/137) and then generates thousands of universes by varying other constants (`c`, `ħ`, `ε₀`) to see if complexity can still emerge.

```bash
cargo run --release -- alpha-fixed --alpha-denominator 137 --samples 10000
```

This generates `alpha_fixed_analysis.csv`.

### 📐 Geometric Mode

Explores the "5D Geometry" premise by varying speculative higher-dimensional parameters (like `spatial_curvature`) to see how they influence the fitness of the 4D universe.

```bash
cargo run --release -- geometric --samples 5000
```

This generates `geometric_analysis.csv`.

### 🗺️ Map Mode

Performs a broad, brute-force search of the parameter space, generating millions of random universes to map the overall "landscape" of viability.

```bash
cargo run --release -- map --universes 1000000
```

This generates `landscape_data_enhanced.csv`.

---

## Project Structure 🏗️

The `v18.0` refactor organized the project into a clean, modular structure:

- `src/core/`: Contains the fundamental data structures (`CosmicLaw`, `CosmicNarrative`).
- `src/physics/`: Houses the `AdvancedPhysicsEngine` and the universal physical `constants`.
- `src/sim_modes/`: Each simulation mode (`library`, `map`, etc.) lives in its own dedicated module.
- `src/utils/`: Shared helper functions.
- `src/main.rs`: The main entry point, handling only CLI parsing and dispatching commands.
- `data/`: Output CSV files from the simulations.
- `scripts/`: Python scripts for data analysis and visualization.

---

## Roadmap 🛤️

- [x] **Phase 1:** Brute-Force Landscape Mapping
- [ ] **Phase 2:** Implement Full Evolutionary Algorithm (`evolve` mode)
- [ ] **Phase 3:** Further Physics Engine Refinements (based on AI auditor feedback)
- [ ] **Phase 4:** Explore New Premises (Evolving Constants, Anthropic Gravitational Wells)
- [ ] **Phase 5:** Publication & Official Documentation

See the open issues for a full list of proposed features (and known issues).

---

## License ⚖️

Distributed under the MIT License. See `LICENSE` for more information.

---

## Acknowledgments 🙏

- Our invaluable AI colleagues, **Claude** and **ChatGPT**, for their critical insights and documentation assistance.
- The Rust community for building an incredible ecosystem.
- Pioneering physicists like Lee Smolin, whose ideas planted the seeds for this exploration.

```

```
