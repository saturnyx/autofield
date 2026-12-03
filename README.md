# AUTOFIELD

Autofield is an experimental robotics autonomous field simulation designed to help robotics teams and developers test, develop, and evaluate robot movement without requiring a physical robot or competition field. It provides a virtual environment for simulating robot movement, physics, and interactions, making it easier to prototype autonomous routines and test motion-control algorithms.

## What is autofield?

Autofield is a UI playground for simulation and testing of vex v5 robots. It is designed to allow libraries to run simulations and allow teams to test their auton routes. By replicating aspects of real-world robot behaviour, Autofield can help developers identify issues, refine movement strategies, and improve autonomous performance before deploying code onto physical robots.

## Usage

### As a Binary

Autofield can be run as a game on the browser for driver practice and strategy testing.

### As a Library

Autofield can also be used by libraries to preview autonomous motions with physics.

## Progress

- [x] Physics Collision — Collision detection and physical interactions between objects.
- [x] Gamepad Control — Manual robot control using a connected gamepad.
- [ ] Dynamic Fields — Dynamically configurable field environments.
- [ ] Drift Physics — Simulating momentum, wheel slippage, and drift during movement.
- [ ] Roboscope Compatibility — Integration with the Roboscope simulation ecosystem.

## Building & Running

You can simply run the project locally using `cargo run`.

## License

Autofield is licensed under the GNU Affero General Public License v3.0 (AGPL-3.0), ensuring that the project remains open-source and that modified versions distributed or used over a network remain subject to its licensing requirements.
