# 🌤️ Weather CLI App in Rust

A lightweight, interactive Command Line Interface (CLI) weather application built with Rust. It fetches real-time weather information from the OpenWeatherMap API and displays it with colored terminal formatting and temperature-specific emojis.

---

## 📸 Preview

![Weather CLI App Preview](assets/screenshot.png)

---

## ✨ Features

- **Interactive Experience:** Runs in a loop, allowing you to check weather conditions for multiple cities without restarting the application.
- **Visual Color Schemes:** The output dynamically changes colors based on weather conditions (e.g., bright yellow for clear skies, blue for cloudy days, cyan for rain/snow, dimmed for fog/mist).
- **Dynamic Temperature Emojis:** Automatically displays temperature-relevant emojis:
  - ❄️ *Freezing* (< 0°C)
  - ☁️ *Chilly* (0°C to 10°C)
  - ⛅ *Cool* (10°C to 20°C)
  - 🌤️ *Mild* (20°C to 30°C)
  - 🔥 *Warm/Hot* (>= 30°C)
- **Zero C-Toolchain Dependencies:** Built using `minreq` (a pure-Rust HTTP client) to ensure it compiles seamlessly on Windows (MSVC & GNU toolchains) without requiring C compilers like GCC, MinGW, or Visual Studio Build Tools.
- **Robust Error Handling:** Checks API response status codes and gracefully prints friendly error messages (e.g., `"city not found"` or `"Invalid API key"`) instead of crashing.

---

## 🚀 Getting Started

### Prerequisites

Make sure you have Rust and Cargo installed. If not, install them via [rustup](https://rustup.rs/):
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Installation

1. Clone this repository:
   ```bash
   git clone https://github.com/nirwairkumar/weather-CLI-app_using-Rust.git
   cd weather-CLI-app_using-Rust
   ```

2. Run the application using Cargo:
   ```bash
   cargo run
   ```

---

## 🛠️ Configuration & API Key

By default, the application is pre-configured with a default OpenWeatherMap API key inside `src/main.rs`. 

If you want to use your own API key:
1. Register for a free API key at [OpenWeatherMap](https://openweathermap.org/).
2. Open `src/main.rs` and update the `api_key` variable in the `main` function (around line 138):
   ```rust
   let api_key = "YOUR_OWN_API_KEY";
   ```

---

## 📦 Dependencies

- **[minreq](https://crates.io/crates/minreq):** A minimal, fast, blocking HTTP client that requires zero C-dependencies.
- **[serde](https://crates.io/crates/serde) & [serde_json](https://crates.io/crates/serde_json):** For deserializing JSON API responses.
- **[colored](https://crates.io/crates/colored):** For premium, colorful terminal formatting.
