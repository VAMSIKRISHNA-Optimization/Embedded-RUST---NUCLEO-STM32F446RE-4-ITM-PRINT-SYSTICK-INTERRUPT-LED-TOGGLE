use crate::{mcu::RCC_BASE, reg::*};

pub fn enable_gpio_clock(port: u32) 
{
    // 1. Determine the RCC AHB1ENR register address
    let rcc_ahb1enr_addr = (RCC_BASE + 0x30) as *mut u32;

    // 2. Calculate the bit position for the specified GPIO port
    let bit_position = match port 
    {
        0x40020000 => 0, // GPIOA
        0x40020400 => 1, // GPIOB
        0x40020800 => 2, // GPIOC
        0x40020C00 => 3, // GPIOD
        0x40021000 => 4, // GPIOE
        0x40021400 => 5, // GPIOF
        0x40021800 => 6, // GPIOG
        _ => panic!("Invalid GPIO port address"),
    };

    // 3. Set the corresponding bit in the RCC AHB1ENR register to enable the clock for the GPIO port
    reg_set_bit(rcc_ahb1enr_addr, bit_position, true);
}

pub fn set_gpio_mode_output(port: u32, pin: u32)
{
    let gpio_mode_reg_addr = (port + 0x00) as *mut u32;

    // Calculate the bit position for the specified pin
    let bit_position = pin * 2; // Each pin has 2 bits in the mode register
    let mode_value   = 0x1;     // Value to set the pin as output (0b01)

    reg_set_bits(gpio_mode_reg_addr, mode_value, bit_position, 2); // Set the bits to configure the pin as output
}

pub fn set_gpio_mode_input(port: u32, pin: u32)
{
    let gpio_mode_reg_addr = (port + 0x00) as *mut u32;

    // Calculate the bit position for the specified pin
    let bit_position = pin * 2; // Each pin has 2 bits in the mode register
    let mode_value   = 0x0;     // Value to set the pin as input (0b00)

    reg_set_bits(gpio_mode_reg_addr, mode_value, bit_position, 2); // Set the bits to configure the pin as input
}

pub fn set_gpio_output_type_PUSHPULL(port: u32, pin: u32) 
{
    let gpio_op_type_reg_addr = (port + 0x04) as *mut u32;
    let bit_position = pin;
    let bit_value = 0;

    reg_set_bits(gpio_op_type_reg_addr, bit_value, bit_position, 1);
}

pub fn get_gpio_pin_state(port: u32, pin: u32) -> bool 
{
    let gpio_idr_addr = (port + 0x10) as *mut u32;
    reg_read_bit(gpio_idr_addr, pin)
}


pub enum PinState 
{
    High,
    Low,
    Toggle,
}
pub fn set_gpio_pin_state(port: u32, pin: u32, pin_state: PinState) 
{
    let gpio_bsrr_addr  = (port + 0x18) as *mut u32;
    match pin_state 
    {
        PinState::High => reg_set_val(gpio_bsrr_addr, 1 << pin),  // Set the bit to drive the pin high
        PinState::Low  => reg_set_val(gpio_bsrr_addr, 1 << (pin + 16)), // Set the bit in the upper half to drive the pin low
        PinState::Toggle => 
        {
            let gpio_odr_addr = (port + 0x14) as *mut u32;
            let current_state = reg_read_bit(gpio_odr_addr, pin);
            if current_state 
            {
                reg_set_val(gpio_bsrr_addr, 1 << (pin + 16)); // Set the bit in the upper half to drive the pin low
            } 
            else 
            {
                reg_set_val(gpio_bsrr_addr, 1 << pin); // Set the bit to drive the pin high
            }
        }
    }
   
}