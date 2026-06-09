# 🌦 weather_cli

A small command-line weather tool written in Rust. Type a city name and it prints
the current weather — and, if you add a free AI key, a one-line suggestion of what
to wear.

```
$ cargo run -- Amsterdam

📍 Amsterdam, The Netherlands
   ⛅ Partly cloudy
🌡  Temperature: 16.2°C
💨 Wind:        26.3km/h

👕 What to wear:
   Grab a light jacket and jeans — it's mild but breezy out there.
```

## What it does

1. Takes a city name from the command line.
2. Looks up its coordinates with the **Open-Meteo geocoding API** (free, no key).
3. Fetches the current weather for those coordinates (**Open-Meteo forecast API**).
4. Sends the weather to **Groq's AI API** and prints an outfit recommendation.

## Requirements

- [Rust](https://www.rust-lang.org/tools/install) (edition 2024)
- An internet connection (the weather data is fetched live)
- *Optional:* a free [Groq API key](https://console.groq.com/keys) for outfit advice

## Setup

1. Clone / open this folder.
2. (Optional, for AI advice) Create a `.env` file in the project root:
   ```
   GROQ_API_KEY=gsk_your_key_here
   ```
   Get a free key at <https://console.groq.com/keys> (no credit card needed).
   Without a key the tool still works — it just skips the outfit suggestion.

> ⚠️ The `.env` file holds a secret and is git-ignored. Never commit it.

## Usage

```bash
# Single-word city
cargo run -- London

# Multi-word city (no quotes needed)
cargo run -- New York

# Once built, you can run the binary directly:
cargo build --release
./target/release/weather_cli Tokyo
```

If a city isn't found, or no city is given, the tool prints a friendly message
and exits.

## How it's built

| Crate | Why |
|-------|-----|
| [`reqwest`](https://crates.io/crates/reqwest) | HTTP requests (blocking mode — no async needed) |
| [`serde`](https://crates.io/crates/serde) | Convert JSON ⇄ Rust structs automatically |
| [`dotenvy`](https://crates.io/crates/dotenvy) | Load the API key from `.env` |

The whole program lives in [`src/main.rs`](src/main.rs) and is heavily commented
as a learning reference.

## APIs used

- **Open-Meteo** — free weather + geocoding, no API key: <https://open-meteo.com>
- **Groq** — fast, free-tier LLM inference: <https://console.groq.com>

## Troubleshooting

- **"model not found" / AI errors** — Groq occasionally retires models. Update the
  model name in `src/main.rs` (search for `llama-3.1-8b-instant`) using a current
  one from <https://console.groq.com/docs/models>.
- **No outfit advice shown** — check that `.env` exists and your key isn't still
  the `your_key_here` placeholder.

## Ideas for extending it

- [ ] Add a `--female` / `--male` flag and pass gender to the AI prompt.
- [ ] Show humidity (add `relative_humidity_2m` to the forecast URL + struct).
- [ ] Add a `--fahrenheit` flag.
- [ ] Show a multi-day forecast using Open-Meteo's `daily=` parameter.

---

*Built as a Rust learning project.*
