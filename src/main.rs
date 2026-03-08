// 1. Setup Rust
#![no_std]
#![no_main]
#![allow(dead_code)]
#![allow(non_snake_case)]
#![allow(static_mut_refs)]

// 2. Import Core features
use cortex_m_rt::
{
    entry,
    exception,
};
use panic_halt as _; // panic handler

// 2.1 Peripheral modules
use cortex_m::peripheral::
{
    Peripherals,
    syst,
};


mod gpio;
mod led;
mod mcu;
mod reg;
mod board;
mod itm_debug;


// Global Variables 
static mut PERIPHERALS: Option<Peripherals> = None;

// 3. MAIN function
#[entry]
fn main() -> !
{
    // Initialize the LEDs
    led::led_INIT(board::GREEN_LED_PORT, board::GREEN_LED_PIN);

    // Turn on the green LED to indicate that the program has started
    led::led_ON(board::GREEN_LED_PORT, board::GREEN_LED_PIN);

    // Take ownership of the peripherals
    let mut peripherals = Peripherals::take().unwrap();
    
    // Initialize the ITM peripheral
    itm_debug::itm_init(&mut peripherals);

    // Send a test message over SWO using ITM stimulus port 0
    itm_debug::itm_print(&mut peripherals, "Program started!");

    // Initialize the SysTick timer
    systick_init(&mut peripherals.SYST);

    unsafe
    {
        // Store the peripherals in a global variable for access in the SysTick handler
        PERIPHERALS = Some(peripherals);
    }

    loop 
    {
    
    }
}

// Initilization functions (if needed)
fn systick_init(systick: &mut cortex_m::peripheral::SYST) 
{
    // Set the clock source for SysTick to the core clock
    systick.set_clock_source(syst::SystClkSource::Core);

    // Set the reload value for a 500-millisecond interval (assuming a 16 MHz clock)
    systick.set_reload(8_000_000 - 1);

    // Clear the current value to start counting from zero
    systick.clear_current();

    // Enable the SysTick interrupt and its counter
    systick.enable_interrupt(); 
    systick.enable_counter();
}




// 4. Exception Handlers (if needed)
#[exception]
fn SysTick() 
{
    // Handle SysTick exceptions
    // Toggle the green LED on each SysTick interrupt
    led::led_TOGGLE(board::GREEN_LED_PORT, board::GREEN_LED_PIN);

    // Send a message over SWO to indicate that a SysTick interrupt occurred
    unsafe 
    {
        if let Some(peripherals) = PERIPHERALS.as_mut() 
        {
            itm_debug::itm_print(peripherals, "SysTick Interrupt!");
        }

    }

}