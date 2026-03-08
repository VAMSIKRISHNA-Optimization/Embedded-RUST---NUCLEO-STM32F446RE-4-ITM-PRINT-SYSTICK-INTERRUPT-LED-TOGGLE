use crate::mcu::*;

// LED (On-board): Port and Pin Definitions
pub const GREEN_LED_PIN : u32 = GPIO_PIN_5;
pub const GREEN_LED_PORT: u32 = GPIOA_BASE;

// USER BUTTON (On-board, Blue): Port and Pin Definitions
pub const USER_BUTTON_PIN : u32 = GPIO_PIN_13;
pub const USER_BUTTON_PORT: u32 = GPIOC_BASE;