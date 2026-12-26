# potentiometer-button

Arduino Uno (`ATmega328P`) reads a 10K potentiometer on `A0` and an active-low pushbutton on `D2`, sending events over 115200 baud USB serial to a Linux host daemon that adjusts volume (`wpctl`) and toggles playback (`playerctl`).

![Wiring schematic](schematic.svg)

## Layout

- [`firmware/`](firmware/) — Rust `avr-hal` (`no_std`) firmware flashed via `ravedude`.
- [`host/`](host/) — Linux Rust serial daemon.
- [`schematic.py`](schematic.py) — `schemdraw` script that generates `schematic.svg` (`uv run schematic.py`).

## Usage

Flash the Uno (`MAX_ZONE` sets step resolution, default `100`):

```sh
cd firmware && cargo run --release
```

Run the host daemon (expects `/dev/ttyACM0`):

```sh
cd host && cargo run --release
```
