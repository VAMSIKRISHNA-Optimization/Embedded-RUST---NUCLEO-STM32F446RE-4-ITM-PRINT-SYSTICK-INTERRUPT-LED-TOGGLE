# Embedded-RUST---NUCLEO-STM32F446RE-4-ITM-PRINT-SYSTICK-INTERRUPT-LED-TOGGLE
A bare-metal Rust firmware for ARM Cortex-M microcontrollers featuring SysTick-driven multitasking. This project demonstrates peripheral initialization, LED control, and real-time debugging via ITM/SWO stimulus ports. It showcases a clean, no_std architecture with custom modules for GPIO, register mapping, and hardware abstraction.

# Rust Bare-Metal Cortex-M Template

A high-performance, memory-safe firmware template for ARM Cortex-M microcontrollers written in **Rust**. This project demonstrates a complete `no_std` environment, implementing hardware abstraction from the ground up without a heavy RTOS.

## 🚀 Features

- **Zero-Cost Abstractions**: Leverages Rust's ownership model for safe peripheral access.
- **SysTick Interrupts**: Implements a hardware timer interrupt for periodic tasks (e.g., LED toggling).
- **ITM/SWO Debugging**: Real-time logging via Instrumentation Trace Macrocell (ITM) stimulus ports—faster and less intrusive than UART.
- **Modular Architecture**: Clean separation between hardware registers (`reg`), peripheral drivers (`gpio`, `led`), and board-specific configurations.

## 🛠 Project Structure

- `main.rs`: Entry point, exception handlers, and system initialization.
- `led.rs / gpio.rs`: Low-level drivers for hardware interaction.
- `itm_debug.rs`: Handling of Serial Wire Output (SWO) for high-speed debugging.
- `board.rs`: Pin definitions and hardware-specific constants.

## 🔧 Prerequisites

- **Rust Toolchain**: `thumbv7em-none-eabihf` (or matching your CPU arch).
- **Hardware**: ARM Cortex-M MCU (configured for 16MHz clock by default).
- **Debug Probe**: ST-Link, J-Link, or CMSIS-DAP compatible with SWO.

## ⚡ Quick Start

1.  **Clone the repo:**
    ```bash
    git clone https://github.com
    ```
2.  **Build the project:**
    ```bash
    cargo build --release
    ```
3.  **Flash and Trace:**
    Use `probe-rs` or `itmdump` to view the "Program started!" and "SysTick Interrupt!" messages in your terminal via the SWO pin.

## 📝 Configuration Note
The current `systick_init` assumes a **16 MHz core clock** to achieve a 500ms toggle rate. Adjust `systick.set_reload()` in `main.rs` if your hardware clock differs.
